use std::{
    fs,
    io::{Cursor, Write},
    path::{Path, PathBuf},
    time::Duration,
};

use accesskit::{NodeId, TreeUpdate};
use freya::prelude::*;
use freya_testing::prelude::*;
use sss_zine_core::{MAX_SAVE_FILE_SIZE, read_zine};
use tempfile::TempDir;
use zip::{CompressionMethod, ZipWriter, write::SimpleFileOptions};

use super::SHORTCUT_KEY;
use super::accessibility::duplicate_children;
use super::escape::escape_down;
use super::format_dialog::{
    is_dialog_shown, item_named, open_placement, open_question, open_settings, open_size_dialog,
    press_deselect, press_escape, press_format_button, settings_text, show_choosing_an_image,
    show_with_text, updates_after,
};
use super::leaving::{press_discard, press_open};
use super::saving::{FakeDialog, press_save, show};
use super::selection::click_item;
use super::sheet_size_dialog::group_area;
use super::sheet_view::{Area, area_of, label_area};
use super::text::{click, items, press_add_text};
use super::text_color_field::{click_events, delete_events, press_events, send_up_with_a_key};

const LETTER_SPACING: &str = "文字の間隔";
const LINE_HEIGHT: &str = "行の高さ";
const AUTO: &str = "自動";
const TEXT_OBJECT: &str = "テキストのオブジェクト";
const FORMAT: &str = "書式";
const SETTINGS: &str = "設定";

type Values = (i32, Option<u32>);

pub(super) struct Input {
    pub(super) area: Area,
    pub(super) text: String,
    pub(super) is_disabled: bool,
}

pub(super) fn input(runner: &TestingRunner, name: &str) -> Input {
    let group = group_area(runner, name).unwrap_or_else(|| panic!("missing the group: {name}"));
    let mut inputs = runner.find_many(|node, element| {
        let accessibility = element.accessibility();
        let area = area_of(&node);
        let is_inside = group.left <= area.left
            && area.right() <= group.right()
            && group.top <= area.top
            && area.bottom() <= group.bottom();
        (accessibility.builder.role() == AccessibilityRole::TextInput && is_inside).then(|| Input {
            area,
            text: accessibility.builder.label().unwrap_or_default().to_owned(),
            is_disabled: accessibility.builder.is_disabled(),
        })
    });
    assert_eq!(inputs.len(), 1, "{name}");
    inputs.remove(0)
}

fn shown_texts(runner: &TestingRunner) -> (String, String) {
    (
        input(runner, LETTER_SPACING).text,
        input(runner, LINE_HEIGHT).text,
    )
}

pub(super) fn focus(runner: &mut TestingRunner, name: &str) {
    let (x, y) = input(runner, name).area.center();
    let center = (f64::from(x), f64::from(y));
    runner.press_cursor(center);
    runner.sync_and_update();
    runner.release_cursor(center);
    runner.poll(Duration::from_millis(10), Duration::from_millis(300));
}

pub(super) fn replace(runner: &mut TestingRunner, name: &str, text: &str) {
    focus(runner, name);
    runner.send_event(PlatformEvent::Keyboard {
        name: KeyboardEventName::KeyDown,
        key: Key::Character("a".to_owned()),
        code: Code::KeyA,
        modifiers: SHORTCUT_KEY,
    });
    runner.sync_and_update();
    if text.is_empty() {
        runner.press_key(Key::Named(NamedKey::Backspace));
    } else {
        runner.write_text(text);
    }
    runner.sync_and_update();
}

fn leave_by(runner: &mut TestingRunner, key: NamedKey) {
    runner.press_key(Key::Named(key));
    runner.poll(Duration::from_millis(10), Duration::from_millis(300));
}

