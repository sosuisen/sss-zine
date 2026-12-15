use std::{
    fs,
    io::{Cursor, Write},
    path::{Path, PathBuf},
    time::Duration,
};

use accesskit::{NodeId, TreeUpdate};
use freya::prelude::*;
use freya_testing::prelude::*;
use sss_zine_core::{MAX_SAVE_FILE_SIZE, RgbColor, read_zine};
use tempfile::TempDir;
use zip::{CompressionMethod, ZipWriter, write::SimpleFileOptions};

use super::SHORTCUT_KEY;
use super::accessibility::duplicate_children;
use super::leaving::press_discard;
use super::saving::{FakeDialog, press_save, show};
use super::selection::click_item;
use super::sheet_size_dialog::{
    Field, backspaces, deletes, field_in, group_area, send_in_one_batch, typed_character,
};
use super::sheet_view::{Area, area_of, label_area, show_sheet_with_dialogs};
use super::text::{add_sample_text, click};
use super::typing::shown_texts;

const TEXT_COLOR: &str = "文字の色";
const TEXT_COLOR_CODE: &str = "文字の色のコード";
const OPEN: &str = "開く";
const DESELECT: &str = "選択解除";
const DELETE: &str = "削除";
const NEW_TEXT: &str = "テキスト";
const OUTSIDE: (f64, f64) = (700., 5.);
const WIDE: (f32, f32) = (1600., 768.);

fn swatch_area(runner: &TestingRunner) -> Option<Area> {
    runner.find(|node, element| {
        let accessibility = element.accessibility();
        (accessibility.builder.role() == AccessibilityRole::Button
            && accessibility.builder.label() == Some(TEXT_COLOR))
        .then(|| area_of(&node))
    })
}

fn swatch(runner: &TestingRunner) -> Area {
    swatch_area(runner).expect("missing the text color swatch")
}

fn tooltip_shown(runner: &TestingRunner) -> bool {
    runner
        .find(|_, element| {
            Label::try_downcast(element)
                .filter(|label| label.text == TEXT_COLOR)
                .map(|_| ())
        })
        .is_some()
}

fn press_button(runner: &mut TestingRunner, name: &str) {
    let button = label_area(runner, |text| text == name)
        .unwrap_or_else(|| panic!("missing the button: {name}"));
    click(runner, button.center());
}

pub(super) fn press_events(runner: &TestingRunner, name: &str) -> Vec<PlatformEvent> {
    let at = label_area(runner, |text| text == name)
        .unwrap_or_else(|| panic!("missing the button: {name}"))
        .center();
    click_events(at)
}

pub(super) fn click_events(at: (f32, f32)) -> Vec<PlatformEvent> {
    [
        MouseEventName::MouseMove,
        MouseEventName::MouseDown,
        MouseEventName::MouseUp,
    ]
    .into_iter()
    .map(|event| PlatformEvent::Mouse {
        name: event,
        cursor: (f64::from(at.0), f64::from(at.1)).into(),
        button: (event != MouseEventName::MouseMove).then_some(MouseButton::Left),
    })
    .collect()
}

pub(super) fn delete_events(runner: &TestingRunner) -> Vec<PlatformEvent> {
    let button = runner
        .find(|node, element| {
            let accessibility = element.accessibility();
            (accessibility.builder.role() == AccessibilityRole::Button
                && accessibility.builder.label() == Some(DELETE))
            .then(|| area_of(&node))
        })
        .expect("missing the delete button");
    click_events(button.center())
}

pub(super) fn send_up_with_a_key(runner: &mut TestingRunner, mut press: Vec<PlatformEvent>) {
    let up = press.pop().expect("missing the mouse up");
    for event in press {
        runner.send_event(event);
        runner.sync_and_update();
    }
    send_in_one_batch(runner, vec![up, typed_character("0")]);
}

fn code_field(runner: &TestingRunner) -> Field {
    field_in(runner, TEXT_COLOR_CODE).expect("missing the text color code field")
}

fn type_code(runner: &mut TestingRunner, text: &str) {
    runner.click_cursor(code_field(runner).center);
    runner.sync_and_update();
    let mut clearing = deletes(12);
    clearing.extend(backspaces(12));
    send_in_one_batch(runner, clearing);
    runner.write_text(text);
    runner.sync_and_update();
}

