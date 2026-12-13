use std::{fs, time::Duration};

use freya_testing::prelude::*;
use tempfile::TempDir;

use super::exporting::{export, show_exporting};
use super::selection::frame_areas;
use super::sheet_size_dialog::{
    Field, backspaces, fields, focus_width, mouse_at, press_down, send_in_one_batch,
};
use super::sheet_view::{
    Area, area_of, cancelled_dialogs, drop_files, label_area, painted_color, plain_png, sheet_area,
    show_sheet, start_new_sheet,
};
use super::text::{add_sample_text, items};
use super::typing::type_characters;

const WINDOW: (f32, f32) = (1024., 768.);
const SETTINGS: &str = "設定";
const TITLE: &str = "台紙の設定";
const CLOSE: &str = "閉じる";
const PICKER: &str = "背景色の選択";

fn click_label(runner: &mut TestingRunner, text: &str) {
    let (x, y) = label_area(runner, |label| label == text)
        .unwrap_or_else(|| panic!("missing label: {text}"))
        .center();
    runner.click_cursor((f64::from(x), f64::from(y)));
    runner.poll(Duration::from_millis(10), Duration::from_millis(300));
}

fn has_label(runner: &TestingRunner, text: &str) -> bool {
    label_area(runner, |label| label == text).is_some()
}

fn picker_area(runner: &TestingRunner) -> Option<Area> {
    runner.find(|node, element| {
        (element.accessibility().builder.label() == Some(PICKER)).then(|| area_of(&node))
    })
}

fn dialog_fields(runner: &TestingRunner) -> Vec<Field> {
    let mut fields = fields(runner);
    fields.split_off(fields.len() - 2)
}

fn dialog_field_texts(runner: &TestingRunner) -> Vec<String> {
    dialog_fields(runner)
        .into_iter()
        .map(|field| field.text)
        .collect()
}

fn click(runner: &mut TestingRunner, at: (f32, f32)) {
    runner.click_cursor((f64::from(at.0), f64::from(at.1)));
    runner.poll(Duration::from_millis(10), Duration::from_millis(400));
}

fn pick_black(runner: &mut TestingRunner) {
    let picker = picker_area(runner).expect("missing the color picker");
    click(runner, (picker.left + 20., picker.top + 12.));
    let swatch_right = picker.left + 40.;
    click(runner, (swatch_right + 12., picker.top + 8. + 137.));
}

fn sheet_color(runner: &mut TestingRunner) -> [u8; 3] {
    let sheet = sheet_area(runner);
    painted_color(runner, (sheet.left + 4., sheet.top + 4.))
}

fn is_dark(color: [u8; 3]) -> bool {
    color.iter().all(|channel| *channel < 40)
}

fn type_into_the_dialog_width(runner: &mut TestingRunner, text: &str) {
    runner.click_cursor(dialog_fields(runner)[0].center);
    runner.poll(Duration::from_millis(10), Duration::from_millis(300));
    runner.write_text(text);
    runner.sync_and_update();
}

fn show_settings(dir: &TempDir) -> TestingRunner {
    let mut runner = show_sheet(dir.path(), WINDOW, (600, 400));
    click_label(&mut runner, SETTINGS);
    runner
}

// 「設定」を押すと、台紙の設定のダイアログが出る。背景色の欄と、今のサイズが入った横と縦の欄と、「閉じる」のボタンがあり、「キャンセル」はない。
#[test]
fn settings_button_shows_the_dialog_with_the_current_values() {
    let dir = TempDir::new().unwrap();

    let runner = show_settings(&dir);

    assert!(has_label(&runner, TITLE));
    assert!(has_label(&runner, "背景色"));
    assert!(picker_area(&runner).is_some());
    assert_eq!(dialog_field_texts(&runner), ["600", "400"]);
    assert!(has_label(&runner, CLOSE));
    assert!(!has_label(&runner, "キャンセル"));
}

// 色を選ぶ部品で色を選ぶと、ダイアログを開いたまま、台紙がその色になる。
#[test]
fn picked_color_paints_the_sheet_while_the_dialog_stays_open() {
    let dir = TempDir::new().unwrap();
    let mut runner = show_settings(&dir);

    pick_black(&mut runner);

    assert!(has_label(&runner, CLOSE));
    let color = sheet_color(&mut runner);
    assert!(is_dark(color), "{color:?}");
}

// メニューで規定値を選ぶと、ダイアログを開いたまま、台紙がそのサイズになる。
#[test]
fn chosen_preset_resizes_the_sheet_while_the_dialog_stays_open() {
    let dir = TempDir::new().unwrap();
    let mut runner = show_settings(&dir);

    click_label(&mut runner, "ユーザー指定値");
    click_label(&mut runner, "1:1 - 1000x1000");

    assert!(has_label(&runner, CLOSE));
    assert!(has_label(&runner, "1000px × 1000px"));
}