fn drawn_values(runner: &TestingRunner) -> Vec<Values> {
    runner.find_many(|_, element| {
        if element.accessibility().builder.label() != Some(TEXT_OBJECT) {
            return None;
        }
        let paragraph = Paragraph::try_downcast(element)?;
        let font_size = f32::from(paragraph.text_style_data.font_size?);
        let spacing = paragraph
            .text_style_data
            .letter_spacing
            .map_or(0., f32::from);
        Some((
            (spacing / font_size * 100.).round() as i32,
            paragraph
                .line_height
                .map(|height| (height * 100.).round() as u32),
        ))
    })
}

fn file_with_two(dir: &Path) -> PathBuf {
    let manifest = r#"{"version": 1, "sheet": {"width": 600, "height": 400}, "objects": [
        {"type": "text", "x": 0, "y": 0, "width": 200, "height": 100, "font_size": 32, "letter_spacing": -20, "line_height": 150, "text": "下"},
        {"type": "text", "x": 300, "y": 200, "width": 200, "height": 100, "font_size": 32, "letter_spacing": 30, "text": "上"}
    ]}"#;
    let mut zip = ZipWriter::new(Cursor::new(Vec::new()));
    let options = SimpleFileOptions::default().compression_method(CompressionMethod::Stored);
    zip.start_file("manifest.json", options).unwrap();
    zip.write_all(manifest.as_bytes()).unwrap();
    let path = dir.join("spacing.zine");
    fs::write(&path, zip.finish().unwrap().into_inner()).unwrap();
    path
}

fn opened_with_two(dir: &TempDir, dialog: &FakeDialog) -> TestingRunner {
    dialog.open(Some(file_with_two(dir.path())));
    let mut runner = show(dir, dialog);
    press_open(&mut runner);
    press_discard(&mut runner);
    runner.sync_and_update();
    runner
}

fn saved_values(path: &Path) -> Vec<Values> {
    let sheet = read_zine(&fs::read(path).unwrap(), MAX_SAVE_FILE_SIZE).unwrap();
    sheet
        .objects()
        .iter()
        .map(|object| {
            let text = object.as_text().unwrap();
            (text.letter_spacing().get(), text.line_height().get())
        })
        .collect()
}

fn with_dialog() -> (TempDir, TestingRunner) {
    let dir = TempDir::new().unwrap();
    let mut runner = show_with_text(&dir, &FakeDialog::default());
    press_format_button(&mut runner);
    (dir, runner)
}

// 書式のダイアログには、「文字の間隔」と「行の高さ」の入力欄がある。テキストオブジェクトの文字の間隔と行の高さを示し、行の高さが「自動」のときは「自動」と出る。別のテキストオブジェクトを選ぶと、その値に変わる。
#[test]
fn dialog_shows_the_spacing_of_the_selected_text_object() {
    let dir = TempDir::new().unwrap();
    let mut runner = opened_with_two(&dir, &FakeDialog::default());
    let index = item_named(&runner, "下");
    click_item(&mut runner, index);
    press_format_button(&mut runner);
    assert_eq!(shown_texts(&runner), ("-20".to_owned(), "150".to_owned()));

    let index = item_named(&runner, "上");
    click_item(&mut runner, index);

    assert_eq!(shown_texts(&runner), ("30".to_owned(), AUTO.to_owned()));
}

// 欄にフォーカスがあるまま、オブジェクトの一覧で別のテキストオブジェクトを選ぶと、2つの欄は、そのテキストオブジェクトの値になる。
#[test]
fn fields_follow_the_text_object_selected_while_a_field_has_the_focus() {
    for name in [LETTER_SPACING, LINE_HEIGHT] {
        let dir = TempDir::new().unwrap();
        let mut runner = opened_with_two(&dir, &FakeDialog::default());
        let index = item_named(&runner, "下");
        click_item(&mut runner, index);
        press_format_button(&mut runner);
        replace(&mut runner, name, "9x");

        let other = item_named(&runner, "上");
        click_item(&mut runner, other);

        assert_eq!(
            shown_texts(&runner),
            ("30".to_owned(), AUTO.to_owned()),
            "{name}"
        );
    }
}