fn file_with_colors(dir: &Path, colors: [&str; 2]) -> PathBuf {
    let [bottom, top] = colors;
    let manifest = format!(
        r#"{{"version": 1, "sheet": {{"width": 600, "height": 400}}, "objects": [
            {{"type": "text", "x": 0, "y": 0, "width": 200, "height": 100, "font_size": 32, "color": "{bottom}", "text": "下"}},
            {{"type": "text", "x": 300, "y": 200, "width": 200, "height": 100, "font_size": 32, "color": "{top}", "text": "上"}}
        ]}}"#
    );
    let mut zip = ZipWriter::new(Cursor::new(Vec::new()));
    let options = SimpleFileOptions::default().compression_method(CompressionMethod::Stored);
    zip.start_file("manifest.json", options).unwrap();
    zip.write_all(manifest.as_bytes()).unwrap();
    let path = dir.join("colors.zine");
    fs::write(&path, zip.finish().unwrap().into_inner()).unwrap();
    path
}

fn saved_colors(path: &Path) -> Vec<RgbColor> {
    let sheet = read_zine(&fs::read(path).unwrap(), MAX_SAVE_FILE_SIZE).unwrap();
    sheet
        .objects()
        .iter()
        .map(|object| object.as_text().unwrap().color())
        .collect()
}

fn shown_characters(runner: &TestingRunner) -> Vec<String> {
    shown_texts(runner)
        .into_iter()
        .map(|text| text.characters)
        .collect()
}

fn show_with_text(dir: &TempDir, dialog: &FakeDialog) -> TestingRunner {
    let mut runner = show(dir, dialog);
    add_sample_text(&mut runner);
    runner
}

// 文字の色の欄は、テキストオブジェクトを選んでいる間だけ、ツールバーの「px」の右に出る。色の見本のボタンが左、色のコードの欄が右である。
#[test]
fn text_color_field_is_right_of_px_only_while_a_text_object_is_selected() {
    let dir = TempDir::new().unwrap();
    let mut runner = show(&dir, &FakeDialog::default());
    assert!(swatch_area(&runner).is_none());

    add_sample_text(&mut runner);

    let unit = label_area(&runner, |text| text == "px").expect("missing the unit label");
    let swatch = swatch(&runner);
    let code = group_area(&runner, TEXT_COLOR_CODE).expect("missing the color code field");
    assert!(unit.right() <= swatch.left, "{unit:?} {swatch:?}");
    assert!(swatch.right() <= code.left, "{swatch:?} {code:?}");
    assert!(
        (swatch.center().1 - unit.center().1).abs() < 4.,
        "{swatch:?} {unit:?}"
    );
    press_button(&mut runner, DESELECT);
    assert!(swatch_area(&runner).is_none());
    assert!(group_area(&runner, TEXT_COLOR_CODE).is_none());
}

// 色のコードの欄は、選んでいるテキストオブジェクトの色を示す。別のテキストオブジェクトを選ぶと、その色になる。
#[test]
fn code_field_shows_the_color_of_the_selected_text_object() {
    let dir = TempDir::new().unwrap();
    let dialog = FakeDialog::default();
    dialog.open(Some(file_with_colors(dir.path(), ["#ff0000", "#0000FF"])));
    let mut runner = show(&dir, &dialog);
    press_button(&mut runner, OPEN);
    press_discard(&mut runner);

    click_item(&mut runner, 0);
    assert_eq!(code_field(&runner).text, "#0000ff");

    click_item(&mut runner, 1);
    assert_eq!(code_field(&runner).text, "#ff0000");
}

// 色のコードの欄に正しいコードを打つと、Enterを押さなくても、その場で選んでいるテキストオブジェクトの文字の色になる。
#[test]
fn valid_code_changes_the_color_of_the_selected_text_object_at_once() {
    let dir = TempDir::new().unwrap();
    let saved = dir.path().join("sample.zine");
    let dialog = FakeDialog::answering(saved.clone());
    let mut runner = show_with_text(&dir, &dialog);

    type_code(&mut runner, "00ff00");
    press_save(&mut runner);

    assert_eq!(saved_colors(&saved), [RgbColor::new(0, 255, 0)]);
}

// 色のコードの欄に打った文字は、正しいコードでもそうでなくても、選んでいるテキストオブジェクトの文字に入らない。
#[test]
fn keys_typed_in_the_code_field_do_not_reach_the_selected_text_object() {
    let dir = TempDir::new().unwrap();
    let mut runner = show_with_text(&dir, &FakeDialog::default());

    type_code(&mut runner, "#12g4");
    runner.poll(Duration::from_millis(10), Duration::from_millis(300));
    send_in_one_batch(&mut runner, backspaces(5));
    runner.write_text("ff8800");
    runner.poll(Duration::from_millis(10), Duration::from_millis(300));

    assert_eq!(shown_characters(&runner), [NEW_TEXT]);
    assert_eq!(code_field(&runner).text, "ff8800");
}