// 横の欄に打ってEnterを押すと、ダイアログを開いたまま、台紙がそのサイズになる。
#[test]
fn enter_in_a_field_resizes_the_sheet_while_the_dialog_stays_open() {
    let dir = TempDir::new().unwrap();
    let mut runner = show_settings(&dir);
    type_into_the_dialog_width(&mut runner, "0");

    runner.press_key(Key::Named(NamedKey::Enter));
    runner.sync_and_update();

    assert!(has_label(&runner, CLOSE));
    assert!(has_label(&runner, "6000px × 400px"));
}

// 横の欄に打ってから縦の欄を押すと、横の欄からフォーカスが外れ、ダイアログを開いたまま、台紙がそのサイズになる。
#[test]
fn leaving_a_field_resizes_the_sheet_while_the_dialog_stays_open() {
    let dir = TempDir::new().unwrap();
    let mut runner = show_settings(&dir);
    type_into_the_dialog_width(&mut runner, "0");
    assert!(has_label(&runner, "600px × 400px"));

    runner.click_cursor(dialog_fields(&runner)[1].center);
    runner.poll(Duration::from_millis(10), Duration::from_millis(300));

    assert!(has_label(&runner, CLOSE));
    assert!(has_label(&runner, "6000px × 400px"));
}

fn text_of_the_only_item(runner: &TestingRunner) -> String {
    let items = items(runner);
    assert_eq!(items.len(), 1);
    items[0].name.clone()
}

// 横の欄に打っただけでは、Enterも押さず、フォーカスも外さない間は、台紙のサイズは変わらない。
#[test]
fn typing_alone_does_not_resize_the_sheet() {
    let dir = TempDir::new().unwrap();
    let mut runner = show_settings(&dir);

    type_into_the_dialog_width(&mut runner, "0");

    assert!(has_label(&runner, "600px × 400px"));
}

// 横の欄を空にしてEnterを押すと、台紙のサイズは変わらず、サイズの正しくない理由が表示される。
#[test]
fn invalid_size_keeps_the_sheet_and_shows_the_reason() {
    let dir = TempDir::new().unwrap();
    let mut runner = show_settings(&dir);
    focus_width(&mut runner);
    send_in_one_batch(&mut runner, backspaces(3));

    runner.press_key(Key::Named(NamedKey::Enter));
    runner.sync_and_update();

    assert!(has_label(&runner, "600px × 400px"));
    assert!(has_label(
        &runner,
        "横と縦は、1pxから16384pxまでの整数で入力してください。"
    ));
}

// 「閉じる」を押すと、ダイアログが閉じる。打っていたサイズは、フォーカスが外れたときに台紙に入っている。
#[test]
fn close_button_closes_the_dialog_and_keeps_the_typed_size() {
    let dir = TempDir::new().unwrap();
    let mut runner = show_settings(&dir);
    type_into_the_dialog_width(&mut runner, "0");

    click_label(&mut runner, CLOSE);

    assert!(!has_label(&runner, TITLE));
    assert!(has_label(&runner, "6000px × 400px"));
}

// 「閉じる」を2回、描き直す前にまとめて押しても、止まらずにダイアログが閉じる。
#[test]
fn pressing_close_twice_before_a_redraw_does_not_panic() {
    let dir = TempDir::new().unwrap();
    let mut runner = show_settings(&dir);
    let cursor = mouse_at(&runner, MouseEventName::MouseDown, CLOSE);
    runner.send_event(cursor);
    runner.sync_and_update();
    let up = (0..2)
        .map(|_| mouse_at(&runner, MouseEventName::MouseUp, CLOSE))
        .collect();

    send_in_one_batch(&mut runner, up);

    assert!(!has_label(&runner, TITLE));
}

// 横の欄を空にする打鍵と、Enterと、「閉じる」の押下が、描き直す前にまとめて届いても、止まらない。台紙のサイズは変わらない。
#[test]
fn enter_in_the_same_batch_as_emptying_a_field_does_not_panic() {
    let dir = TempDir::new().unwrap();
    let mut runner = show_settings(&dir);
    focus_width(&mut runner);
    press_down(&mut runner, CLOSE);
    let mut events = backspaces(3);
    events.push(PlatformEvent::Keyboard {
        name: KeyboardEventName::KeyDown,
        key: Key::Named(NamedKey::Enter),
        code: Code::Unidentified,
        modifiers: Modifiers::default(),
    });
    events.push(mouse_at(&runner, MouseEventName::MouseUp, CLOSE));

    send_in_one_batch(&mut runner, events);

    assert!(has_label(&runner, "600px × 400px"));
}