// 新しいテキストオブジェクトを選んでダイアログを開くと、文字の間隔は0で、行の高さは「自動」と出る。
#[test]
fn dialog_shows_the_defaults_for_a_new_text_object() {
    let (_dir, runner) = with_dialog();

    assert_eq!(shown_texts(&runner), ("0".to_owned(), AUTO.to_owned()));
}

// 2つの欄は、入力欄を包むグループの名前として、「文字の間隔」と「行の高さ」を持つ。ダイアログに見える文字としても出る。
#[test]
fn fields_have_group_names_and_visible_labels() {
    let (_dir, runner) = with_dialog();

    for name in [LETTER_SPACING, LINE_HEIGHT] {
        assert!(group_area(&runner, name).is_some(), "{name}");
        assert!(label_area(&runner, |text| text == name).is_some(), "{name}");
    }
}

pub(super) fn dialog_area(runner: &TestingRunner) -> Area {
    runner
        .find(|node, element| {
            let accessibility = element.accessibility();
            (accessibility.builder.role() == AccessibilityRole::Dialog
                && accessibility.builder.label() == Some("文字の書式"))
            .then(|| area_of(&node))
        })
        .expect("missing the format dialog")
}

// 欄の右の範囲は、どちらの欄でも折り返さず、欄の名前と同じ1行の高さで出る。
#[test]
fn ranges_of_the_fields_stay_on_one_line() {
    let (_dir, runner) = with_dialog();

    for (name, range) in [(LETTER_SPACING, "(-50%-200%)"), (LINE_HEIGHT, "(50%-500%)")] {
        let name_area = label_area(&runner, |text| text == name).expect("missing the name");
        let range_area = label_area(&runner, |text| text == range).expect("missing the range");

        assert!(
            range_area.height <= name_area.height * 1.5,
            "{range}: {range_area:?} {name_area:?}"
        );
    }
}

// 文字の間隔の欄の右に、受け入れる範囲の「(-50%-200%)」が、ダイアログの中に収まって出る。
#[test]
fn letter_spacing_field_shows_its_range_on_its_right() {
    let (_dir, runner) = with_dialog();
    let field = input(&runner, LETTER_SPACING).area;
    let dialog = dialog_area(&runner);

    let range = label_area(&runner, |text| text == "(-50%-200%)").expect("missing the range");

    assert!(range.left >= field.right(), "{range:?} {field:?}");
    assert!(range.right() <= dialog.right(), "{range:?} {dialog:?}");
    let (_, y) = range.center();
    assert!(
        (field.top..=field.bottom()).contains(&y),
        "{range:?} {field:?}"
    );
}

// 行の高さの欄の右に、受け入れる範囲の「(50%-500%)」が、ダイアログの中に収まって出る。
#[test]
fn line_height_field_shows_its_range_on_its_right() {
    let (_dir, runner) = with_dialog();
    let field = input(&runner, LINE_HEIGHT).area;
    let dialog = dialog_area(&runner);

    let range = label_area(&runner, |text| text == "(50%-500%)").expect("missing the range");

    assert!(range.left >= field.right(), "{range:?} {field:?}");
    assert!(range.right() <= dialog.right(), "{range:?} {dialog:?}");
    let (_, y) = range.center();
    assert!(
        (field.top..=field.bottom()).contains(&y),
        "{range:?} {field:?}"
    );
}

// 文字の間隔の欄に-50から200までの整数が入るたびに、Enterを押さなくても、選んでいるテキストオブジェクトの文字の間隔が変わり、画面の文字も変わる。打った数字は、テキストオブジェクトの文字には入らない。
#[test]
fn typed_letter_spacing_applies_at_once() {
    let (_dir, mut runner) = with_dialog();

    replace(&mut runner, LETTER_SPACING, "-5");
    assert_eq!(drawn_values(&runner), [(-5, None)]);

    runner.write_text("0");
    runner.sync_and_update();

    assert_eq!(drawn_values(&runner), [(-50, None)]);
    assert_eq!(input(&runner, LETTER_SPACING).text, "-50");
    assert_eq!(items(&runner)[0].name, "テキスト");
}

