use std::{
    fs,
    io::{Cursor, Write},
    path::{Path, PathBuf},
};

use accesskit::{Action, ActionRequest, NodeId, Toggled, TreeId, TreeUpdate};
use freya_testing::prelude::*;
use image::{Rgb, RgbImage};
use sss_zine_document::{MAX_SAVE_FILE_SIZE, TextAlign, read_zine};
use tempfile::TempDir;
use zip::{CompressionMethod, ZipWriter, write::SimpleFileOptions};

use super::accessibility::duplicate_children;
use super::color_panel::button_area;
use super::escape::escape_down;
use super::format_spacing::dialog_area;
use super::language::{in_each_language, tr};
use super::leaving::{label_areas, press_answer, press_discard, press_new_sheet, press_open};
use super::saving::{FakeDialog, press_save, show};
use super::selection::click_item;
use super::sheet_size_dialog::{group_area, send_in_one_batch, typed_character};
use super::sheet_view::{Area, area_of, label_area};
use super::text::{add_sample_text, click, items};
use super::text_color_field::{click_events, delete_events, press_events};
use super::typing::shown_texts;
use super::waiting::{settle, shown_label_area, wait_until};

const OPTIONS: &str = "オプション";
pub(super) const TITLE: &str = "文字の書式";
const CLOSE: &str = "閉じる";
const DESELECT: &str = "選択解除";
pub(super) const SETTINGS: &str = "設定";
const SETTINGS_TITLE: &str = "台紙の設定";
pub(super) const BOLD: &str = "太字";
pub(super) const ITALIC: &str = "斜体";
const LEFT: &str = "左";
pub(super) const CENTER: &str = "中央";
const RIGHT: &str = "右";
const JUSTIFY: &str = "均等配置";
const JUSTIFY_ALL: &str = "両端揃え";
const SHADOW: &str = "影";
const JUSTIFY_TIP: &str = "均等配置（最終行左／上揃え）";
const JUSTIFY_ALL_TIP: &str = "両端揃え（全行を均等配置）";
const NEW_TEXT: &str = "テキスト";

pub(super) type Format = (bool, bool, TextAlign);
pub(super) const PLAIN: Format = (false, false, TextAlign::Left);
pub(super) const STYLED: Format = (true, true, TextAlign::Center);

fn file_with_two_formats(dir: &Path) -> PathBuf {
    let manifest = r#"{"version": 1, "sheet": {"width": 600, "height": 400}, "objects": [
        {"type": "text", "x": 0, "y": 0, "width": 200, "height": 100, "font_size": 32, "text": "下"},
        {"type": "text", "x": 300, "y": 200, "width": 200, "height": 100, "font_size": 32, "bold": true, "italic": true, "align": "center", "text": "上"}
    ]}"#;
    let mut zip = ZipWriter::new(Cursor::new(Vec::new()));
    let options = SimpleFileOptions::default().compression_method(CompressionMethod::Stored);
    zip.start_file("manifest.json", options).unwrap();
    zip.write_all(manifest.as_bytes()).unwrap();
    let path = dir.join("formats.zine");
    fs::write(&path, zip.finish().unwrap().into_inner()).unwrap();
    path
}

fn opened_with_two(dir: &TempDir, dialog: &FakeDialog) -> TestingRunner {
    dialog.open(Some(file_with_two_formats(dir.path())));
    let mut runner = show(dir, dialog);
    press_open(&mut runner);
    press_discard(&mut runner);
    runner.sync_and_update();
    runner
}

pub(super) fn show_with_text(dir: &TempDir, dialog: &FakeDialog) -> TestingRunner {
    let mut runner = show(dir, dialog);
    add_sample_text(&mut runner);
    runner
}

pub(super) struct Choice {
    pub(super) id: NodeId,
    pub(super) area: Area,
    role: AccessibilityRole,
    pub(super) is_selected: bool,
    pub(super) is_disabled: bool,
}

pub(super) fn choice(runner: &TestingRunner, name: &str) -> Option<Choice> {
    runner.find(|node, element| {
        let accessibility = element.accessibility();
        let role = accessibility.builder.role();
        (matches!(
            role,
            AccessibilityRole::CheckBox | AccessibilityRole::RadioButton
        ) && accessibility.builder.label() == Some(name))
        .then(|| Choice {
            id: accessibility.a11y_id.expect("the control has no id"),
            area: area_of(&node),
            role,
            is_selected: accessibility.builder.toggled() == Some(Toggled::True),
            is_disabled: accessibility.builder.is_disabled(),
        })
    })
}

pub(super) fn is_dialog_shown(runner: &TestingRunner) -> bool {
    label_area(runner, |text| text == TITLE).is_some()
}

pub(super) fn press_choice(runner: &mut TestingRunner, name: &str) {
    let at = choice(runner, name)
        .unwrap_or_else(|| panic!("missing the control: {name}"))
        .area
        .center();
    click(runner, at);
}

pub(super) fn options_button(runner: &TestingRunner) -> Area {
    label_area(runner, |text| text == OPTIONS).expect("missing the options button")
}

pub(super) fn press_options_button(runner: &mut TestingRunner) {
    let button = options_button(runner);
    click(runner, button.center());
}

pub(super) fn close_dialog(runner: &mut TestingRunner) {
    let button = label_area(runner, |text| text == CLOSE).expect("missing the close button");
    click(runner, button.center());
}

pub(super) fn press_escape(runner: &mut TestingRunner) {
    runner.press_key(Key::Named(NamedKey::Escape));
    settle(runner);
}

