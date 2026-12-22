use std::fs;

use freya_testing::prelude::*;
use sss_zine_document::RgbColor;
use tempfile::TempDir;

use super::exporting::{export, show_exporting};
use super::keyboard;
use super::modal_focus::focus_like_a_window;
use super::selection::frame_areas;
use super::sheet_size_dialog::{
    Field, backspaces, color_code_area, color_code_field, fields, focus_width, mouse_at,
    press_down, send_in_one_batch, shortcut_key_and_zero, type_color_code, typed_character,
};
use super::sheet_view::has_sheet_size;
use super::sheet_view::{
    Area, area_of, cancelled_dialogs, drop_files, label_area, painted_color, plain_png, sheet_area,
    show_sheet, start_new_sheet,
};
use super::text::{add_sample_text, add_sample_text_without_its_dialog, items};
use super::typing::type_characters;
use super::waiting::settle;

const WINDOW: (f32, f32) = (1024., 768.);
const SETTINGS: &str = "設定";
const TITLE: &str = "台紙の設定";
const CLOSE: &str = "閉じる";
const PICKER: &str = "背景色の選択";

pub(super) fn click_label(runner: &mut TestingRunner, text: &str) {
    let (x, y) = label_area(runner, |label| label == text)
        .unwrap_or_else(|| panic!("missing label: {text}"))
        .center();
    runner.click_cursor((f64::from(x), f64::from(y)));
    settle(runner);
}

fn has_label(runner: &TestingRunner, text: &str) -> bool {
    label_area(runner, |label| label == text).is_some()
}

fn picker_area(runner: &TestingRunner) -> Option<Area> {
    runner.find(|node, element| {
        let accessibility = element.accessibility();
        (accessibility.builder.label() == Some(PICKER)
            && accessibility.builder.role() == AccessibilityRole::Group)
            .then(|| area_of(&node))
    })
}

fn dialog_fields(runner: &TestingRunner) -> Vec<Field> {
    let mut fields = fields(runner);
    fields.split_off(fields.len() - 2)
}

pub(super) fn dialog_field_texts(runner: &TestingRunner) -> Vec<String> {
    dialog_fields(runner)
        .into_iter()
        .map(|field| field.text)
        .collect()
}