// 書式のダイアログの欄にフォーカスがあるときに、ショートカットのキーと「0」を押しても、欄の文字も文字の間隔も変わらない。
#[test]
fn shortcut_key_and_zero_type_nothing_into_a_spacing_field() {
    let (_dir, mut runner) = with_dialog();
    replace(&mut runner, LETTER_SPACING, "5");

    runner.send_event(PlatformEvent::Keyboard {
        name: KeyboardEventName::KeyDown,
        key: Key::Character("0".to_owned()),
        code: Code::Digit0,
        modifiers: SHORTCUT_KEY,
    });
    runner.sync_and_update();

    assert_eq!(input(&runner, LETTER_SPACING).text, "5");
    assert_eq!(drawn_values(&runner), [(5, None)]);
}

// 行の高さの欄に50から500までの整数が入るたびに、すぐに行の高さが変わる。空にすると「自動」に戻る。
#[test]
fn typed_line_height_applies_at_once_and_empty_means_auto() {
    let (_dir, mut runner) = with_dialog();

    replace(&mut runner, LINE_HEIGHT, "15");
    assert_eq!(drawn_values(&runner), [(0, None)]);
    runner.write_text("0");
    runner.sync_and_update();
    assert_eq!(drawn_values(&runner), [(0, Some(150))]);

    replace(&mut runner, LINE_HEIGHT, "");

    assert_eq!(drawn_values(&runner), [(0, None)]);
}

// 文字の間隔の範囲の端の-50と200は受け入れる。-51、201、数でない文字、小数、空は、変えず、最後の正しい値のままである。欄には、打った文字がそのまま出る。
#[test]
fn letter_spacing_takes_only_whole_numbers_from_minus_50_to_200() {
    let (_dir, mut runner) = with_dialog();

    for (text, expected) in [
        ("-50", -50),
        ("-51", -50),
        ("200", 200),
        ("201", 200),
        ("12a", 200),
        ("1.5", 200),
        ("", 200),
        ("0", 0),
        ("-1", -1),
    ] {
        replace(&mut runner, LETTER_SPACING, text);

        assert_eq!(drawn_values(&runner), [(expected, None)], "{text:?}");
        assert_eq!(input(&runner, LETTER_SPACING).text, text);
    }
}

// 行の高さの範囲の端の50と500は受け入れる。49、501、0、負の数、数でない文字、小数は、変えず、最後の正しい値のままである。
#[test]
fn line_height_takes_only_whole_numbers_from_50_to_500() {
    let (_dir, mut runner) = with_dialog();

    for (text, expected) in [
        ("50", Some(50)),
        ("49", Some(50)),
        ("500", Some(500)),
        ("501", Some(500)),
        ("0", Some(500)),
        ("-60", Some(500)),
        ("12a", Some(500)),
        ("1.5", Some(500)),
        ("51", Some(51)),
    ] {
        replace(&mut runner, LINE_HEIGHT, text);

        assert_eq!(drawn_values(&runner), [(0, expected)], "{text:?}");
        assert_eq!(input(&runner, LINE_HEIGHT).text, text);
    }
}

// 正しくない文字列のまま、欄からフォーカスが外れると、欄は、テキストオブジェクトの今の値の表示に戻る。Enterでも、Escでも、同じである。
#[test]
fn field_shows_the_real_value_again_when_it_loses_the_focus() {
    for key in [NamedKey::Enter, NamedKey::Escape] {
        let (_dir, mut runner) = with_dialog();
        replace(&mut runner, LETTER_SPACING, "40");
        replace(&mut runner, LINE_HEIGHT, "120");
        replace(&mut runner, LINE_HEIGHT, "9x");
        leave_by(&mut runner, key);
        assert_eq!(input(&runner, LINE_HEIGHT).text, "120", "{key:?}");

        replace(&mut runner, LETTER_SPACING, "abc");
        leave_by(&mut runner, key);

        assert_eq!(input(&runner, LETTER_SPACING).text, "40", "{key:?}");
        assert_eq!(drawn_values(&runner), [(40, Some(120))]);
    }
}