// 色のコードの欄にフォーカスがあるときに、ショートカットのキーと「0」を押しても、欄の文字は変わらない。
#[test]
fn shortcut_key_and_zero_type_nothing_into_the_code_field() {
    let dir = TempDir::new().unwrap();
    let mut runner = show_with_text(&dir, &FakeDialog::default());
    type_code(&mut runner, "ff0000");

    runner.send_event(PlatformEvent::Keyboard {
        name: KeyboardEventName::KeyDown,
        key: Key::Character("0".to_owned()),
        code: Code::Digit0,
        modifiers: SHORTCUT_KEY,
    });
    runner.sync_and_update();

    assert_eq!(code_field(&runner).text, "ff0000");
}

// 正しくない色のコードを打っても、テキストオブジェクトの色は変わらない。欄から離れると、欄は今の色のコードに戻る。
#[test]
fn invalid_code_changes_nothing_and_goes_back_when_the_field_is_left() {
    let dir = TempDir::new().unwrap();
    let saved = dir.path().join("sample.zine");
    let dialog = FakeDialog::answering(saved.clone());
    let mut runner = show_with_text(&dir, &dialog);

    type_code(&mut runner, "#12g4");
    click_item(&mut runner, 0);
    press_save(&mut runner);

    assert_eq!(code_field(&runner).text, "#000000");
    assert_eq!(saved_colors(&saved), [RgbColor::BLACK]);
}

// 「選択解除」の押下と、色のコードを仕上げるキーが、描き直す前にまとめて届いても、止まらない。選択はなく、テキストオブジェクトの色も変わらない。
#[test]
fn code_key_in_the_same_batch_as_deselect_is_dropped() {
    let dir = TempDir::new().unwrap();
    let saved = dir.path().join("sample.zine");
    let dialog = FakeDialog::answering(saved.clone());
    let mut runner = show_with_text(&dir, &dialog);
    type_code(&mut runner, "00ff0");
    let events = press_events(&runner, DESELECT);

    send_up_with_a_key(&mut runner, events);
    press_save(&mut runner);

    assert!(swatch_area(&runner).is_none());
    assert_eq!(saved_colors(&saved), [RgbColor::BLACK]);
}

// テキストオブジェクトの「削除」の押下と、色のコードを仕上げるキーが、描き直す前にまとめて届いても、止まらない。テキストオブジェクトは消える。
#[test]
fn code_key_in_the_same_batch_as_delete_is_dropped() {
    let dir = TempDir::new().unwrap();
    let mut runner = show_with_text(&dir, &FakeDialog::default());
    type_code(&mut runner, "00ff0");
    let events = delete_events(&runner);

    send_up_with_a_key(&mut runner, events);

    assert!(swatch_area(&runner).is_none());
    assert!(shown_characters(&runner).is_empty());
}

// 色の見本のボタンを押すと、色を選ぶ部品が開く。色を選ぶと、その場でテキストオブジェクトの文字の色になり、色のコードの欄も、その色のコードになる。
#[test]
fn picked_color_changes_the_text_color_and_the_code_field() {
    let dir = TempDir::new().unwrap();
    let saved = dir.path().join("sample.zine");
    let dialog = FakeDialog::answering(saved.clone());
    let mut runner = show_sheet_with_dialogs(dir.path(), WIDE, (600, 400), 1., dialog.dialogs());
    add_sample_text(&mut runner);
    let swatch = swatch(&runner);

    click(&mut runner, swatch.center());
    click(&mut runner, (swatch.right() + 200., swatch.top + 10.));
    click(&mut runner, (OUTSIDE.0 as f32, OUTSIDE.1 as f32));
    press_save(&mut runner);

    let shown = RgbColor::parse(&code_field(&runner).text).unwrap();
    assert_eq!(saved_colors(&saved), [shown]);
    assert!(
        shown.red() > 200 && shown.green() < 60 && shown.blue() < 60,
        "{shown:?}"
    );
    assert_eq!(shown_characters(&runner), [NEW_TEXT]);
}