// 選んだ色は、設定のファイルに書かれる。次の起動の台紙は、その色で作られる。
#[test]
fn picked_color_is_the_color_of_the_next_sheet() {
    let dir = TempDir::new().unwrap();
    let mut runner = show_settings(&dir);
    pick_black(&mut runner);

    let mut next = start_new_sheet(dir.path(), WINDOW, 1., cancelled_dialogs());
    click_label(&mut next, "作成");

    let color = sheet_color(&mut next);
    assert!(color.iter().all(|channel| *channel < 40), "{color:?}");
}

// 色を選ぶ部品の色のコードを押すと、止まらずに、コピーのメニューが出る。
#[test]
fn color_code_opens_the_copy_menu() {
    let dir = TempDir::new().unwrap();
    fs::write(
        dir.path().join("settings.json"),
        r##"{"sheet_width": 600, "sheet_height": 400, "background": "#000080"}"##,
    )
    .unwrap();
    let mut runner = start_new_sheet(dir.path(), WINDOW, 1., cancelled_dialogs());
    click_label(&mut runner, "作成");
    click_label(&mut runner, SETTINGS);
    let picker = picker_area(&runner).expect("missing the color picker");
    click(&mut runner, (picker.left + 20., picker.top + 12.));

    click_label(&mut runner, "#000080");

    assert!(has_label(&runner, "Copy as HEX"));
}

// テキストオブジェクトを選んだまま「設定」を押し、文字を打っても、テキストオブジェクトの文字は変わらない。
#[test]
fn dialog_keeps_the_typing_from_the_selected_text_object() {
    let dir = TempDir::new().unwrap();
    let mut runner = show_sheet(dir.path(), WINDOW, (600, 400));
    add_sample_text(&mut runner);
    let text = text_of_the_only_item(&runner);
    click_label(&mut runner, SETTINGS);

    type_characters(&mut runner, "x");

    assert_eq!(text_of_the_only_item(&runner), text);
}

// テキストオブジェクトを選んだまま「設定」を押し、横の欄に数字を打つと、欄に入る。テキストオブジェクトの文字は変わらない。
#[test]
fn width_field_takes_the_typing_while_a_text_object_is_selected() {
    let dir = TempDir::new().unwrap();
    let mut runner = show_sheet(dir.path(), WINDOW, (600, 400));
    add_sample_text(&mut runner);
    let text = text_of_the_only_item(&runner);
    click_label(&mut runner, SETTINGS);

    type_into_the_dialog_width(&mut runner, "0");

    assert_eq!(dialog_field_texts(&runner), ["6000", "400"]);
    assert_eq!(text_of_the_only_item(&runner), text);
}

// 「閉じる」でダイアログを閉じると、選択されているテキストオブジェクトに、また文字を打てる。
#[test]
fn selected_text_object_takes_the_typing_again_after_the_dialog_closes() {
    let dir = TempDir::new().unwrap();
    let mut runner = show_sheet(dir.path(), WINDOW, (600, 400));
    add_sample_text(&mut runner);
    let text = text_of_the_only_item(&runner);
    click_label(&mut runner, SETTINGS);
    type_into_the_dialog_width(&mut runner, "0");

    click_label(&mut runner, CLOSE);
    type_characters(&mut runner, "x");

    assert_eq!(text_of_the_only_item(&runner), format!("{text}x"));
}

// 台紙のサイズを変えても、オブジェクトの選択は残る。
#[test]
fn resizing_the_sheet_keeps_the_selection() {
    let dir = TempDir::new().unwrap();
    let mut runner = show_sheet(dir.path(), WINDOW, (600, 400));
    let file = plain_png(dir.path(), "sample.png", 20, [255, 0, 0]);
    drop_files(&mut runner, &[file], (100., 100.));
    assert_eq!(frame_areas(&runner).len(), 1);

    click_label(&mut runner, SETTINGS);
    type_into_the_dialog_width(&mut runner, "0");
    runner.press_key(Key::Named(NamedKey::Enter));
    runner.sync_and_update();
    click_label(&mut runner, CLOSE);

    assert_eq!(frame_areas(&runner).len(), 1);
}

// 台紙のサイズを変えた後に書き出したPNGは、新しいサイズである。
#[test]
fn exported_png_has_the_changed_size() {
    let dir = TempDir::new().unwrap();
    let mut runner = show_exporting(&dir, (60, 40), 1.);
    click_label(&mut runner, SETTINGS);
    type_into_the_dialog_width(&mut runner, "0");
    click_label(&mut runner, CLOSE);

    let picture = export(&mut runner, &dir);

    assert_eq!(picture.dimensions(), (600, 40));
}