// 文字の間隔を変えても行の高さは変わらず、行の高さを変えても文字の間隔は変わらない。
#[test]
fn changing_one_field_keeps_the_other() {
    let (_dir, mut runner) = with_dialog();
    replace(&mut runner, LETTER_SPACING, "25");
    replace(&mut runner, LINE_HEIGHT, "300");
    assert_eq!(drawn_values(&runner), [(25, Some(300))]);

    replace(&mut runner, LETTER_SPACING, "-25");

    assert_eq!(drawn_values(&runner), [(-25, Some(300))]);
}

// 欄に打っても、ほかのテキストオブジェクトは変わらない。保存したファイルにも、選んでいるテキストオブジェクトの値だけが入る。
#[test]
fn typed_value_is_saved_for_the_selected_text_object_only() {
    let dir = TempDir::new().unwrap();
    let saved = dir.path().join("spacing.zine");
    let mut runner = opened_with_two(&dir, &FakeDialog::answering(saved.clone()));
    let index = item_named(&runner, "上");
    click_item(&mut runner, index);
    press_format_button(&mut runner);

    replace(&mut runner, LETTER_SPACING, "75");
    replace(&mut runner, LINE_HEIGHT, "250");
    press_save(&mut runner);

    assert_eq!(saved_values(&saved), [(-20, Some(150)), (75, Some(250))]);
}