// 色の見本のボタンにマウスを乗せると、「文字の色」の名前が出て、離すと消える。
#[test]
fn hovering_the_swatch_shows_its_name_and_leaving_hides_it() {
    let dir = TempDir::new().unwrap();
    let mut runner = show_with_text(&dir, &FakeDialog::default());
    let center = swatch(&runner).center();

    runner.move_cursor((f64::from(center.0), f64::from(center.1)));
    runner.poll(Duration::from_millis(15), Duration::from_millis(900));
    assert!(tooltip_shown(&runner));

    runner.move_cursor(OUTSIDE);
    runner.poll(Duration::from_millis(15), Duration::from_millis(900));
    assert!(!tooltip_shown(&runner));
}

fn updates_after(runner: &mut TestingRunner, events: Vec<PlatformEvent>) -> Vec<TreeUpdate> {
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

fn assert_no_child_twice(updates: &[TreeUpdate], case: &str) {
    for update in updates {
        assert_eq!(duplicate_children(update), Vec::<NodeId>::new(), "{case}");
    }
}

// テキストオブジェクトを選び、選択を外し、また選び、色のコードの欄に正しくない値と正しい値を打ち、失敗の知らせが前に出ても、1回の更新に同じ子が2回出ない。
#[test]
fn text_color_field_lists_no_child_twice() {
    let dir = TempDir::new().unwrap();
    let dialog = FakeDialog::answering(dir.path().join("missing").join("sample.zine"));
    let mut runner = show_with_text(&dir, &dialog);

    let deselect = press_events(&runner, DESELECT);
    assert_no_child_twice(&updates_after(&mut runner, deselect), "deselect");
    let item = super::text::items(&runner)[0].area.center();
    let select = click_events(item);
    assert_no_child_twice(&updates_after(&mut runner, select), "select");
    runner.click_cursor(code_field(&runner).center);
    runner.sync_and_update();
    let mut typing = backspaces(1);
    typing.push(typed_character("g"));
    typing.extend(backspaces(1));
    typing.push(typed_character("0"));
    assert_no_child_twice(&updates_after(&mut runner, typing), "typing");
    let save = press_events(&runner, "保存");
    assert_no_child_twice(&updates_after(&mut runner, save), "save failure");
    assert!(swatch_area(&runner).is_some());
}

// 色のコードの欄にフォーカスがあるまま、別のテキストオブジェクトを選ぶ押下と、欄のキーが、描き直す前にまとめて届いても、キーは、新しく選んだテキストオブジェクトの色を変えない。前のテキストオブジェクトの色も変えない。
#[test]
fn code_key_in_the_same_batch_as_selecting_another_text_object_changes_no_color() {
    let dir = TempDir::new().unwrap();
    let dialog = FakeDialog::default();
    let file = file_with_colors(dir.path(), ["#ff0000", "#0000ff"]);
    dialog.open(Some(file.clone()));
    dialog.answer(file.clone());
    let mut runner = show(&dir, &dialog);
    press_button(&mut runner, OPEN);
    press_discard(&mut runner);
    click_item(&mut runner, 0);
    type_code(&mut runner, "00ff0");
    let other = super::text::items(&runner)[1].area.center();

    send_up_with_a_key(&mut runner, click_events(other));
    press_save(&mut runner);

    assert_eq!(
        saved_colors(&file),
        [RgbColor::new(255, 0, 0), RgbColor::new(0, 0, 255)]
    );
}

// 色のコードの欄でEnterを押すと、フォーカスは、選択されているテキストオブジェクトに戻る。その後に打った文字は、テキストオブジェクトの文字に足される。
#[test]
fn enter_in_the_code_field_returns_the_focus_to_the_text_object() {
    let dir = TempDir::new().unwrap();
    let mut runner = show_with_text(&dir, &FakeDialog::default());
    type_code(&mut runner, "00ff00");

    runner.press_key(Key::Named(NamedKey::Enter));
    runner.poll(Duration::from_millis(10), Duration::from_millis(300));
    runner.write_text("x");
    runner.poll(Duration::from_millis(10), Duration::from_millis(300));

    assert_eq!(shown_characters(&runner), [format!("{NEW_TEXT}x")]);
    assert_eq!(code_field(&runner).text, "#00ff00");
}

// 色を選ぶ部品を開いて、外を押して閉じると、その後に打った文字は、選択されているテキストオブジェクトの文字に足される。
#[test]
fn typing_after_the_picker_closes_goes_to_the_text_object() {
    let dir = TempDir::new().unwrap();
    let mut runner = show_with_text(&dir, &FakeDialog::default());
    let swatch = swatch(&runner);

    click(&mut runner, swatch.center());
    click(&mut runner, (OUTSIDE.0 as f32, OUTSIDE.1 as f32));
    runner.write_text("x");
    runner.poll(Duration::from_millis(10), Duration::from_millis(300));

    assert_eq!(shown_characters(&runner), [format!("{NEW_TEXT}x")]);
}

// ツールバーの文字の色のコードの欄に7字を打った後、8字目を打っても、欄は7字のままである。8字目は、テキストオブジェクトの文字にも入らない。
#[test]
fn eighth_character_in_the_toolbar_color_code_is_not_taken() {
    let dir = TempDir::new().unwrap();
    let mut runner = show_with_text(&dir, &FakeDialog::default());
    type_code(&mut runner, "#00ff00");

    runner.write_text("1");

    assert_eq!(code_field(&runner).text, "#00ff00");
    assert_eq!(shown_characters(&runner), [NEW_TEXT]);
}

type Leave = fn(&mut TestingRunner);

fn click_the_font_size_field_fast_after_the_code_field(runner: &mut TestingRunner) {
    let code = code_field(runner).center;
    runner.press_cursor(code);
    runner.sync_and_update();
    runner.release_cursor(code);
    runner.poll(Duration::from_millis(10), Duration::from_millis(300));
    let font_size = field_in(runner, "フォントサイズ").expect("missing the font size field");
    send_in_one_batch(
        runner,
        click_events((font_size.center.0 as f32, font_size.center.1 as f32)),
    );
}

// 色のコードの欄をクリックした後、フォントサイズの欄を、押してから離すまでが一度に届くほど速くクリックしても、その後に打った文字は、テキストオブジェクトに入らない。
#[test]
fn typing_after_a_fast_click_on_another_field_does_not_reach_the_text_object() {
    let dir = TempDir::new().unwrap();
    let mut runner = show_with_text(&dir, &FakeDialog::default());
    click_the_font_size_field_fast_after_the_code_field(&mut runner);

    runner.write_text("40");
    runner.poll(Duration::from_millis(10), Duration::from_millis(300));

    assert_eq!(shown_characters(&runner), [NEW_TEXT]);
}

// 欄を速くクリックした後でも、欄の外を押すか、Escを押すと、その後に打った文字は、テキストオブジェクトに入る。
#[test]
fn typing_reaches_the_text_object_again_after_leaving_the_fast_clicked_field() {
    let leave: [(&str, Leave); 2] = [
        ("click", |runner| {
            runner.click_cursor(OUTSIDE);
            runner.sync_and_update();
        }),
        ("escape", |runner| {
            runner.press_key(Key::Named(NamedKey::Escape));
            runner.sync_and_update();
        }),
    ];
    for (name, leave) in leave {
        let dir = TempDir::new().unwrap();
        let mut runner = show_with_text(&dir, &FakeDialog::default());
        click_the_font_size_field_fast_after_the_code_field(&mut runner);

        leave(&mut runner);
        runner.poll(Duration::from_millis(10), Duration::from_millis(300));
        runner.write_text("x");
        runner.poll(Duration::from_millis(10), Duration::from_millis(300));

        assert_eq!(
            shown_characters(&runner),
            [format!("{NEW_TEXT}x")],
            "{name}"
        );
    }
}

// 色のコードの欄の中で押し、欄の外で離した後に、フォントサイズの欄を速くクリックしても、その後に打った文字は、テキストオブジェクトに入らない。
#[test]
fn typing_after_a_drag_out_of_a_field_and_a_fast_click_does_not_reach_the_text_object() {
    let dir = TempDir::new().unwrap();
    let mut runner = show_with_text(&dir, &FakeDialog::default());
    let code = code_field(&runner).center;
    runner.click_cursor(code);
    runner.poll(Duration::from_millis(10), Duration::from_millis(300));
    runner.press_cursor(code);
    runner.sync_and_update();
    runner.move_cursor(OUTSIDE);
    runner.sync_and_update();
    runner.release_cursor(OUTSIDE);
    runner.poll(Duration::from_millis(10), Duration::from_millis(300));
    let font_size = field_in(&runner, "フォントサイズ").expect("missing the font size field");

    send_in_one_batch(
        &mut runner,
        click_events((font_size.center.0 as f32, font_size.center.1 as f32)),
    );
    runner.write_text("40");
    runner.poll(Duration::from_millis(10), Duration::from_millis(300));

    assert_eq!(shown_characters(&runner), [NEW_TEXT]);
}
