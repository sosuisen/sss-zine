use std::{
    fs,
    io::{Cursor, Write},
    path::{Path, PathBuf},
    time::Duration,
};

use accesskit::{Action, ActionRequest, NodeId, Toggled, TreeId, TreeUpdate};
use freya_testing::prelude::*;
use image::{Rgb, RgbImage};
use sss_zine_core::{MAX_SAVE_FILE_SIZE, TextAlign, read_zine};
use tempfile::TempDir;
use zip::{CompressionMethod, ZipWriter, write::SimpleFileOptions};

use super::accessibility::duplicate_children;
use super::escape::escape_down;
use super::leaving::{press_answer, press_discard, press_new_sheet, press_open};
use super::saving::{FakeDialog, press_save, show};
use super::selection::click_item;
use super::sheet_size_dialog::{group_area, send_in_one_batch, typed_character};
use super::sheet_view::{Area, area_of, label_area};
use super::text::{add_sample_text, click, items};
use super::text_color_field::{click_events, delete_events, press_events};
use super::typing::shown_texts;

const FORMAT: &str = "書式";
const TITLE: &str = "文字の書式";
const CLOSE: &str = "閉じる";
const DESELECT: &str = "選択解除";
const SETTINGS: &str = "設定";
const SETTINGS_TITLE: &str = "台紙の設定";
const BOLD: &str = "太字";
const ITALIC: &str = "斜体";
const LEFT: &str = "左";
const CENTER: &str = "中央";
const RIGHT: &str = "右";
const JUSTIFY: &str = "両端揃え";
const NEW_TEXT: &str = "テキスト";

type Format = (bool, bool, TextAlign);
const PLAIN: Format = (false, false, TextAlign::Left);
const STYLED: Format = (true, true, TextAlign::Center);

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

pub(super) fn press_format_button(runner: &mut TestingRunner) {
    let button = label_area(runner, |text| text == FORMAT).expect("missing the format button");
    click(runner, button.center());
}

fn press_close(runner: &mut TestingRunner) {
    let button = label_area(runner, |text| text == CLOSE).expect("missing the close button");
    click(runner, button.center());
}

pub(super) fn press_escape(runner: &mut TestingRunner) {
    runner.press_key(Key::Named(NamedKey::Escape));
    runner.poll(Duration::from_millis(10), Duration::from_millis(300));
}