fn click(runner: &mut TestingRunner, at: (f32, f32)) {
    runner.click_cursor((f64::from(at.0), f64::from(at.1)));
    settle(runner);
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

pub(super) fn click_the_dialog_width(runner: &mut TestingRunner) {
    runner.click_cursor(dialog_fields(runner)[0].center);
    settle(runner);
}

pub(super) fn type_into_the_dialog_width(runner: &mut TestingRunner, text: &str) {
    click_the_dialog_width(runner);
    runner.write_text(text);
    runner.sync_and_update();
}

pub(super) fn show_settings(dir: &TempDir) -> TestingRunner {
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
    assert!(has_sheet_size(&runner, 1000, 1000));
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
    assert!(has_sheet_size(&runner, 6000, 400));
}

// 横の欄に打ってから縦の欄を押すと、横の欄からフォーカスが外れ、ダイアログを開いたまま、台紙がそのサイズになる。
#[test]
fn leaving_a_field_resizes_the_sheet_while_the_dialog_stays_open() {
    let dir = TempDir::new().unwrap();
    let mut runner = show_settings(&dir);
    type_into_the_dialog_width(&mut runner, "0");
    assert!(has_sheet_size(&runner, 600, 400));

    runner.click_cursor(dialog_fields(&runner)[1].center);
    settle(&mut runner);

    assert!(has_label(&runner, CLOSE));
    assert!(has_sheet_size(&runner, 6000, 400));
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

    assert!(has_sheet_size(&runner, 600, 400));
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

    assert!(has_sheet_size(&runner, 600, 400));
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
    assert!(has_sheet_size(&runner, 6000, 400));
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

    assert!(has_sheet_size(&runner, 600, 400));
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
    add_sample_text_without_its_dialog(&mut runner);
    let text = text_of_the_only_item(&runner);
    click_label(&mut runner, SETTINGS);

    type_into_the_dialog_width(&mut runner, "0");

    assert_eq!(dialog_field_texts(&runner), ["6000", "400"]);
    assert_eq!(text_of_the_only_item(&runner), text);
}

// 台紙の設定のダイアログの横の欄にフォーカスがあるときに、ショートカットのキーと「0」を押しても、欄の文字は変わらない。
#[test]
fn shortcut_key_and_zero_type_nothing_into_the_dialog_width_field() {
    let dir = TempDir::new().unwrap();
    let mut runner = show_settings(&dir);
    click_the_dialog_width(&mut runner);

    runner.send_event(shortcut_key_and_zero());
    runner.sync_and_update();

    assert_eq!(dialog_field_texts(&runner), ["600", "400"]);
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

const COLOR_CODE_REASON: &str = "色のコードは、「#RRGGBB」か「RRGGBB」の形で入力してください。";
const DIALOG_DIM: f32 = 0.6;
const WHITE: [u8; 3] = [255, 255, 255];
const RED: [u8; 3] = [255, 0, 0];

fn sheet_color_under_dialog(runner: &mut TestingRunner) -> [u8; 3] {
    sheet_color(runner).map(|channel| (f32::from(channel) / DIALOG_DIM).round().min(255.) as u8)
}

fn press_enter() -> PlatformEvent {
    PlatformEvent::Keyboard {
        name: KeyboardEventName::KeyDown,
        key: Key::Named(NamedKey::Enter),
        code: Code::Unidentified,
        modifiers: Modifiers::default(),
    }
}

fn press_enter_now(runner: &mut TestingRunner) {
    runner.press_key(Key::Named(NamedKey::Enter));
    runner.sync_and_update();
}

fn color_code_text(runner: &TestingRunner) -> String {
    color_code_field(runner).text
}

// 「設定」を押すと、背景色の欄に、今の背景色の色のコードが入った「色のコード」の欄がある。
#[test]
fn settings_dialog_has_a_color_code_field_with_the_current_color() {
    let dir = TempDir::new().unwrap();

    let runner = show_settings(&dir);

    assert!(color_code_area(&runner).is_some());
    assert_eq!(color_code_text(&runner), "#ffffff");
}

// 色のコードを打ってEnterを押しても、ダイアログは開いたままで、台紙はその色のままである。
#[test]
fn enter_in_the_color_code_field_keeps_the_dialog_open_and_the_sheet_painted() {
    let dir = TempDir::new().unwrap();
    let mut runner = show_settings(&dir);
    type_color_code(&mut runner, "#ff0000");

    press_enter_now(&mut runner);

    assert!(has_label(&runner, CLOSE));
    assert_eq!(sheet_color_under_dialog(&mut runner), RED);
}

// 「#」がなくても、英字が大文字でも、台紙がその色になる。欄の値は、「#」と小文字の形に直る。
#[test]
fn color_code_without_a_hash_and_in_capitals_is_accepted() {
    let dir = TempDir::new().unwrap();
    let mut runner = show_settings(&dir);
    type_color_code(&mut runner, "00FF00");

    press_enter_now(&mut runner);

    assert_eq!(sheet_color_under_dialog(&mut runner), [0, 255, 0]);
    assert_eq!(color_code_text(&runner), "#00ff00");
}

// 色のコードを打ってから欄を離れても、台紙はその色のままである。
#[test]
fn leaving_the_color_code_field_keeps_the_sheet_painted() {
    let dir = TempDir::new().unwrap();
    let mut runner = show_settings(&dir);
    type_color_code(&mut runner, "ff0000");

    click_the_dialog_width(&mut runner);

    assert_eq!(sheet_color_under_dialog(&mut runner), RED);
}

// 色のコードが正しくなる文字を打つと、Enterを押さなくても、台紙がその色になる。
#[test]
fn typing_a_valid_color_code_paints_the_sheet() {
    let dir = TempDir::new().unwrap();
    let mut runner = show_settings(&dir);

    type_color_code(&mut runner, "ff0000");

    assert_eq!(sheet_color_under_dialog(&mut runner), RED);
}

// 色のコードにならない値を打つと、台紙の色は変わらず、理由が表示される。欄には、打った値が残る。
#[test]
fn invalid_color_code_keeps_the_sheet_and_shows_the_reason() {
    let dir = TempDir::new().unwrap();
    let mut runner = show_settings(&dir);
    type_color_code(&mut runner, "12345");

    assert_eq!(sheet_color_under_dialog(&mut runner), WHITE);
    assert!(has_label(&runner, COLOR_CODE_REASON));
    assert_eq!(color_code_text(&runner), "12345");
}

// 色のコードが正しいときは、理由は表示されない。
#[test]
fn valid_color_code_shows_no_reason() {
    let dir = TempDir::new().unwrap();
    let mut runner = show_settings(&dir);
    type_color_code(&mut runner, "ff0000");

    assert!(!has_label(&runner, COLOR_CODE_REASON));
}

// 色を選ぶ部品で色を選ぶと、色のコードの欄の値が、台紙の色のコードになる。
#[test]
fn picked_color_updates_the_color_code_field() {
    let dir = TempDir::new().unwrap();
    let mut runner = show_settings(&dir);

    pick_black(&mut runner);

    runner.sync_and_update();
    let shown = RgbColor::parse(&color_code_text(&runner)).unwrap();
    let painted = sheet_color_under_dialog(&mut runner);
    let shown = [shown.red(), shown.green(), shown.blue()];
    assert_eq!(shown, painted);
    assert!(is_dark(painted), "{painted:?}");
}

// 色のコードで決めた色は、設定のファイルに書かれる。次の起動の台紙は、その色で作られる。
#[test]
fn typed_color_code_is_the_color_of_the_next_sheet() {
    let dir = TempDir::new().unwrap();
    let mut runner = show_settings(&dir);
    type_color_code(&mut runner, "ff0000");

    let mut next = start_new_sheet(dir.path(), WINDOW, 1., cancelled_dialogs());
    click_label(&mut next, "作成");

    assert_eq!(sheet_color(&mut next), RED);
}

// 色のコードを打ってから「閉じる」を押すと、ダイアログが閉じ、台紙はその色のままである。
#[test]
fn close_button_after_typing_a_color_code_keeps_the_color() {
    let dir = TempDir::new().unwrap();
    let mut runner = show_settings(&dir);
    type_color_code(&mut runner, "ff0000");

    click_label(&mut runner, CLOSE);

    assert!(!has_label(&runner, TITLE));
    assert_eq!(sheet_color(&mut runner), RED);
}

// 正しくない色のコードのまま「閉じる」を押すと、止まらずにダイアログが閉じる。台紙の色は変わらない。
#[test]
fn close_button_with_an_invalid_color_code_keeps_the_sheet() {
    let dir = TempDir::new().unwrap();
    let mut runner = show_settings(&dir);
    type_color_code(&mut runner, "zz");

    click_label(&mut runner, CLOSE);

    assert!(!has_label(&runner, TITLE));
    assert_eq!(sheet_color(&mut runner), WHITE);
}

// 色のコードのEnterと、「閉じる」の押下が、描き直す前にまとめて届いても、止まらない。台紙は、その色になる。
#[test]
fn enter_in_the_same_batch_as_close_does_not_panic() {
    let dir = TempDir::new().unwrap();
    let mut runner = show_settings(&dir);
    type_color_code(&mut runner, "ff0000");
    press_down(&mut runner, CLOSE);
    let events = vec![
        press_enter(),
        mouse_at(&runner, MouseEventName::MouseUp, CLOSE),
    ];

    send_in_one_batch(&mut runner, events);

    assert!(!has_label(&runner, TITLE));
    assert_eq!(sheet_color(&mut runner), RED);
}

// 色のコードのEnterと、別の欄の押下によるフォーカスの移りが、描き直す前にまとめて届いても、止まらない。台紙は、その色になる。
#[test]
fn enter_in_the_same_batch_as_leaving_the_field_does_not_panic() {
    let dir = TempDir::new().unwrap();
    let mut runner = show_settings(&dir);
    type_color_code(&mut runner, "ff0000");
    let width = dialog_fields(&runner)[0].center;
    let mouse = |name| PlatformEvent::Mouse {
        name,
        cursor: width.into(),
        button: Some(MouseButton::Left),
    };
    let events = vec![
        press_enter(),
        mouse(MouseEventName::MouseDown),
        mouse(MouseEventName::MouseUp),
    ];

    send_in_one_batch(&mut runner, events);

    assert!(has_label(&runner, TITLE));
    assert_eq!(sheet_color_under_dialog(&mut runner), RED);
}

// 色のコードの欄を空にする打鍵と、Enterと、「閉じる」の押下が、描き直す前にまとめて届いても、止まらない。台紙の色は変わらない。
#[test]
fn enter_in_the_same_batch_as_emptying_the_color_code_does_not_panic() {
    let dir = TempDir::new().unwrap();
    let mut runner = show_settings(&dir);
    runner.click_cursor(color_code_field(&runner).center);
    runner.sync_and_update();
    press_down(&mut runner, CLOSE);
    let mut events = backspaces(7);
    events.push(press_enter());
    events.push(mouse_at(&runner, MouseEventName::MouseUp, CLOSE));

    send_in_one_batch(&mut runner, events);

    assert!(!has_label(&runner, TITLE));
    assert_eq!(sheet_color(&mut runner), WHITE);
}

// テキストオブジェクトを選んだまま「設定」を押し、色のコードの欄に打つと、欄に入る。テキストオブジェクトの文字は変わらない。
#[test]
fn color_code_field_takes_the_typing_while_a_text_object_is_selected() {
    let dir = TempDir::new().unwrap();
    let mut runner = show_sheet(dir.path(), WINDOW, (600, 400));
    add_sample_text(&mut runner);
    let text = text_of_the_only_item(&runner);
    click_label(&mut runner, SETTINGS);

    type_color_code(&mut runner, "ff0000");

    assert_eq!(color_code_text(&runner), "ff0000");
    assert_eq!(text_of_the_only_item(&runner), text);
}

fn settings_file(dir: &TempDir) -> std::path::PathBuf {
    dir.path().join("settings.json")
}

// 色を変えずに「閉じる」を押しても、設定のファイルは書かれない。
#[test]
fn closing_without_a_change_does_not_write_the_settings() {
    let dir = TempDir::new().unwrap();
    let mut runner = show_settings(&dir);
    let _ = fs::remove_file(settings_file(&dir));

    click_label(&mut runner, CLOSE);

    assert!(!settings_file(&dir).exists());
}

// 色のコードの欄を変えずにEnterを押しても、設定のファイルは書かれない。
#[test]
fn enter_in_the_color_code_field_without_a_change_does_not_write_the_settings() {
    let dir = TempDir::new().unwrap();
    let mut runner = show_settings(&dir);
    runner.click_cursor(color_code_field(&runner).center);
    runner.sync_and_update();
    let _ = fs::remove_file(settings_file(&dir));

    press_enter_now(&mut runner);

    assert!(!settings_file(&dir).exists());
}

// 色を選ぶ部品で色を選んだ後に、色のコードの欄から離れても、設定のファイルは、もう一度書かれない。
#[test]
fn leaving_the_color_code_field_after_picking_does_not_write_the_settings_again() {
    let dir = TempDir::new().unwrap();
    let mut runner = show_settings(&dir);
    pick_black(&mut runner);
    runner.click_cursor(color_code_field(&runner).center);
    runner.sync_and_update();
    let _ = fs::remove_file(settings_file(&dir));

    click_the_dialog_width(&mut runner);

    assert!(!settings_file(&dir).exists());
}

// 色のコードの欄を変えると、設定のファイルに、その色が書かれる。
#[test]
fn changed_color_code_writes_the_settings() {
    let dir = TempDir::new().unwrap();
    let mut runner = show_settings(&dir);
    let _ = fs::remove_file(settings_file(&dir));
    type_color_code(&mut runner, "ff0000");

    assert!(
        fs::read_to_string(settings_file(&dir))
            .unwrap()
            .contains("#ff0000")
    );
}

// 色のコードを打って台紙が塗られた後にEnterを押しても、設定のファイルは、もう一度書かれない。
#[test]
fn enter_after_typing_a_valid_color_code_does_not_write_the_settings_again() {
    let dir = TempDir::new().unwrap();
    let mut runner = show_settings(&dir);
    type_color_code(&mut runner, "ff0000");
    let _ = fs::remove_file(settings_file(&dir));

    press_enter_now(&mut runner);

    assert!(!settings_file(&dir).exists());
}

// 今の台紙の色と同じ色のコードを打っても、設定のファイルは書かれない。
#[test]
fn typing_the_current_color_code_does_not_write_the_settings() {
    let dir = TempDir::new().unwrap();
    let mut runner = show_settings(&dir);
    let _ = fs::remove_file(settings_file(&dir));

    type_color_code(&mut runner, "ffffff");

    assert!(!settings_file(&dir).exists());
}

// 色を選ぶ部品で色を選んだときに、欄の値が変わっても、設定のファイルは、もう一度書かれない。
#[test]
fn picking_a_color_does_not_write_the_settings_a_second_time() {
    let dir = TempDir::new().unwrap();
    let mut runner = show_settings(&dir);
    pick_black(&mut runner);
    let first = fs::metadata(settings_file(&dir))
        .unwrap()
        .modified()
        .unwrap();

    settle(&mut runner);

    let second = fs::metadata(settings_file(&dir))
        .unwrap()
        .modified()
        .unwrap();
    assert_eq!(first, second);
}

// 正しい色のコードの後に、正しくない値を打つと、台紙は前の色のままで、理由が表示される。
#[test]
fn invalid_value_after_a_valid_color_code_keeps_the_color_and_shows_the_reason() {
    let dir = TempDir::new().unwrap();
    let mut runner = show_settings(&dir);
    type_color_code(&mut runner, "ff0000");

    send_in_one_batch(&mut runner, backspaces(1));

    assert_eq!(sheet_color_under_dialog(&mut runner), RED);
    assert!(has_label(&runner, COLOR_CODE_REASON));
}

// 色のコードが正しくなる文字と、「閉じる」の押下が、描き直す前にまとめて届いても、止まらない。台紙は、その色になる。
#[test]
fn valid_key_in_the_same_batch_as_close_does_not_panic() {
    let dir = TempDir::new().unwrap();
    let mut runner = show_settings(&dir);
    type_color_code(&mut runner, "ff000");
    press_down(&mut runner, CLOSE);
    let events = vec![
        typed_character("0"),
        mouse_at(&runner, MouseEventName::MouseUp, CLOSE),
    ];

    send_in_one_batch(&mut runner, events);

    assert!(!has_label(&runner, TITLE));
    assert_eq!(sheet_color(&mut runner), RED);
}

// 「閉じる」の押下の後に、色のコードが正しくなる文字が、描き直す前に届いても、止まらない。その文字は、台紙の色を変えない。
#[test]
fn valid_key_after_close_in_the_same_batch_changes_nothing() {
    let dir = TempDir::new().unwrap();
    let mut runner = show_settings(&dir);
    type_color_code(&mut runner, "ff0000");
    press_down(&mut runner, CLOSE);
    let events = vec![
        mouse_at(&runner, MouseEventName::MouseUp, CLOSE),
        typed_character("1"),
    ];

    send_in_one_batch(&mut runner, events);

    assert!(!has_label(&runner, TITLE));
    assert_eq!(sheet_color(&mut runner), RED);
}

fn preset_row_focused_by_keys(
    dir: &TempDir,
    prepare: fn(&TestingRunner),
) -> (TestingRunner, Option<String>) {
    let mut runner = show_settings(dir);
    prepare(&runner);
    keyboard::navigate_with_the_keyboard(&runner);
    for _ in 0..20 {
        if keyboard::focused_role(&mut runner) == Some(AccessibilityRole::ComboBox) {
            break;
        }
        keyboard::press(&mut runner, Key::Named(NamedKey::Tab));
    }
    let button = keyboard::focused_name(&mut runner);
    assert_eq!(
        keyboard::focused_role(&mut runner),
        Some(AccessibilityRole::ComboBox)
    );
    keyboard::press(&mut runner, Key::Named(NamedKey::Enter));
    keyboard::press(&mut runner, Key::Named(NamedKey::ArrowDown));
    assert_eq!(
        keyboard::focused_role(&mut runner),
        Some(AccessibilityRole::ListBoxOption)
    );
    (runner, button)
}

// 台紙を開いたまま設定のダイアログで規定値の一覧の行にフォーカスを移し、Tabを押すと、フォーカスはダイアログの下ではなく、規定値のボタンに戻る。
#[test]
fn tab_on_a_preset_row_over_a_sheet_focuses_the_preset_button() {
    let dir = TempDir::new().unwrap();
    let (mut runner, button) = preset_row_focused_by_keys(&dir, |_| {});

    keyboard::press(&mut runner, Key::Named(NamedKey::Tab));

    assert_eq!(
        keyboard::focused_role(&mut runner),
        Some(AccessibilityRole::ComboBox)
    );
    assert_eq!(keyboard::focused_name(&mut runner), button);
}

// 台紙を開いたまま設定のダイアログで規定値の一覧の行にフォーカスを移し、Shift+Tabを押すと、フォーカスはダイアログの下ではなく、規定値のボタンに戻る。
#[test]
fn shift_tab_on_a_preset_row_over_a_sheet_focuses_the_preset_button() {
    let dir = TempDir::new().unwrap();
    let (mut runner, button) = preset_row_focused_by_keys(&dir, |_| {});

    keyboard::shift_tab(&mut runner);

    assert_eq!(
        keyboard::focused_role(&mut runner),
        Some(AccessibilityRole::ComboBox)
    );
    assert_eq!(keyboard::focused_name(&mut runner), button);
}

// 実際の窓のように、フォーカスの頼みですぐにフォーカスのidが変わっても、台紙の上の設定のダイアログで規定値の一覧の行でTabを押すと、フォーカスは規定値のボタンに戻る。
#[test]
fn tab_on_a_preset_row_over_a_sheet_focuses_the_preset_button_when_the_window_takes_the_focus_at_once()
 {
    let dir = TempDir::new().unwrap();
    let (mut runner, button) = preset_row_focused_by_keys(&dir, focus_like_a_window);

    keyboard::press(&mut runner, Key::Named(NamedKey::Tab));

    assert_eq!(
        keyboard::focused_role(&mut runner),
        Some(AccessibilityRole::ComboBox)
    );
    assert_eq!(keyboard::focused_name(&mut runner), button);
}

// 実際の窓のように、フォーカスの頼みですぐにフォーカスのidが変わっても、台紙の上の設定のダイアログで規定値の一覧の行でShift+Tabを押すと、フォーカスは規定値のボタンに戻る。
#[test]
fn shift_tab_on_a_preset_row_over_a_sheet_focuses_the_preset_button_when_the_window_takes_the_focus_at_once()
 {
    let dir = TempDir::new().unwrap();
    let (mut runner, button) = preset_row_focused_by_keys(&dir, focus_like_a_window);

    keyboard::shift_tab(&mut runner);

    assert_eq!(
        keyboard::focused_role(&mut runner),
        Some(AccessibilityRole::ComboBox)
    );
    assert_eq!(keyboard::focused_name(&mut runner), button);
}

// 実際の窓のように、フォーカスの頼みですぐにフォーカスのidが変わっても、台紙の設定のダイアログで、規定値の一覧をマウスで開いたまま、背景色のコードの欄を押すと、一覧が閉じ、フォーカスは背景色のコードの欄に移る。打った文字は、その欄に入る。
#[test]
fn color_code_field_pressed_while_the_preset_list_is_open_takes_the_focus_when_the_window_takes_the_focus_at_once()
 {
    let dir = TempDir::new().unwrap();
    let mut runner = show_settings(&dir);
    focus_like_a_window(&runner);
    click_label(&mut runner, "ユーザー指定値");
    assert!(keyboard::focused_role(&mut runner) == Some(AccessibilityRole::ListBoxOption));

    type_color_code(&mut runner, "#123456");
    settle(&mut runner);

    assert!(super::drawing_menu::role_areas(&runner, AccessibilityRole::ListBoxOption).is_empty());
    assert_eq!(color_code_field(&runner).text, "#123456");
}