// 欄に打った値は、設定のファイルに書かれ、次に足すテキストオブジェクトの値になる。
#[test]
fn typed_value_is_written_to_the_settings_and_used_for_the_next_text_object() {
    let (dir, mut runner) = with_dialog();

    replace(&mut runner, LETTER_SPACING, "30");
    replace(&mut runner, LINE_HEIGHT, "200");
    press_add_text(&mut runner);

    let settings = settings_text(&dir);
    assert!(
        settings.contains(r#""text_letter_spacing": 30"#),
        "{settings}"
    );
    assert!(
        settings.contains(r#""text_line_height": 200"#),
        "{settings}"
    );
    assert_eq!(drawn_values(&runner), [(30, Some(200)), (30, Some(200))]);
}

// 選択を外すと、2つの欄は、ダイアログごと消える。選び直すと、また出て、押せる。
#[test]
fn fields_are_usable_again_after_selecting_the_text_object_again() {
    let (_dir, mut runner) = with_dialog();
    assert!(!input(&runner, LETTER_SPACING).is_disabled);
    assert!(!input(&runner, LINE_HEIGHT).is_disabled);

    press_deselect(&mut runner);

    assert!(group_area(&runner, LETTER_SPACING).is_none());
    assert!(group_area(&runner, LINE_HEIGHT).is_none());
    click_item(&mut runner, 0);
    assert!(!input(&runner, LETTER_SPACING).is_disabled);
    assert!(!input(&runner, LINE_HEIGHT).is_disabled);
}

fn disabled_under(open: fn(&mut TestingRunner)) {
    let dir = TempDir::new().unwrap();
    let mut runner = show_choosing_an_image(&dir);
    press_format_button(&mut runner);
    let at = input(&runner, LETTER_SPACING).area.center();
    open(&mut runner);
    assert!(input(&runner, LETTER_SPACING).is_disabled);
    assert!(input(&runner, LINE_HEIGHT).is_disabled);

    click(&mut runner, at);
    runner.write_text("9");
    runner.sync_and_update();

    assert_eq!(drawn_values(&runner), [(0, None)]);
}

// 台紙の設定のダイアログが出ている間、2つの欄は押せない。欄の位置を押して打っても、文字の間隔は変わらない。
#[test]
fn fields_are_disabled_under_the_settings_dialog() {
    disabled_under(open_settings);
}

// 保存を確かめるダイアログが出ている間、2つの欄は押せない。欄の位置を押して打っても、文字の間隔は変わらない。
#[test]
fn fields_are_disabled_under_the_question() {
    disabled_under(open_question);
}

// 新しい台紙の大きさのダイアログが出ている間、2つの欄は押せない。欄の位置を押して打っても、文字の間隔は変わらない。
#[test]
fn fields_are_disabled_under_the_size_dialog() {
    disabled_under(open_size_dialog);
}

// 背景画像の置き方を選ぶダイアログが出ている間、2つの欄は押せない。欄の位置を押して打っても、文字の間隔は変わらない。
#[test]
fn fields_are_disabled_under_the_placement_dialog() {
    disabled_under(open_placement);
}

// 欄にフォーカスがあるときにEscを押すと、書式のダイアログは閉じない。フォーカスが外れるだけである。次のEscで閉じる。
#[test]
fn escape_with_a_spacing_field_focused_keeps_the_dialog_once() {
    for name in [LETTER_SPACING, LINE_HEIGHT] {
        let (_dir, mut runner) = with_dialog();
        focus(&mut runner, name);

        press_escape(&mut runner);
        assert!(is_dialog_shown(&runner), "{name}");
        press_escape(&mut runner);

        assert!(!is_dialog_shown(&runner), "{name}");
    }
}

// 欄に打った文字は、選んでいるテキストオブジェクトの文字には入らない。
#[test]
fn keys_typed_in_a_field_do_not_reach_the_text_object() {
    let (_dir, mut runner) = with_dialog();

    replace(&mut runner, LETTER_SPACING, "12");

    assert_eq!(items(&runner)[0].name, "テキスト");
}

fn stale_in_one_batch(name: &str, first: &str, expected: [Values; 2]) {
    let dir = TempDir::new().unwrap();
    let saved = dir.path().join("spacing.zine");
    let mut runner = opened_with_two(&dir, &FakeDialog::answering(saved.clone()));
    click_item(&mut runner, 0);
    press_format_button(&mut runner);
    replace(&mut runner, name, first);
    let other = items(&runner)[1].area.center();

    send_up_with_a_key(&mut runner, click_events(other));
    press_save(&mut runner);

    assert_eq!(saved_values(&saved), expected);
}

// 文字の間隔の欄にフォーカスがあるまま、別のテキストオブジェクトを選ぶ押下と、欄のキーが、描き直す前にまとめて届いても、キーは、新しく選んだテキストオブジェクトの文字の間隔を変えない。
#[test]
fn letter_spacing_key_in_the_same_batch_as_selecting_another_text_object_changes_nothing() {
    stale_in_one_batch(LETTER_SPACING, "7", [(-20, Some(150)), (7, None)]);
}

// 行の高さの欄にフォーカスがあるまま、別のテキストオブジェクトを選ぶ押下と、欄のキーが、描き直す前にまとめて届いても、キーは、新しく選んだテキストオブジェクトの行の高さを変えない。
#[test]
fn line_height_key_in_the_same_batch_as_selecting_another_text_object_changes_nothing() {
    stale_in_one_batch(LINE_HEIGHT, "5", [(-20, Some(150)), (30, None)]);
}

fn stale_after(press: fn(&TestingRunner) -> Vec<PlatformEvent>) -> TestingRunner {
    let (_dir, mut runner) = with_dialog();
    replace(&mut runner, LETTER_SPACING, "7");
    let events = press(&runner);

    send_up_with_a_key(&mut runner, events);

    runner
}

// 「選択解除」の押下と、欄のキーが、描き直す前にまとめて届いても、止まらない。選択は外れ、2つの欄は、ダイアログごと消える。
#[test]
fn spacing_key_in_the_same_batch_as_deselect_is_dropped() {
    let runner = stale_after(|runner| press_events(runner, "選択解除"));

    assert!(group_area(&runner, LETTER_SPACING).is_none());
    assert!(group_area(&runner, LINE_HEIGHT).is_none());
}

// テキストオブジェクトの「削除」の押下と、欄のキーが、描き直す前にまとめて届いても、止まらない。テキストオブジェクトは消える。
#[test]
fn spacing_key_in_the_same_batch_as_delete_is_dropped() {
    let runner = stale_after(delete_events);

    assert!(drawn_values(&runner).is_empty());
    assert!(group_area(&runner, LETTER_SPACING).is_none());
}

fn assert_no_duplicates(updates: &[TreeUpdate]) {
    for update in updates {
        assert_eq!(duplicate_children(update), Vec::<NodeId>::new());
    }
}

// 書式のダイアログを開き、2つの欄に打ち、選択を外し、また選び、閉じても、1回の更新に同じ子が2回出ない。
#[test]
fn the_spacing_fields_list_no_child_twice() {
    let dir = TempDir::new().unwrap();
    let mut runner = show_with_text(&dir, &FakeDialog::default());
    let mut updates = Vec::new();
    let open = click_events(label_area(&runner, |text| text == FORMAT).unwrap().center());
    updates.extend(updates_after(&mut runner, open));
    for name in [LETTER_SPACING, LINE_HEIGHT] {
        let events = click_events(input(&runner, name).area.center());
        updates.extend(updates_after(&mut runner, events));
        updates.extend(updates_after(&mut runner, vec![typed("5"), typed("0")]));
    }
    let deselect = press_events(&runner, "選択解除");
    updates.extend(updates_after(&mut runner, deselect));
    let select = click_events(items(&runner)[0].area.center());
    updates.extend(updates_after(&mut runner, select));
    let close = click_events(
        label_area(&runner, |text| text == "閉じる")
            .unwrap()
            .center(),
    );
    updates.extend(updates_after(&mut runner, close));

    assert_no_duplicates(&updates);
}

fn typed(character: &str) -> PlatformEvent {
    PlatformEvent::Keyboard {
        name: KeyboardEventName::KeyDown,
        key: Key::Character(character.to_owned()),
        code: Code::Unidentified,
        modifiers: Modifiers::default(),
    }
}

// 書式のダイアログと台紙の設定のダイアログを、どちらを先に開いても、欄に打っても、順に閉じても、1回の更新に同じ子が2回出ない。
#[test]
fn the_spacing_fields_and_the_settings_dialog_list_no_child_twice_in_either_order() {
    let dir = TempDir::new().unwrap();
    let mut runner = show_with_text(&dir, &FakeDialog::default());
    let mut updates = Vec::new();
    let press = |runner: &mut TestingRunner, updates: &mut Vec<TreeUpdate>, name: &str| {
        let events = click_events(label_area(runner, |text| text == name).unwrap().center());
        updates.extend(updates_after(runner, events));
    };
    let escape = |runner: &mut TestingRunner, updates: &mut Vec<TreeUpdate>| {
        updates.extend(updates_after(runner, vec![escape_down()]));
    };

    press(&mut runner, &mut updates, SETTINGS);
    escape(&mut runner, &mut updates);
    press(&mut runner, &mut updates, FORMAT);
    let events = click_events(input(&runner, LETTER_SPACING).area.center());
    updates.extend(updates_after(&mut runner, events));
    updates.extend(updates_after(&mut runner, vec![typed("5")]));
    press(&mut runner, &mut updates, SETTINGS);
    escape(&mut runner, &mut updates);
    escape(&mut runner, &mut updates);
    press(&mut runner, &mut updates, FORMAT);
    press(&mut runner, &mut updates, SETTINGS);
    escape(&mut runner, &mut updates);

    assert_no_duplicates(&updates);
    assert!(is_dialog_shown(&runner));
}