fn shown_format(runner: &TestingRunner) -> Format {
    let is_selected = |name| choice(runner, name).expect(name).is_selected;
    let align = [
        (LEFT, TextAlign::Left),
        (CENTER, TextAlign::Center),
        (RIGHT, TextAlign::Right),
        (JUSTIFY, TextAlign::Justify),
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

// 書式のボタンは、テキストオブジェクトを選んでいる間だけ、ツールバーの文字の色のコードの欄の右に出る。
#[test]
fn format_button_is_right_of_the_color_code_only_while_a_text_object_is_selected() {
    let dir = TempDir::new().unwrap();
    let mut runner = show(&dir, &FakeDialog::default());
    assert!(label_area(&runner, |text| text == FORMAT).is_none());

    add_sample_text(&mut runner);

    let code = group_area(&runner, "文字の色のコード").expect("missing the color code field");
    let button = label_area(&runner, |text| text == FORMAT).expect("missing the format button");
    assert!(code.right() <= button.left, "{code:?} {button:?}");
    assert!((button.center().1 - code.center().1).abs() < 4.);
    press_deselect(&mut runner);
    assert!(label_area(&runner, |text| text == FORMAT).is_none());
}

pub(super) fn press_deselect(runner: &mut TestingRunner) {
    let button = label_area(runner, |text| text == DESELECT).expect("missing the button");
    click(runner, button.center());
}

// 太字と斜体の欄はチェックボックス、4つの揃えの欄はラジオボタンの役割を持ち、選んでいるかどうかを「切り替えの状態」で伝える。
#[test]
fn bold_and_italic_are_check_boxes_and_the_aligns_are_radio_buttons() {
    let dir = TempDir::new().unwrap();
    let mut runner = show_with_text(&dir, &FakeDialog::default());
    press_format_button(&mut runner);

    for name in [BOLD, ITALIC] {
        assert_eq!(
            choice(&runner, name).unwrap().role,
            AccessibilityRole::CheckBox
        );
    }
    for name in [LEFT, CENTER, RIGHT, JUSTIFY] {
        assert_eq!(
            choice(&runner, name).unwrap().role,
            AccessibilityRole::RadioButton
        );
    }
    assert!(choice(&runner, LEFT).unwrap().is_selected);
    assert!(!choice(&runner, BOLD).unwrap().is_selected);
}

// 書式のボタンを押すと、書式のダイアログが出る。太字、斜体、4つの揃えの欄と「閉じる」だけが、ダイアログにある。ダイアログは、台紙を隠す背景を持たない。
#[test]
fn pressing_the_format_button_shows_the_dialog_with_its_controls() {
    let dir = TempDir::new().unwrap();
    let mut runner = show_with_text(&dir, &FakeDialog::default());
    assert!(!is_dialog_shown(&runner));

    press_format_button(&mut runner);

    assert!(is_dialog_shown(&runner));
    for name in [BOLD, ITALIC, LEFT, CENTER, RIGHT, JUSTIFY] {
        assert!(choice(&runner, name).is_some(), "{name}");
    }
    assert!(label_area(&runner, |text| text == CLOSE).is_some());
    assert_eq!(shown_format(&runner), PLAIN);
    assert!(!choice(&runner, BOLD).unwrap().is_disabled);
}

// 「閉じる」を押すと、書式のダイアログが閉じる。もう一度書式のボタンを押すと、また出る。
#[test]
fn close_button_closes_the_dialog_and_the_format_button_opens_it_again() {
    let dir = TempDir::new().unwrap();
    let mut runner = show_with_text(&dir, &FakeDialog::default());
    press_format_button(&mut runner);

    press_close(&mut runner);
    assert!(!is_dialog_shown(&runner));
    press_format_button(&mut runner);

    assert!(is_dialog_shown(&runner));
}

// ダイアログは、選択しているテキストオブジェクトの書式を示し、別のテキストオブジェクトを選ぶと、その書式に変わる。
#[test]
fn dialog_follows_the_selected_text_object() {
    let dir = TempDir::new().unwrap();
    let mut runner = opened_with_two(&dir, &FakeDialog::default());
    let index = item_named(&runner, "上");
    click_item(&mut runner, index);
    press_format_button(&mut runner);
    assert_eq!(shown_format(&runner), STYLED);

    let index = item_named(&runner, "下");
    click_item(&mut runner, index);

    assert_eq!(shown_format(&runner), PLAIN);
}

// テキストオブジェクトを選んでいないとき、ダイアログの欄は押せない。押しても、書式は変わらない。選び直すと、また押せる。
#[test]
fn controls_are_disabled_while_no_text_object_is_selected() {
    let dir = TempDir::new().unwrap();
    let saved = dir.path().join("sample.zine");
    let mut runner = show_with_text(&dir, &FakeDialog::answering(saved.clone()));
    press_format_button(&mut runner);

    press_deselect(&mut runner);

    for name in [BOLD, ITALIC, LEFT, CENTER, RIGHT, JUSTIFY] {
        assert!(choice(&runner, name).unwrap().is_disabled, "{name}");
    }
    press_choice(&mut runner, BOLD);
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
    press_format_button(&mut runner);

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
    press_format_button(&mut runner);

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
    press_format_button(&mut runner);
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
    press_format_button(&mut runner);
    press_choice(&mut runner, BOLD);

    let area = super::text::text_areas(&runner)[0];
    click(&mut runner, (area.left + 4., area.top + 4.));
    runner.write_text("x");
    runner.poll(Duration::from_millis(10), Duration::from_millis(300));

    assert!(is_dialog_shown(&runner));
    assert_eq!(shown_characters(&runner), [format!("x{NEW_TEXT}")]);
}

// ダイアログの欄にフォーカスがあるときに打った文字は、選んでいるテキストオブジェクトに入らない。
#[test]
fn keys_typed_with_a_control_focused_do_not_reach_the_text_object() {
    let dir = TempDir::new().unwrap();
    let mut runner = show_with_text(&dir, &FakeDialog::default());
    press_format_button(&mut runner);
    press_choice(&mut runner, ITALIC);

    runner.write_text("x");
    runner.poll(Duration::from_millis(10), Duration::from_millis(300));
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
    runner.poll(Duration::from_millis(10), Duration::from_millis(300));
}

// フォーカスのあるダイアログの欄でEnterを押すと、その欄を押したことになる。
#[test]
fn enter_on_a_focused_control_presses_it() {
    let dir = TempDir::new().unwrap();
    let mut runner = show_with_text(&dir, &FakeDialog::default());
    press_format_button(&mut runner);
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
    press_format_button(&mut runner);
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
    press_format_button(&mut runner);
    press_choice(&mut runner, ITALIC);
    let press = delete_events(&runner);
    let italic = choice(&runner, ITALIC).unwrap().id;

    send_up_with_click_on(&mut runner, press, italic);

    assert!(shown_characters(&runner).is_empty());
    assert!(choice(&runner, ITALIC).unwrap().is_disabled);
}

// 別のテキストオブジェクトを選ぶ押下と、欄への補助技術の押下が、描き直す前にまとめて届いても、止まらない。新しく選んだテキストオブジェクトの書式は変わらない。
#[test]
fn click_on_a_control_in_the_same_batch_as_selecting_another_text_object_changes_nothing() {
    let dir = TempDir::new().unwrap();
    let dialog = FakeDialog::answering(dir.path().join("formats.zine"));
    let mut runner = opened_with_two(&dir, &dialog);
    let index = item_named(&runner, "下");
    click_item(&mut runner, index);
    press_format_button(&mut runner);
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
    press_format_button(&mut runner);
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

// ダイアログを開いたまま、保存したファイルを開いて台紙が置き換わっても、止まらない。ダイアログは残り、欄は選択がないので押せない。
#[test]
fn opening_a_file_keeps_the_dialog_with_the_controls_disabled() {
    let dir = TempDir::new().unwrap();
    let dialog = FakeDialog::default();
    dialog.open(Some(file_with_two_formats(dir.path())));
    let mut runner = show_with_text(&dir, &dialog);
    press_format_button(&mut runner);

    press_open(&mut runner);
    press_discard(&mut runner);
    runner.sync_and_update();

    assert!(is_dialog_shown(&runner));
    assert!(choice(&runner, BOLD).unwrap().is_disabled);
}

// ダイアログを動かして開いたまま、新しい台紙にしても、ダイアログは同じ位置に残る。選んでいるテキストオブジェクトがないので、欄は押せない。
#[test]
fn making_a_new_sheet_keeps_the_dialog_where_it_was() {
    let dir = TempDir::new().unwrap();
    let mut runner = show_with_text(&dir, &FakeDialog::default());
    press_format_button(&mut runner);
    let title = label_area(&runner, |text| text == TITLE).unwrap();
    drag(&mut runner, title.center(), (60., 40.), true);
    let moved = label_area(&runner, |text| text == TITLE).unwrap();
    assert_ne!(moved.left, title.left);

    press_new_sheet(&mut runner);
    press_discard(&mut runner);
    press_answer(&mut runner, "作成");

    let kept = label_area(&runner, |text| text == TITLE).expect("the dialog is closed");
    assert_eq!((kept.left, kept.top), (moved.left, moved.top));
    assert!(choice(&runner, BOLD).unwrap().is_disabled);
}

// 保存を確かめるダイアログが出ている間、書式のダイアログの欄は、補助技術の押下も受けない。「保存しない」で開いた台紙のテキストオブジェクトの書式は、変わらない。
#[test]
fn controls_refuse_an_accessibility_click_while_the_question_is_shown() {
    let dir = TempDir::new().unwrap();
    let dialog = FakeDialog::default();
    dialog.open(Some(file_with_two_formats(dir.path())));
    let mut runner = show_with_text(&dir, &dialog);
    press_format_button(&mut runner);
    press_choice(&mut runner, BOLD);
    press_open(&mut runner);
    let bold = choice(&runner, BOLD).unwrap().id;

    assert!(!runner.send_accessibility_action(click_action(bold)));
    press_discard(&mut runner);
    runner.poll(Duration::from_millis(10), Duration::from_millis(300));

    assert!(is_dialog_shown(&runner));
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
    press_format_button(&mut runner);
    let at = label_area(&runner, |text| text == CLOSE).unwrap().center();
    open(&mut runner);

    click(&mut runner, at);

    assert!(is_dialog_shown(&runner));
}

fn control_press_under(open: fn(&mut TestingRunner)) {
    let dir = TempDir::new().unwrap();
    let mut runner = show_choosing_an_image(&dir);
    press_format_button(&mut runner);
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

// ウィンドウの高さを小さくすると、書式のダイアログは、タイトルバーの上の端がウィンドウの下の端から40pxの位置に来るまで、上がる。
#[test]
fn shrinking_the_window_height_brings_the_dialog_up() {
    let dir = TempDir::new().unwrap();
    let mut runner = show_with_text(&dir, &FakeDialog::default());
    press_format_button(&mut runner);

    runner.run_in(|| {
        let mut root_size = Platform::get().current_window().root_size;
        let mut size = *root_size.peek();
        size.height = 100.;
        root_size.set(size);
    });
    runner.sync_and_update();

    let title = label_area(&runner, |text| text == TITLE).unwrap();
    assert!((title.top - (100. - 40. + 8.)).abs() < 1., "{title:?}");
}

// Escを押すと、書式のダイアログが閉じる。
#[test]
fn escape_closes_the_dialog() {
    let dir = TempDir::new().unwrap();
    let mut runner = show_with_text(&dir, &FakeDialog::default());
    press_format_button(&mut runner);

    press_escape(&mut runner);

    assert!(!is_dialog_shown(&runner));
}

// ツールバーの文字の色のコードの欄にフォーカスがあるときにEscを押すと、書式のダイアログは閉じない。次のEscで閉じる。
#[test]
fn escape_with_a_toolbar_field_focused_keeps_the_dialog_once() {
    let dir = TempDir::new().unwrap();
    let mut runner = show_with_text(&dir, &FakeDialog::default());
    press_format_button(&mut runner);
    let code = group_area(&runner, "文字の色のコード").unwrap().center();
    click(&mut runner, code);

    press_escape(&mut runner);
    assert!(is_dialog_shown(&runner));
    press_escape(&mut runner);

    assert!(!is_dialog_shown(&runner));
}

// 台紙の設定のダイアログが書式のダイアログの上に出ているときにEscを1回押すと、台紙の設定のダイアログだけが閉じる。次のEscで、書式のダイアログが閉じる。
#[test]
fn escape_closes_only_the_settings_dialog_over_the_format_dialog() {
    let dir = TempDir::new().unwrap();
    let mut runner = show_with_text(&dir, &FakeDialog::default());
    press_format_button(&mut runner);
    let settings = label_area(&runner, |text| text == SETTINGS).unwrap();
    click(&mut runner, settings.center());
    assert!(label_area(&runner, |text| text == SETTINGS_TITLE).is_some());

    press_escape(&mut runner);

    assert!(label_area(&runner, |text| text == SETTINGS_TITLE).is_none());
    assert!(is_dialog_shown(&runner));
    press_escape(&mut runner);
    assert!(!is_dialog_shown(&runner));
}

// 保存を確かめるダイアログが書式のダイアログの上に出ているときにEscを1回押すと、確かめるダイアログだけが閉じる。書式のダイアログは残る。
#[test]
fn escape_closes_only_the_question_over_the_format_dialog() {
    let dir = TempDir::new().unwrap();
    let mut runner = show_with_text(&dir, &FakeDialog::default());
    press_format_button(&mut runner);
    press_new_sheet(&mut runner);
    assert!(super::leaving::has_question(&runner));

    press_escape(&mut runner);

    assert!(!super::leaving::has_question(&runner));
    assert!(is_dialog_shown(&runner));
}

// Escを2回、描き直す前にまとめて押しても、止まらない。書式のダイアログは閉じる。
#[test]
fn escape_twice_in_one_batch_closes_the_dialog_without_panic() {
    let dir = TempDir::new().unwrap();
    let mut runner = show_with_text(&dir, &FakeDialog::default());
    press_format_button(&mut runner);

    send_in_one_batch(&mut runner, vec![escape_down(), escape_down()]);

    assert!(!is_dialog_shown(&runner));
}

fn drag(runner: &mut TestingRunner, from: (f32, f32), by: (f32, f32), up: bool) {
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
    press_format_button(&mut runner);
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
    press_format_button(&mut runner);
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
    press_format_button(&mut runner);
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

// 書式のダイアログを開き、欄を押し、選択を外し、また選び、閉じても、1回の更新に同じ子が2回出ない。
#[test]
fn the_format_dialog_lists_no_child_twice() {
    let dir = TempDir::new().unwrap();
    let mut runner = show_with_text(&dir, &FakeDialog::default());
    let mut updates = Vec::new();
    let open = click_events(label_area(&runner, |text| text == FORMAT).unwrap().center());
    updates.extend(updates_after(&mut runner, open));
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

// 書式のダイアログと台紙の設定のダイアログを、どちらを先に開いても、順に閉じても、1回の更新に同じ子が2回出ない。
#[test]
fn the_format_and_settings_dialogs_list_no_child_twice_in_either_order() {
    let dir = TempDir::new().unwrap();
    let mut runner = show_with_text(&dir, &FakeDialog::default());
    let mut updates = Vec::new();
    let open_format = |runner: &mut TestingRunner, updates: &mut Vec<TreeUpdate>| {
        let events = click_events(label_area(runner, |text| text == FORMAT).unwrap().center());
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

    open_settings(&mut runner, &mut updates);
    escape(&mut runner, &mut updates);
    open_format(&mut runner, &mut updates);
    open_settings(&mut runner, &mut updates);
    escape(&mut runner, &mut updates);
    escape(&mut runner, &mut updates);
    open_format(&mut runner, &mut updates);
    open_settings(&mut runner, &mut updates);
    escape(&mut runner, &mut updates);

    for update in &updates {
        assert_eq!(duplicate_children(update), Vec::<NodeId>::new());
    }
    assert!(is_dialog_shown(&runner));
}
