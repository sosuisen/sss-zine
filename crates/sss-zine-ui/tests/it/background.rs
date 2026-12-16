use std::{fs, path::Path, time::Duration};

use freya_testing::prelude::*;
use sss_zine_core::RgbColor;
use sss_zine_ui::FileDialogs;
use tempfile::TempDir;

use super::background_image::is_disabled;
use super::exporting::export;
use super::saving::FakeDialog;
use super::selection::frame_areas;
use super::shadow_color::picker_code;
use super::sheet_size_dialog::{
    color_code_area, color_code_field, fields, mouse_at, press_down, send_in_one_batch,
    type_color_code, typed_character,
};
use super::sheet_view::{
    Area, area_of, cancelled_dialogs, drop_files, label_area, painted_color, plain_png, sheet_area,
    start_new_sheet,
};

const PICKER: &str = "背景色の選択";
const SHEET_ROW: &str = "台紙";
const CHANGE: &str = "設定";
pub(super) const NAVY: [u8; 3] = [0, 0, 128];
const WHITE: [u8; 3] = [255, 255, 255];
const RED: [u8; 3] = [255, 0, 0];
const WINDOW: (f32, f32) = (1024., 768.);
const COLOR_CODE_REASON: &str = "色のコードは、「#RRGGBB」か「RRGGBB」の形で入力してください。";

