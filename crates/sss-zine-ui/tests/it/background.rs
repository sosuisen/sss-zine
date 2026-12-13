use std::{fs, path::Path, time::Duration};

use freya_testing::prelude::*;
use sss_zine_ui::FileDialogs;
use tempfile::TempDir;

use super::exporting::export;
use super::saving::FakeDialog;
use super::selection::frame_areas;
use super::sheet_view::{
    Area, area_of, cancelled_dialogs, drop_files, label_area, painted_color, plain_png, sheet_area,
    start_new_sheet,
};

const PICKER: &str = "背景色の選択";
const SHEET_ROW: &str = "台紙";
const CHANGE: &str = "設定";
const NAVY: [u8; 3] = [0, 0, 128];
const WHITE: [u8; 3] = [255, 255, 255];
const RED: [u8; 3] = [255, 0, 0];
const WINDOW: (f32, f32) = (1024., 768.);

fn write_settings(dir: &Path, background: &str) {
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

fn create(dir: &Path, dialogs: FileDialogs) -> TestingRunner {
    let mut runner = start_new_sheet(dir, WINDOW, 1., dialogs);
    click_label(&mut runner, "作成");
    runner
}

fn picker_area(runner: &TestingRunner) -> Area {
    runner
        .find(|node, element| {
            (element.accessibility().builder.label() == Some(PICKER)).then(|| area_of(&node))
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

// オブジェクトパネルの一番下に、「台紙」の行があり、「設定」のボタンだけがある。「背景色変更」と「サイズ変更」のボタンはない。オブジェクトの項目は、すべてその上にある。台紙の行には、削除のボタンがない。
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
        freya::prelude::Label::try_downcast(element)
            .filter(|label| label.text == "削除")
            .map(|_| area_of(&node))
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

// 「背景色変更」を押すと、背景色のダイアログが出る。色を選んで「OK」を押すと、ダイアログが閉じ、台紙はその色で描かれる。次の起動の台紙のサイズのダイアログも、その色から始まる。
#[test]
fn background_dialog_changes_the_color_of_the_sheet() {
    let dir = TempDir::new().unwrap();
    write_settings(dir.path(), "#ffffff");
    let mut runner = create(dir.path(), cancelled_dialogs());

    click_label(&mut runner, CHANGE);
    pick_black(&mut runner);
    click_label(&mut runner, "OK");

    assert!(label_area(&runner, |text| text == "OK").is_none());
    let color = sheet_color(&mut runner);
    assert!(is_dark(color), "{color:?}");
    let mut next = create(dir.path(), cancelled_dialogs());
    assert_eq!(sheet_color(&mut next), color);
}

// 背景色のダイアログで色を選んでも、「キャンセル」を押すと、台紙の色は変わらない。色を選ぶ部品は、外を押すと閉じる。
#[test]
fn cancelled_background_dialog_keeps_the_color_of_the_sheet() {
    let dir = TempDir::new().unwrap();
    write_settings(dir.path(), "#000080");
    let mut runner = create(dir.path(), cancelled_dialogs());

    click_label(&mut runner, CHANGE);
    pick_black(&mut runner);
    click_label(&mut runner, "キャンセル");

    assert!(label_area(&runner, |text| text == "キャンセル").is_none());
    assert_eq!(sheet_color(&mut runner), NAVY);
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

// 背景色のダイアログで、色を選ぶ部品の色のコードを押すと、止まらずに、コピーのメニューが出る。
#[test]
fn color_code_in_the_background_dialog_opens_the_copy_menu() {
    let dir = TempDir::new().unwrap();
    write_settings(dir.path(), "#000080");
    let mut runner = create(dir.path(), cancelled_dialogs());
    click_label(&mut runner, CHANGE);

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