pub(super) fn shown_format(runner: &TestingRunner) -> Format {
    let is_selected = |name| choice(runner, name).expect(name).is_selected;
    let align = [
        (LEFT, TextAlign::Left),
        (CENTER, TextAlign::Center),
        (RIGHT, TextAlign::Right),
        (JUSTIFY, TextAlign::Justify),
        (JUSTIFY_ALL, TextAlign::JustifyAll),
    ]
    .into_iter()
    .filter(|(name, _)| is_selected(name))
    .map(|(_, align)| align)
    .collect::<Vec<_>>();
    assert!(align.len() <= 1, "{align:?}");
    (
        is_selected(BOLD),
        is_selected(ITALIC),
        align.first().copied().unwrap_or(TextAlign::Left),
    )
}

fn saved_formats(path: &Path) -> Vec<Format> {
    let sheet = read_zine(&fs::read(path).unwrap(), MAX_SAVE_FILE_SIZE).unwrap();
    sheet
        .objects()
        .iter()
        .map(|object| {
            let text = object.as_text().unwrap();
            (text.is_bold(), text.is_italic(), text.align())
        })
        .collect()
}

pub(super) fn settings_text(dir: &TempDir) -> String {
    fs::read_to_string(dir.path().join("settings.json")).unwrap()
}

fn shown_characters(runner: &TestingRunner) -> Vec<String> {
    shown_texts(runner)
        .into_iter()
        .map(|text| text.characters)
        .collect()
}

pub(super) fn item_named(runner: &TestingRunner, name: &str) -> usize {
    items(runner)
        .iter()
        .position(|item| item.name.contains(name))
        .unwrap_or_else(|| panic!("missing the item: {name}"))
}

pub(super) fn press_deselect(runner: &mut TestingRunner) {
    let button = label_area(runner, |text| text == DESELECT).expect("missing the button");
    click(runner, button.center());
}

// 太字と斜体の欄はチェックボックス、5つの揃えの欄はラジオボタンの役割を持ち、選んでいるかどうかを「切り替えの状態」で伝える。
#[test]
fn bold_and_italic_are_check_boxes_and_the_aligns_are_radio_buttons() {
    let dir = TempDir::new().unwrap();
    let runner = show_with_text(&dir, &FakeDialog::default());

    for name in [BOLD, ITALIC] {
        assert_eq!(
            choice(&runner, name).unwrap().role,
            AccessibilityRole::CheckBox
        );
    }
    for name in [LEFT, CENTER, RIGHT, JUSTIFY, JUSTIFY_ALL] {
        assert_eq!(
            choice(&runner, name).unwrap().role,
            AccessibilityRole::RadioButton
        );
    }
    assert!(choice(&runner, LEFT).unwrap().is_selected);
    assert!(!choice(&runner, BOLD).unwrap().is_selected);
}

// テキストオブジェクトを選ぶと出る書式のダイアログには、太字、斜体、5つの揃えの欄と「閉じる」がある。欄は、押せる形である。
#[test]
fn dialog_of_a_selected_text_object_has_its_controls() {
    let dir = TempDir::new().unwrap();
    let runner = show_with_text(&dir, &FakeDialog::default());

    assert!(is_dialog_shown(&runner));
    for name in [BOLD, ITALIC, LEFT, CENTER, RIGHT, JUSTIFY, JUSTIFY_ALL] {
        assert!(choice(&runner, name).is_some(), "{name}");
    }
    assert!(label_area(&runner, |text| text == CLOSE).is_some());
    assert_eq!(shown_format(&runner), PLAIN);
    assert!(!choice(&runner, BOLD).unwrap().is_disabled);
}

// 「閉じる」を押すと、書式のダイアログが閉じる。パネルのいちばん上の「オプション」のボタンを押すと、また出る。
#[test]
fn close_button_closes_the_dialog_and_the_options_button_opens_it_again() {
    let dir = TempDir::new().unwrap();
    let mut runner = show_with_text(&dir, &FakeDialog::default());

    close_dialog(&mut runner);
    assert!(!is_dialog_shown(&runner));
    press_options_button(&mut runner);

    assert!(is_dialog_shown(&runner));
}

// ダイアログは、選択しているテキストオブジェクトの書式を示し、別のテキストオブジェクトを選ぶと、その書式に変わる。
#[test]
fn dialog_follows_the_selected_text_object() {
    let dir = TempDir::new().unwrap();
    let mut runner = opened_with_two(&dir, &FakeDialog::default());
    let index = item_named(&runner, "上");
    click_item(&mut runner, index);
    assert_eq!(shown_format(&runner), STYLED);

    let index = item_named(&runner, "下");
    click_item(&mut runner, index);

    assert_eq!(shown_format(&runner), PLAIN);
}

// 選択を外すと、ダイアログは消える。選び直すと、また出て、欄を押せる。
#[test]
fn deselecting_hides_the_dialog_and_selecting_again_shows_it_with_usable_controls() {
    let dir = TempDir::new().unwrap();
    let saved = dir.path().join("sample.zine");
    let mut runner = show_with_text(&dir, &FakeDialog::answering(saved.clone()));

    press_deselect(&mut runner);

    assert!(!is_dialog_shown(&runner));
    click_item(&mut runner, 0);
    assert!(!choice(&runner, BOLD).unwrap().is_disabled);
    press_choice(&mut runner, RIGHT);
    press_save(&mut runner);
    assert_eq!(saved_formats(&saved), [(false, false, TextAlign::Right)]);
}