pub(super) fn write_settings(dir: &Path, background: &str) {
    fs::write(
        dir.join("settings.json"),
        format!(r#"{{"sheet_width": 600, "sheet_height": 400, "background": "{background}"}}"#),
    )
    .unwrap();
}

fn click(runner: &mut TestingRunner, at: (f32, f32)) {
    runner.click_cursor((f64::from(at.0), f64::from(at.1)));
    runner.poll(Duration::from_millis(10), Duration::from_millis(400));
}

fn click_label(runner: &mut TestingRunner, text: &str) {
    let center = label_area(runner, |label| label == text)
        .unwrap_or_else(|| panic!("missing label: {text}"))
        .center();
    click(runner, center);
}

pub(super) fn create(dir: &Path, dialogs: FileDialogs) -> TestingRunner {
    let mut runner = start_new_sheet(dir, WINDOW, 1., dialogs);
    click_label(&mut runner, "作成");
    runner
}

fn picker_area(runner: &TestingRunner) -> Area {
    runner
        .find(|node, element| {
            let accessibility = element.accessibility();
            (accessibility.builder.label() == Some(PICKER)
                && accessibility.builder.role() == AccessibilityRole::Group)
                .then(|| area_of(&node))
        })
        .expect("missing the color picker")
}

fn pick_black(runner: &mut TestingRunner) {
    let picker = picker_area(runner);
    click(runner, (picker.left + 20., picker.top + 12.));
    let swatch_right = picker.left + 40.;
    click(runner, (swatch_right + 12., picker.top + 8. + 137.));
    click_label(runner, "背景色");
}

fn sheet_color(runner: &mut TestingRunner) -> [u8; 3] {
    let sheet = sheet_area(runner);
    painted_color(runner, (sheet.left + 4., sheet.top + 4.))
}

fn is_dark(color: [u8; 3]) -> bool {
    color.iter().all(|channel| *channel < 40)
}

// 台紙のサイズのダイアログの背景色は、前回の色から始まる。そのまま「作成」を押すと、台紙はその色で描かれる。
#[test]
fn sheet_size_dialog_starts_with_the_last_background() {
    let dir = TempDir::new().unwrap();
    write_settings(dir.path(), "#000080");

    let mut runner = create(dir.path(), cancelled_dialogs());

    assert_eq!(sheet_color(&mut runner), NAVY);
}

// 台紙のサイズのダイアログで背景色を選んでから「作成」を押すと、台紙はその色で描かれる。色を選ぶ部品の、色の四角の左下は黒である。
#[test]
fn background_chosen_in_the_sheet_size_dialog_paints_the_sheet() {
    let dir = TempDir::new().unwrap();
    let mut runner = start_new_sheet(dir.path(), WINDOW, 1., cancelled_dialogs());

    pick_black(&mut runner);
    click_label(&mut runner, "作成");

    let color = sheet_color(&mut runner);
    assert!(is_dark(color), "{color:?}");
}

// オブジェクトパネルの「台紙」の行には、「設定」のボタンだけがある。「背景色変更」と「サイズ変更」のボタンはない。オブジェクトの項目は、すべてこの行の上にある。この行には、削除のボタンがない。
#[test]
fn sheet_row_is_at_the_bottom_of_the_object_panel() {
    let dir = TempDir::new().unwrap();
    write_settings(dir.path(), "#ffffff");
    let mut runner = create(dir.path(), cancelled_dialogs());
    let file = plain_png(dir.path(), "sample.png", 20, RED);
    drop_files(&mut runner, &[file], (100., 100.));

    let row = label_area(&runner, |text| text == SHEET_ROW).expect("missing the sheet row");
    let change = label_area(&runner, |text| text == CHANGE).expect("missing the button");
    let item = label_area(&runner, |text| text == "sample.png").expect("missing the item");

    assert!(item.bottom() <= row.top, "{item:?} {row:?}");
    assert_eq!(row.center().1.round(), change.center().1.round());
    assert!(row.right() <= change.left, "{row:?} {change:?}");
    assert!(change.right() <= WINDOW.0, "{change:?}");
    assert!(label_area(&runner, |text| text == "背景色変更").is_none());
    assert!(label_area(&runner, |text| text == "サイズ変更").is_none());
    let deletes = runner.find_many(|node, element| {
        (element.accessibility().builder.label() == Some("削除")).then(|| area_of(&node))
    });
    assert_eq!(deletes.len(), 1);
}

// 台紙の行を押しても、オブジェクトは選ばれず、今の選択も変わらない。
#[test]
fn pressing_the_sheet_row_keeps_the_selection() {
    let dir = TempDir::new().unwrap();
    write_settings(dir.path(), "#ffffff");
    let mut runner = create(dir.path(), cancelled_dialogs());
    let file = plain_png(dir.path(), "sample.png", 20, RED);
    drop_files(&mut runner, &[file], (100., 100.));
    let before = frame_areas(&runner);

    click_label(&mut runner, SHEET_ROW);

    assert_eq!(frame_areas(&runner).len(), 1);
    assert_eq!(frame_areas(&runner)[0].center(), before[0].center());
}

// 書き出したPNGは、台紙の背景色で塗られる。
#[test]
fn exported_png_is_painted_with_the_background() {
    let dir = TempDir::new().unwrap();
    write_settings(dir.path(), "#000080");
    let dialog = FakeDialog::exporting(dir.path().join("sample.png"));
    let mut runner = create(dir.path(), dialog.dialogs());

    let picture = export(&mut runner, &dir);

    assert_eq!(picture.get_pixel(0, 0).0, [0, 0, 128, 255]);
    assert_eq!(picture.get_pixel(599, 399).0, [0, 0, 128, 255]);
    assert_ne!(sheet_color(&mut runner), WHITE);
}

fn press_color_code(runner: &mut TestingRunner, code: &str) {
    let picker = picker_area(runner);
    click(runner, (picker.left + 20., picker.top + 12.));
    click_label(runner, code);
}

// 台紙のサイズのダイアログで、色を選ぶ部品の色のコードを押すと、止まらずに、コピーのメニューが出る。
#[test]
fn color_code_in_the_sheet_size_dialog_opens_the_copy_menu() {
    let dir = TempDir::new().unwrap();
    write_settings(dir.path(), "#000080");
    let mut runner = start_new_sheet(dir.path(), WINDOW, 1., cancelled_dialogs());

    press_color_code(&mut runner, "#000080");

    assert!(label_area(&runner, |text| text == "Copy as HEX").is_some());
}

// 台紙のサイズのダイアログで色を選んでから「キャンセル」を押すと、選んだ色は捨てられる。もう一度「新規作成」を押して「作成」を押すと、台紙は前回の色で描かれる。
#[test]
fn cancelled_sheet_size_dialog_drops_the_chosen_background() {
    let dir = TempDir::new().unwrap();
    write_settings(dir.path(), "#000080");
    let mut runner = start_new_sheet(dir.path(), WINDOW, 1., cancelled_dialogs());
    pick_black(&mut runner);

    click_label(&mut runner, "キャンセル");
    click_label(&mut runner, "新規作成");
    click_label(&mut runner, "作成");

    assert_eq!(sheet_color(&mut runner), NAVY);
}

fn press_enter(runner: &mut TestingRunner) {
    runner.press_key(Key::Named(NamedKey::Enter));
    runner.sync_and_update();
}

fn enter_event() -> PlatformEvent {
    PlatformEvent::Keyboard {
        name: KeyboardEventName::KeyDown,
        key: Key::Named(NamedKey::Enter),
        code: Code::Unidentified,
        modifiers: Modifiers::default(),
    }
}

// 台紙のサイズのダイアログには、前回の背景色のコードが入った「色のコード」の欄がある。
#[test]
fn sheet_size_dialog_has_a_color_code_field_with_the_last_background() {
    let dir = TempDir::new().unwrap();
    write_settings(dir.path(), "#000080");

    let runner = start_new_sheet(dir.path(), WINDOW, 1., cancelled_dialogs());

    assert!(color_code_area(&runner).is_some());
    assert_eq!(color_code_field(&runner).text, "#000080");
}

// 色のコードを打ってEnterを押してから「作成」を押すと、台紙はその色で描かれる。
#[test]
fn color_code_with_enter_is_the_background_of_the_new_sheet() {
    let dir = TempDir::new().unwrap();
    let mut runner = start_new_sheet(dir.path(), WINDOW, 1., cancelled_dialogs());
    type_color_code(&mut runner, "#ff0000");
    press_enter(&mut runner);

    click_label(&mut runner, "作成");

    assert_eq!(sheet_color(&mut runner), RED);
}

// 色のコードを打っただけで「作成」を押すと、欄の値がそのまま使われ、台紙はその色で描かれる。
#[test]
fn color_code_without_enter_is_the_background_of_the_new_sheet() {
    let dir = TempDir::new().unwrap();
    let mut runner = start_new_sheet(dir.path(), WINDOW, 1., cancelled_dialogs());
    type_color_code(&mut runner, "ff0000");

    click_label(&mut runner, "作成");

    assert_eq!(sheet_color(&mut runner), RED);
}

// 色のコードにならない値のときは、理由が表示され、「作成」は押せない。押しても、台紙は作られない。
#[test]
fn create_does_nothing_while_the_color_code_is_invalid() {
    let dir = TempDir::new().unwrap();
    write_settings(dir.path(), "#000080");
    let mut runner = start_new_sheet(dir.path(), WINDOW, 1., cancelled_dialogs());
    type_color_code(&mut runner, "12345");
    press_enter(&mut runner);
    assert!(label_area(&runner, |label| label == COLOR_CODE_REASON).is_some());
    assert!(is_disabled(&runner, "作成"));

    click_label(&mut runner, "作成");

    assert!(label_area(&runner, |label| label == "台紙サイズ").is_some());
}

// 色のコードが正しくなると、「作成」は押せる。
#[test]
fn create_is_enabled_while_the_color_code_is_valid() {
    let dir = TempDir::new().unwrap();

    let runner = start_new_sheet(dir.path(), WINDOW, 1., cancelled_dialogs());

    assert!(!is_disabled(&runner, "作成"));
}

// 色を選ぶ部品を囲む要素は、「背景色の選択」という名前の、グループの役割を持つ。
#[test]
fn picker_is_a_named_group() {
    let dir = TempDir::new().unwrap();
    let runner = start_new_sheet(dir.path(), WINDOW, 1., cancelled_dialogs());

    let groups = runner.find_many(|_, element| {
        let accessibility = element.accessibility();
        (accessibility.builder.label() == Some(PICKER)
            && accessibility.builder.role() == AccessibilityRole::Group)
            .then_some(())
    });

    assert_eq!(groups.len(), 1);
}

// 色のコードが正しい間は、理由は表示されない。
#[test]
fn valid_color_code_shows_no_reason() {
    let dir = TempDir::new().unwrap();

    let runner = start_new_sheet(dir.path(), WINDOW, 1., cancelled_dialogs());

    assert!(label_area(&runner, |label| label == COLOR_CODE_REASON).is_none());
}

// 色を選ぶ部品で色を選ぶと、色のコードの欄の値が、その色のコードになる。「作成」を押すと、台紙はその色で描かれる。
#[test]
fn picked_color_updates_the_color_code_field() {
    let dir = TempDir::new().unwrap();
    let mut runner = start_new_sheet(dir.path(), WINDOW, 1., cancelled_dialogs());

    pick_black(&mut runner);
    let shown = RgbColor::parse(&color_code_field(&runner).text).unwrap();
    click_label(&mut runner, "作成");

    let painted = sheet_color(&mut runner);
    assert_eq!([shown.red(), shown.green(), shown.blue()], painted);
    assert!(is_dark(painted), "{painted:?}");
}

// 色のコードのEnterと、「作成」の押下が、描き直す前にまとめて届いても、止まらない。台紙は、その色で作られる。
#[test]
fn enter_in_the_same_batch_as_create_does_not_panic() {
    let dir = TempDir::new().unwrap();
    let mut runner = start_new_sheet(dir.path(), WINDOW, 1., cancelled_dialogs());
    type_color_code(&mut runner, "ff0000");
    press_down(&mut runner, "作成");
    let events = vec![
        enter_event(),
        mouse_at(&runner, MouseEventName::MouseUp, "作成"),
    ];

    send_in_one_batch(&mut runner, events);

    assert_eq!(sheet_color(&mut runner), RED);
}

// 色のコードのEnterと、別の欄の押下によるフォーカスの移りが、描き直す前にまとめて届いても、止まらない。「作成」を押すと、台紙は、その色で作られる。
#[test]
fn enter_in_the_same_batch_as_leaving_the_field_does_not_panic() {
    let dir = TempDir::new().unwrap();
    let mut runner = start_new_sheet(dir.path(), WINDOW, 1., cancelled_dialogs());
    type_color_code(&mut runner, "ff0000");
    let width = fields(&runner)[0].center;
    let mouse = |name| PlatformEvent::Mouse {
        name,
        cursor: width.into(),
        button: Some(MouseButton::Left),
    };
    let events = vec![
        enter_event(),
        mouse(MouseEventName::MouseDown),
        mouse(MouseEventName::MouseUp),
    ];

    send_in_one_batch(&mut runner, events);
    click_label(&mut runner, "作成");

    assert_eq!(sheet_color(&mut runner), RED);
}

// 色のコードの欄を空にする打鍵と、Enterと、「作成」の押下が、描き直す前にまとめて届いても、止まらない。押下は捨てられ、台紙は作られない。
#[test]
fn create_press_in_the_same_batch_as_emptying_the_color_code_is_dropped() {
    let dir = TempDir::new().unwrap();
    write_settings(dir.path(), "#000080");
    let mut runner = start_new_sheet(dir.path(), WINDOW, 1., cancelled_dialogs());
    runner.click_cursor(color_code_field(&runner).center);
    runner.sync_and_update();
    press_down(&mut runner, "作成");
    let mut events = super::sheet_size_dialog::backspaces(7);
    events.push(enter_event());
    events.push(mouse_at(&runner, MouseEventName::MouseUp, "作成"));

    send_in_one_batch(&mut runner, events);

    assert!(label_area(&runner, |label| label == "台紙サイズ").is_some());
}

// 色のコードが正しくなる文字を打つと、Enterを押さなくても、色を選ぶ部品がその色になる。
#[test]
fn typing_a_valid_color_code_sets_the_picker_color() {
    let dir = TempDir::new().unwrap();
    let mut runner = start_new_sheet(dir.path(), WINDOW, 1., cancelled_dialogs());

    type_color_code(&mut runner, "ff0000");

    let picker = picker_area(&runner);
    let swatch = painted_color(&mut runner, (picker.left + 20., picker.top + 12.));
    assert_eq!(swatch, RED);
}

// 色のコードが正しくなる文字を打った後に、正しくない値にすると、「作成」は押せなくなり、理由が表示される。
#[test]
fn invalid_value_after_a_valid_color_code_disables_create_and_shows_the_reason() {
    let dir = TempDir::new().unwrap();
    let mut runner = start_new_sheet(dir.path(), WINDOW, 1., cancelled_dialogs());
    type_color_code(&mut runner, "ff0000");

    send_in_one_batch(&mut runner, super::sheet_size_dialog::backspaces(1));

    assert!(label_area(&runner, |label| label == COLOR_CODE_REASON).is_some());
    assert!(is_disabled(&runner, "作成"));
}

// 「作成」の押下の後に、色のコードが正しくなる文字が、描き直す前に届いても、止まらない。台紙は、押したときの色で作られる。
#[test]
fn valid_key_after_create_in_the_same_batch_does_not_change_the_sheet() {
    let dir = TempDir::new().unwrap();
    let mut runner = start_new_sheet(dir.path(), WINDOW, 1., cancelled_dialogs());
    type_color_code(&mut runner, "ff0000");
    press_down(&mut runner, "作成");
    let events = vec![
        mouse_at(&runner, MouseEventName::MouseUp, "作成"),
        typed_character("1"),
    ];

    send_in_one_batch(&mut runner, events);

    assert_eq!(sheet_color(&mut runner), RED);
}

// 色のコードの欄に打った色のあとに、色を選ぶ部品を開くと、部品は、その色から始まる。部品の中の色のコードのボタンは、打った色のコードを示す。
#[test]
fn picker_starts_from_the_typed_color_code() {
    let dir = TempDir::new().unwrap();
    let mut runner = start_new_sheet(dir.path(), WINDOW, 1., cancelled_dialogs());
    type_color_code(&mut runner, "0000ff");

    let picker = picker_area(&runner);
    click(&mut runner, (picker.left + 20., picker.top + 12.));

    assert_eq!(picker_code(&runner).as_deref(), Some("#0000FF"));
}