// 太字、斜体、揃えの欄を押すと、押した場で、選んでいるテキストオブジェクトの書式になり、欄の表示も変わる。
#[test]
fn controls_change_the_format_of_the_selected_text_object_at_once() {
    let dir = TempDir::new().unwrap();
    let saved = dir.path().join("sample.zine");
    let mut runner = show_with_text(&dir, &FakeDialog::answering(saved.clone()));

    press_choice(&mut runner, BOLD);
    press_choice(&mut runner, ITALIC);
    press_choice(&mut runner, JUSTIFY);

    assert_eq!(shown_format(&runner), (true, true, TextAlign::Justify));
    press_save(&mut runner);
    assert_eq!(saved_formats(&saved), [(true, true, TextAlign::Justify)]);
    press_choice(&mut runner, BOLD);
    press_choice(&mut runner, LEFT);
    assert_eq!(shown_format(&runner), (false, true, TextAlign::Left));
}

// 書式を選ぶと、設定のファイルに、前に選んだ書式が書かれる。
#[test]
fn chosen_format_is_written_to_the_settings_file() {
    let dir = TempDir::new().unwrap();
    let mut runner = show_with_text(&dir, &FakeDialog::default());

    press_choice(&mut runner, BOLD);
    press_choice(&mut runner, CENTER);

    let settings = settings_text(&dir);
    assert!(settings.contains(r#""text_bold": true"#), "{settings}");
    assert!(settings.contains(r#""text_italic": false"#), "{settings}");
    assert!(settings.contains(r#""text_align": "center""#), "{settings}");
}

// 新しく足したテキストオブジェクトは、前に選んだ書式で始まる。
#[test]
fn new_text_object_starts_with_the_format_chosen_last() {
    let dir = TempDir::new().unwrap();
    let saved = dir.path().join("sample.zine");
    let mut runner = show_with_text(&dir, &FakeDialog::answering(saved.clone()));
    press_choice(&mut runner, ITALIC);
    press_choice(&mut runner, RIGHT);

    add_sample_text(&mut runner);
    press_save(&mut runner);

    let italic_right = (false, true, TextAlign::Right);
    assert_eq!(saved_formats(&saved), [italic_right, italic_right]);
    assert_eq!(shown_format(&runner), italic_right);
}

// ダイアログを開いたまま、台紙の操作を続けられる。テキストオブジェクトを押すと、フォーカスが戻り、打った文字が押した位置に入る。
#[test]
fn the_sheet_stays_usable_while_the_dialog_is_open() {
    let dir = TempDir::new().unwrap();
    let mut runner = show_with_text(&dir, &FakeDialog::default());
    press_choice(&mut runner, BOLD);

    let area = super::text::text_areas(&runner)[0];
    click(&mut runner, (area.left + 4., area.top + 4.));
    runner.write_text("x");
    settle(&mut runner);

    assert!(is_dialog_shown(&runner));
    assert_eq!(shown_characters(&runner), [format!("x{NEW_TEXT}")]);
}

// ダイアログの欄にフォーカスがあるときに打った文字は、選んでいるテキストオブジェクトに入らない。
#[test]
fn keys_typed_with_a_control_focused_do_not_reach_the_text_object() {
    let dir = TempDir::new().unwrap();
    let mut runner = show_with_text(&dir, &FakeDialog::default());
    press_choice(&mut runner, ITALIC);

    runner.write_text("x");
    settle(&mut runner);
    send_in_one_batch(&mut runner, vec![typed_character("y")]);

    assert_eq!(shown_characters(&runner), [NEW_TEXT]);
}

fn enter_down() -> PlatformEvent {
    PlatformEvent::Keyboard {
        name: KeyboardEventName::KeyDown,
        key: Key::Named(NamedKey::Enter),
        code: Code::Unidentified,
        modifiers: Modifiers::default(),
    }
}

pub(super) fn click_action(target: NodeId) -> ActionRequest {
    ActionRequest {
        action: Action::Click,
        target_tree: TreeId::ROOT,
        target_node: target,
        data: None,
    }
}

pub(super) fn send_up_with_click_on(
    runner: &mut TestingRunner,
    mut press: Vec<PlatformEvent>,
    control: NodeId,
) {
    let up = press.pop().expect("missing the mouse up");
    for event in press {
        runner.send_event(event);
        runner.sync_and_update();
    }
    runner.send_event(up);
    assert!(runner.send_accessibility_action(click_action(control)));
    settle(runner);
}

// フォーカスのあるダイアログの欄でEnterを押すと、その欄を押したことになる。
#[test]
fn enter_on_a_focused_control_presses_it() {
    let dir = TempDir::new().unwrap();
    let mut runner = show_with_text(&dir, &FakeDialog::default());
    press_choice(&mut runner, ITALIC);
    assert_eq!(shown_format(&runner), (false, true, TextAlign::Left));

    send_in_one_batch(&mut runner, vec![enter_down()]);

    assert_eq!(shown_format(&runner), PLAIN);
}

// 「選択解除」の押下と、欄への補助技術の押下が、描き直す前にまとめて届いても、止まらない。選択は外れ、書式は変わらない。
#[test]
fn click_on_a_control_in_the_same_batch_as_deselect_is_dropped() {
    let dir = TempDir::new().unwrap();
    let saved = dir.path().join("sample.zine");
    let mut runner = show_with_text(&dir, &FakeDialog::answering(saved.clone()));
    press_choice(&mut runner, ITALIC);
    let press = press_events(&runner, DESELECT);
    let italic = choice(&runner, ITALIC).unwrap().id;

    send_up_with_click_on(&mut runner, press, italic);
    click_item(&mut runner, 0);
    press_save(&mut runner);

    assert_eq!(saved_formats(&saved), [(false, true, TextAlign::Left)]);
}

// テキストオブジェクトの「削除」の押下と、欄への補助技術の押下が、描き直す前にまとめて届いても、止まらない。テキストオブジェクトは消える。
#[test]
fn click_on_a_control_in_the_same_batch_as_delete_is_dropped() {
    let dir = TempDir::new().unwrap();
    let mut runner = show_with_text(&dir, &FakeDialog::default());
    press_choice(&mut runner, ITALIC);
    let press = delete_events(&runner);
    let italic = choice(&runner, ITALIC).unwrap().id;

    send_up_with_click_on(&mut runner, press, italic);

    assert!(shown_characters(&runner).is_empty());
    assert!(!is_dialog_shown(&runner));
}

// 別のテキストオブジェクトを選ぶ押下と、欄への補助技術の押下が、描き直す前にまとめて届いても、止まらない。新しく選んだテキストオブジェクトの書式は変わらない。
#[test]
fn click_on_a_control_in_the_same_batch_as_selecting_another_text_object_changes_nothing() {
    let dir = TempDir::new().unwrap();
    let dialog = FakeDialog::answering(dir.path().join("formats.zine"));
    let mut runner = opened_with_two(&dir, &dialog);
    let index = item_named(&runner, "下");
    click_item(&mut runner, index);
    press_choice(&mut runner, BOLD);
    let other = items(&runner)[item_named(&runner, "上")].area.center();
    let bold = choice(&runner, BOLD).unwrap().id;

    send_up_with_click_on(&mut runner, click_events(other), bold);
    press_save(&mut runner);

    assert_eq!(
        saved_formats(&dir.path().join("formats.zine")),
        [(true, false, TextAlign::Left), STYLED]
    );
}

// 「閉じる」の押下を、描き直す前に2回まとめて届けても、止まらずにダイアログが閉じる。
#[test]
fn pressing_close_twice_in_one_batch_closes_the_dialog() {
    let dir = TempDir::new().unwrap();
    let mut runner = show_with_text(&dir, &FakeDialog::default());
    let at = label_area(&runner, |text| text == CLOSE).unwrap().center();
    let mut press = click_events(at);
    let up = press.pop().expect("missing the mouse up");
    for event in press {
        runner.send_event(event);
        runner.sync_and_update();
    }
    let mut again = click_events(at);
    again.insert(0, up);

    send_in_one_batch(&mut runner, again);

    assert!(!is_dialog_shown(&runner));
}

// ダイアログを開いたまま、保存したファイルを開いて台紙が置き換わっても、止まらない。選択がなくなるので、ダイアログは消える。
#[test]
fn opening_a_file_hides_the_dialog() {
    let dir = TempDir::new().unwrap();
    let dialog = FakeDialog::default();
    dialog.open(Some(file_with_two_formats(dir.path())));
    let mut runner = show_with_text(&dir, &dialog);

    press_open(&mut runner);
    press_discard(&mut runner);
    runner.sync_and_update();

    assert!(!is_dialog_shown(&runner));
}

// ダイアログを動かしてから新しい台紙にすると、選択がなくなるので、ダイアログは消える。テキストオブジェクトを足すと、動かした位置にまた出る。
#[test]
fn dialog_comes_back_where_it_was_moved_on_a_new_sheet() {
    let dir = TempDir::new().unwrap();
    let mut runner = show_with_text(&dir, &FakeDialog::default());
    let title = label_area(&runner, |text| text == TITLE).unwrap();
    drag(&mut runner, title.center(), (60., 40.), true);
    let moved = label_area(&runner, |text| text == TITLE).unwrap();
    assert_ne!(moved.left, title.left);

    press_new_sheet(&mut runner);
    press_discard(&mut runner);
    press_answer(&mut runner, "作成");
    assert!(!is_dialog_shown(&runner));
    add_sample_text(&mut runner);

    let kept = label_area(&runner, |text| text == TITLE).expect("the dialog is closed");
    assert_eq!((kept.left, kept.top), (moved.left, moved.top));
}

// ダイアログを「×」で閉じてから新しい台紙にすると、テキストオブジェクトを足しても、ダイアログは出ない。
#[test]
fn closed_dialog_stays_closed_on_a_new_sheet() {
    let dir = TempDir::new().unwrap();
    let mut runner = show_with_text(&dir, &FakeDialog::default());
    close_dialog(&mut runner);

    press_new_sheet(&mut runner);
    press_discard(&mut runner);
    press_answer(&mut runner, "作成");
    add_sample_text(&mut runner);

    assert!(!is_dialog_shown(&runner));
}

// 保存を確かめるダイアログが出ている間、書式のダイアログの欄は、補助技術の押下も受けない。「保存しない」で開いた台紙のテキストオブジェクトの書式は、変わらない。
#[test]
fn controls_refuse_an_accessibility_click_while_the_question_is_shown() {
    let dir = TempDir::new().unwrap();
    let dialog = FakeDialog::default();
    dialog.open(Some(file_with_two_formats(dir.path())));
    let mut runner = show_with_text(&dir, &dialog);
    press_choice(&mut runner, BOLD);
    press_open(&mut runner);
    let bold = choice(&runner, BOLD).unwrap().id;

    assert!(!runner.send_accessibility_action(click_action(bold)));
    press_discard(&mut runner);
    settle(&mut runner);

    for (name, format) in [("下", PLAIN), ("上", STYLED)] {
        let index = item_named(&runner, name);
        click_item(&mut runner, index);
        assert_eq!(shown_format(&runner), format, "{name}");
    }
}

pub(super) fn open_settings(runner: &mut TestingRunner) {
    let settings = label_area(runner, |text| text == SETTINGS).unwrap();
    click(runner, settings.center());
    assert!(label_area(runner, |text| text == SETTINGS_TITLE).is_some());
}

pub(super) fn open_question(runner: &mut TestingRunner) {
    press_new_sheet(runner);
    assert!(super::leaving::has_question(runner));
}

pub(super) fn open_size_dialog(runner: &mut TestingRunner) {
    press_new_sheet(runner);
    press_discard(runner);
    assert!(label_area(runner, |text| text == "作成").is_some());
}

pub(super) fn open_placement(runner: &mut TestingRunner) {
    open_settings(runner);
    let select = label_area(runner, |text| text == "選択").unwrap();
    click(runner, select.center());
    assert!(label_area(runner, |text| text == "フィット").is_some());
}

pub(super) fn show_choosing_an_image(dir: &TempDir) -> TestingRunner {
    let file = dir.path().join("image.png");
    RgbImage::from_pixel(50, 50, Rgb([255, 0, 0]))
        .save(&file)
        .unwrap();
    show_with_text(dir, &FakeDialog::choosing_background(file))
}

fn close_press_under(open: fn(&mut TestingRunner)) {
    let dir = TempDir::new().unwrap();
    let mut runner = show_choosing_an_image(&dir);
    let at = label_area(&runner, |text| text == CLOSE).unwrap().center();
    open(&mut runner);

    click(&mut runner, at);

    assert!(is_dialog_shown(&runner));
}

fn control_press_under(open: fn(&mut TestingRunner)) {
    let dir = TempDir::new().unwrap();
    let mut runner = show_choosing_an_image(&dir);
    let at = choice(&runner, BOLD).unwrap().area.center();
    open(&mut runner);

    click(&mut runner, at);

    assert_eq!(shown_format(&runner), PLAIN);
}

// 台紙の設定のダイアログが出ているとき、書式のダイアログの「閉じる」の位置を押しても、書式のダイアログは閉じない。
#[test]
fn pressing_close_under_the_settings_dialog_keeps_the_format_dialog() {
    close_press_under(open_settings);
}

// 保存を確かめるダイアログが出ているとき、書式のダイアログの「閉じる」の位置を押しても、書式のダイアログは閉じない。
#[test]
fn pressing_close_under_the_question_keeps_the_format_dialog() {
    close_press_under(open_question);
}

// 新しい台紙の大きさのダイアログが出ているとき、書式のダイアログの「閉じる」の位置を押しても、書式のダイアログは閉じない。
#[test]
fn pressing_close_under_the_size_dialog_keeps_the_format_dialog() {
    close_press_under(open_size_dialog);
}

// 台紙の設定のダイアログが出ているとき、書式のダイアログの「太字」の位置を押しても、書式は変わらない。
#[test]
fn pressing_a_control_under_the_settings_dialog_changes_nothing() {
    control_press_under(open_settings);
}

// 保存を確かめるダイアログが出ているとき、書式のダイアログの「太字」の位置を押しても、書式は変わらない。
#[test]
fn pressing_a_control_under_the_question_changes_nothing() {
    control_press_under(open_question);
}

// 新しい台紙の大きさのダイアログが出ているとき、書式のダイアログの「太字」の位置を押しても、書式は変わらない。
#[test]
fn pressing_a_control_under_the_size_dialog_changes_nothing() {
    control_press_under(open_size_dialog);
}

// 背景画像の置き方を選ぶダイアログが出ているとき、書式のダイアログの「閉じる」の位置を押しても、書式のダイアログは閉じない。
#[test]
fn pressing_close_under_the_placement_dialog_keeps_the_format_dialog() {
    close_press_under(open_placement);
}

// 背景画像の置き方を選ぶダイアログが出ているとき、書式のダイアログの「太字」の位置を押しても、書式は変わらない。
#[test]
fn pressing_a_control_under_the_placement_dialog_changes_nothing() {
    control_press_under(open_placement);
}

// ウィンドウの高さを小さくすると、ウィンドウの下に出た書式のダイアログは、上がる。上がった後は、ダイアログの上の端とタイトルの上の端が、ウィンドウの中にある。ダイアログは、ウィンドウの上の端より上には出ない。
#[test]
fn shrinking_the_window_height_brings_the_dialog_up() {
    let dir = TempDir::new().unwrap();
    let mut runner = show_with_text(&dir, &FakeDialog::default());
    let before = dialog_area(&runner);
    let low = before.top - 1.;

    runner.run_in(|| {
        let mut root_size = Platform::get().current_window().root_size;
        let mut size = *root_size.peek();
        size.height = low;
        root_size.set(size);
    });
    runner.sync_and_update();

    let dialog = dialog_area(&runner);
    let title = label_area(&runner, |text| text == TITLE).unwrap();
    assert!(dialog.top < before.top, "{dialog:?} {before:?}");
    assert!(dialog.top >= 0., "{dialog:?}");
    assert!(dialog.top <= title.top && title.top < low, "{title:?}");
}

// Escを押しても、書式のダイアログは閉じない。
#[test]
fn escape_keeps_the_dialog() {
    let dir = TempDir::new().unwrap();
    let mut runner = show_with_text(&dir, &FakeDialog::default());

    press_escape(&mut runner);

    assert!(is_dialog_shown(&runner));
}

// 文字の色のコードの欄にフォーカスがあるときにEscを押しても、書式のダイアログは閉じない。次のEscでも閉じない。
#[test]
fn escape_with_the_text_color_code_focused_keeps_the_dialog() {
    let dir = TempDir::new().unwrap();
    let mut runner = show_with_text(&dir, &FakeDialog::default());
    let code = group_area(&runner, "文字の色のコード").unwrap().center();
    click(&mut runner, code);

    press_escape(&mut runner);
    assert!(is_dialog_shown(&runner));
    press_escape(&mut runner);

    assert!(is_dialog_shown(&runner));
}

// 台紙の設定のダイアログが書式のダイアログの上に出ているときにEscを1回押すと、台紙の設定のダイアログだけが閉じる。次のEscでも、書式のダイアログは閉じない。
#[test]
fn escape_closes_only_the_settings_dialog_over_the_format_dialog() {
    let dir = TempDir::new().unwrap();
    let mut runner = show_with_text(&dir, &FakeDialog::default());
    let settings = label_area(&runner, |text| text == SETTINGS).unwrap();
    click(&mut runner, settings.center());
    assert!(label_area(&runner, |text| text == SETTINGS_TITLE).is_some());

    press_escape(&mut runner);

    assert!(label_area(&runner, |text| text == SETTINGS_TITLE).is_none());
    assert!(is_dialog_shown(&runner));
    press_escape(&mut runner);
    assert!(is_dialog_shown(&runner));
}

// 保存を確かめるダイアログが書式のダイアログの上に出ているときにEscを1回押すと、確かめるダイアログだけが閉じる。書式のダイアログは残る。
#[test]
fn escape_closes_only_the_question_over_the_format_dialog() {
    let dir = TempDir::new().unwrap();
    let mut runner = show_with_text(&dir, &FakeDialog::default());
    press_new_sheet(&mut runner);
    assert!(super::leaving::has_question(&runner));

    press_escape(&mut runner);

    assert!(!super::leaving::has_question(&runner));
    assert!(is_dialog_shown(&runner));
}

// Escを2回、描き直す前にまとめて押しても、止まらない。書式のダイアログは閉じない。
#[test]
fn escape_twice_in_one_batch_keeps_the_dialog_without_panic() {
    let dir = TempDir::new().unwrap();
    let mut runner = show_with_text(&dir, &FakeDialog::default());

    send_in_one_batch(&mut runner, vec![escape_down(), escape_down()]);

    assert!(is_dialog_shown(&runner));
}

pub(super) fn drag(runner: &mut TestingRunner, from: (f32, f32), by: (f32, f32), up: bool) {
    let cursor = |at: (f32, f32)| (f64::from(at.0), f64::from(at.1)).into();
    runner.send_event(PlatformEvent::Mouse {
        name: MouseEventName::MouseMove,
        cursor: cursor(from),
        button: None,
    });
    runner.sync_and_update();
    for (name, at, button) in [
        (MouseEventName::MouseDown, from, Some(MouseButton::Left)),
        (
            MouseEventName::MouseMove,
            (from.0 + by.0, from.1 + by.1),
            None,
        ),
    ] {
        runner.send_event(PlatformEvent::Mouse {
            name,
            cursor: cursor(at),
            button,
        });
        runner.sync_and_update();
    }
    if up {
        runner.send_event(PlatformEvent::Mouse {
            name: MouseEventName::MouseUp,
            cursor: cursor((from.0 + by.0, from.1 + by.1)),
            button: Some(MouseButton::Left),
        });
        runner.sync_and_update();
    }
}

// タイトルバーをドラッグすると、ダイアログは、動かした分だけ動く。マウスのボタンを離した後にマウスを動かしても、動かない。タイトルバーの外をドラッグしても、動かない。
#[test]
fn dragging_the_title_bar_moves_the_dialog() {
    let dir = TempDir::new().unwrap();
    let mut runner = show_with_text(&dir, &FakeDialog::default());
    let title = label_area(&runner, |text| text == TITLE).unwrap();
    let bold = choice(&runner, BOLD).unwrap().area;
    let from = title.center();

    drag(&mut runner, bold.center(), (30., 20.), true);
    assert_eq!(choice(&runner, BOLD).unwrap().area.left, bold.left);

    drag(&mut runner, from, (60., 40.), true);
    let moved = choice(&runner, BOLD).unwrap().area;
    assert_eq!((moved.left - bold.left, moved.top - bold.top), (60., 40.));
    runner.move_cursor((f64::from(from.0 + 200.), f64::from(from.1 + 200.)));
    runner.sync_and_update();
    assert_eq!(choice(&runner, BOLD).unwrap().area.left, moved.left);
}

// ウィンドウを小さくすると、はみ出た書式のダイアログは、タイトルバーごとウィンドウの中に戻る。
#[test]
fn shrinking_the_window_brings_the_dialog_back_inside() {
    let dir = TempDir::new().unwrap();
    let mut runner = show_with_text(&dir, &FakeDialog::default());
    let before = label_area(&runner, |text| text == TITLE).unwrap();
    assert!(before.right() > 400. && before.bottom() > 110.);

    runner.run_in(|| {
        let mut root_size = Platform::get().current_window().root_size;
        let mut size = *root_size.peek();
        size.width = 400.;
        size.height = 150.;
        root_size.set(size);
    });
    runner.sync_and_update();

    let after = label_area(&runner, |text| text == TITLE).unwrap();
    assert!(after.right() <= 400. && after.bottom() <= 150., "{after:?}");
    assert!(after.left >= 0. && after.top >= 0., "{after:?}");
}

// 欄を押した後で、オブジェクトの一覧の別のテキストオブジェクトを押すと、欄のフォーカスは外れる。Enterを押しても、新しく選んだテキストオブジェクトの書式は変わらない。
#[test]
fn pressing_another_text_object_in_the_panel_takes_the_focus_off_the_control() {
    let dir = TempDir::new().unwrap();
    let dialog = FakeDialog::answering(dir.path().join("formats.zine"));
    let mut runner = opened_with_two(&dir, &dialog);
    let index = item_named(&runner, "下");
    click_item(&mut runner, index);
    press_choice(&mut runner, BOLD);
    let other = item_named(&runner, "上");
    click_item(&mut runner, other);

    send_in_one_batch(&mut runner, vec![enter_down()]);

    assert_eq!(shown_format(&runner), STYLED);
}

pub(super) fn updates_after(
    runner: &mut TestingRunner,
    events: Vec<PlatformEvent>,
) -> Vec<TreeUpdate> {
    let mut updates = Vec::new();
    for event in events {
        runner.send_event(event);
        updates.push(runner.sync_and_update());
    }
    for _ in 0..10 {
        runner.handle_events_immediately();
        updates.push(runner.sync_and_update());
    }
    updates
}

// 書式のダイアログの欄を押し、選択を外し、また選び、閉じても、1回の更新に同じ子が2回出ない。
#[test]
fn the_format_dialog_lists_no_child_twice() {
    let dir = TempDir::new().unwrap();
    let mut runner = show_with_text(&dir, &FakeDialog::default());
    let mut updates = Vec::new();
    let press = click_events(choice(&runner, BOLD).unwrap().area.center());
    updates.extend(updates_after(&mut runner, press));
    let deselect = press_events(&runner, DESELECT);
    updates.extend(updates_after(&mut runner, deselect));
    let select = click_events(items(&runner)[0].area.center());
    updates.extend(updates_after(&mut runner, select));
    let close = click_events(label_area(&runner, |text| text == CLOSE).unwrap().center());
    updates.extend(updates_after(&mut runner, close));

    for update in &updates {
        assert_eq!(duplicate_children(update), Vec::<NodeId>::new());
    }
}

// 書式のダイアログと台紙の設定のダイアログを、どちらを先に開いても、順に閉じても、1回の更新に同じ子が2回出ない。書式のダイアログを「オプション」のボタンで閉じて開き直しても、同じである。
#[test]
fn the_format_and_settings_dialogs_list_no_child_twice_in_either_order() {
    let dir = TempDir::new().unwrap();
    let mut runner = show_with_text(&dir, &FakeDialog::default());
    let mut updates = Vec::new();
    let toggle_format = |runner: &mut TestingRunner, updates: &mut Vec<TreeUpdate>| {
        let events = click_events(options_button(runner).center());
        updates.extend(updates_after(runner, events));
    };
    let open_settings = |runner: &mut TestingRunner, updates: &mut Vec<TreeUpdate>| {
        let events = click_events(
            label_area(runner, |text| text == SETTINGS)
                .unwrap()
                .center(),
        );
        updates.extend(updates_after(runner, events));
    };
    let escape = |runner: &mut TestingRunner, updates: &mut Vec<TreeUpdate>| {
        updates.extend(updates_after(runner, vec![escape_down()]));
    };
    let close_format = |runner: &mut TestingRunner, updates: &mut Vec<TreeUpdate>| {
        let events = click_events(label_area(runner, |text| text == CLOSE).unwrap().center());
        updates.extend(updates_after(runner, events));
    };

    open_settings(&mut runner, &mut updates);
    escape(&mut runner, &mut updates);
    toggle_format(&mut runner, &mut updates);
    assert!(!is_dialog_shown(&runner));
    toggle_format(&mut runner, &mut updates);
    open_settings(&mut runner, &mut updates);
    escape(&mut runner, &mut updates);
    close_format(&mut runner, &mut updates);
    assert!(!is_dialog_shown(&runner));
    toggle_format(&mut runner, &mut updates);
    open_settings(&mut runner, &mut updates);
    escape(&mut runner, &mut updates);

    for update in &updates {
        assert_eq!(duplicate_children(update), Vec::<NodeId>::new());
    }
    assert!(is_dialog_shown(&runner));
}

// 揃えの欄は、左から「左」「中央」「右」「均等配置」「両端揃え」の順に、1行に並び、ダイアログの中に収まる。どの欄も、同じ大きさの正方形のアイコンのボタンである。日本語でも英語でも同じである。
#[test]
fn five_alignment_controls_sit_in_one_row_inside_the_dialog() {
    in_each_language(check_that_the_alignment_controls_sit_in_one_row);
}

fn check_that_the_alignment_controls_sit_in_one_row() {
    let dir = TempDir::new().unwrap();
    let runner = show_with_text(&dir, &FakeDialog::default());

    let dialog = dialog_area(&runner);
    let areas = [
        tr(LEFT, "Left"),
        tr(CENTER, "Center"),
        tr(RIGHT, "Right"),
        tr(JUSTIFY, "Justify"),
        tr(JUSTIFY_ALL, "Justify all"),
    ]
    .map(|name| choice(&runner, name).unwrap().area);

    for pair in areas.windows(2) {
        assert!(pair[0].right() <= pair[1].left, "{pair:?}");
        assert_eq!(pair[0].top, pair[1].top, "{pair:?}");
    }
    for area in areas {
        assert_eq!(area.width, area.height, "{area:?}");
        assert_eq!(area.height, areas[0].height, "{areas:?}");
    }
    assert!(dialog.left <= areas[0].left, "{dialog:?} {areas:?}");
    assert!(areas[4].right() <= dialog.right(), "{dialog:?} {areas:?}");
}

// 太字、斜体、「色」の名前、文字の色の見本のボタン、文字の色のコードの欄は、この順に左から、1行に並び、ダイアログの中に収まる。日本語でも英語でも同じである。
#[test]
fn bold_italic_and_the_text_color_sit_in_one_row_inside_the_dialog() {
    in_each_language(check_that_bold_italic_and_the_text_color_sit_in_one_row);
}

fn check_that_bold_italic_and_the_text_color_sit_in_one_row() {
    let dir = TempDir::new().unwrap();
    let runner = show_with_text(&dir, &FakeDialog::default());

    let dialog = dialog_area(&runner);
    let bold = choice(&runner, tr(BOLD, "Bold")).unwrap().area;
    let italic = choice(&runner, tr(ITALIC, "Italic")).unwrap().area;
    let swatch = button_area(&runner, tr("文字の色", "Text color"));
    let code = group_area(&runner, tr("文字の色のコード", "Text color code")).unwrap();
    let name = label_areas(&runner, tr("色", "Color"))
        .into_iter()
        .find(|name| italic.right() <= name.left && name.right() <= swatch.left)
        .expect("missing the name between the italic control and the swatch");

    let row = [bold, italic, name, swatch, code];
    for pair in row.windows(2) {
        assert!(pair[0].right() <= pair[1].left, "{pair:?}");
    }
    for area in row {
        assert!(
            bold.top <= area.center().1 && area.center().1 <= bold.bottom(),
            "{area:?} {bold:?}"
        );
    }
    assert!(dialog.left <= bold.left, "{dialog:?} {bold:?}");
    assert!(code.right() <= dialog.right(), "{dialog:?} {code:?}");
}

// 「両端揃え」の欄を押すと、テキストオブジェクトは、全行を広げる両端揃えになり、その値で保存される。
#[test]
fn pressing_the_justify_all_control_sets_and_saves_the_alignment_that_justifies_every_line() {
    let dir = TempDir::new().unwrap();
    let saved = dir.path().join("saved.zine");
    let mut runner = show_with_text(&dir, &FakeDialog::answering(saved.clone()));

    press_choice(&mut runner, JUSTIFY_ALL);

    assert_eq!(shown_format(&runner), (false, false, TextAlign::JustifyAll));
    press_save(&mut runner);
    assert_eq!(
        saved_formats(&saved),
        [(false, false, TextAlign::JustifyAll)]
    );
}

// 太字、斜体、揃え、影の欄にマウスを乗せると、欄の名前が出る。太字は「太字」、斜体は「斜体」、揃えは「左揃え」「中央揃え」「右揃え」、影は「影」と出る。乗せる前は、どの名前も出ていない。
#[test]
fn hovering_an_icon_control_shows_its_name() {
    let dir = TempDir::new().unwrap();
    let mut runner = show_with_text(&dir, &FakeDialog::default());
    let controls = [
        (BOLD, "太字"),
        (ITALIC, "斜体"),
        (LEFT, "左揃え"),
        (CENTER, "中央揃え"),
        (RIGHT, "右揃え"),
        (SHADOW, "影"),
    ];
    for (_, tip) in controls {
        assert!(shown_label_area(&runner, tip).is_none(), "{tip}");
    }

    for (name, tip) in controls {
        let center = choice(&runner, name).unwrap().area.center();
        runner.move_cursor((f64::from(center.0), f64::from(center.1)));

        wait_until(&mut runner, &format!("shown: {tip}"), |runner| {
            shown_label_area(runner, tip).is_some()
        });
    }
}

// 「均等配置」の欄にマウスを乗せると「均等配置（最終行左／上揃え）」と出て、「両端揃え」の欄にマウスを乗せると「両端揃え（全行を均等配置）」と出る。英語では、「Justify with last line aligned left/top」と「Justify all lines」である。
#[test]
fn hovering_a_justify_control_shows_its_full_name() {
    in_each_language(check_that_hovering_a_justify_control_shows_its_full_name);
}

fn check_that_hovering_a_justify_control_shows_its_full_name() {
    let dir = TempDir::new().unwrap();
    let mut runner = show_with_text(&dir, &FakeDialog::default());

    for (name, tip) in [
        (
            tr(JUSTIFY, "Justify"),
            tr(JUSTIFY_TIP, "Justify with last line aligned left/top"),
        ),
        (
            tr(JUSTIFY_ALL, "Justify all"),
            tr(JUSTIFY_ALL_TIP, "Justify all lines"),
        ),
    ] {
        let center = choice(&runner, name).unwrap().area.center();
        runner.move_cursor((f64::from(center.0), f64::from(center.1)));

        wait_until(&mut runner, &format!("shown: {tip}"), |runner| {
            shown_label_area(runner, tip).is_some()
        });
    }
}
