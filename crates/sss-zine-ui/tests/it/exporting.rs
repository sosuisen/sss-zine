use std::path::Path;

use freya::prelude::AccessibilityRole;
use freya_testing::prelude::*;
use image::{Rgba, RgbaImage};
use sss_zine_core::ExportKind;
use tempfile::TempDir;

use super::drawing_menu::{panel_names, role_areas};
use super::font_family::choose;
use super::leaving::{has_question, launch};
use super::saving::{FakeDialog, file_names, press_save, says_that_the_save_failed, show};
use super::selection::frame_areas;
use super::sheet_view::{
    Area, NEW_SHEET, drop_files, label_area, plain_png, sheet_area, show_sheet_with_dialogs,
    start_new_sheet, start_with_dialogs, toolbar_area,
};
use super::text::{add_sample_text, click, press_add_text};
use super::typing::{compose, type_characters};
use super::waiting::settle;

const EXPORT: &str = "書き出す";
const EXPORT_PNG: &str = "PNGで書き出す";
const EXPORT_PDF: &str = "PDFで書き出す";
const OPEN: &str = "開く";
const EXPORT_FAILED: &str = "書き出せませんでした。";
const WINDOW: (f32, f32) = (1024., 768.);
const OUTSIDE_THE_SHEET: (f32, f32) = (500., 5.);
const WHITE: Rgba<u8> = Rgba([255, 255, 255, 255]);
const RED: Rgba<u8> = Rgba([255, 0, 0, 255]);
const GREEN: Rgba<u8> = Rgba([0, 255, 0, 255]);

fn area(runner: &TestingRunner, text: &str) -> Area {
    label_area(runner, |label| label == text).unwrap_or_else(|| panic!("missing label: {text}"))
}

pub(super) fn open_export_menu(runner: &mut TestingRunner) {
    let button = area(runner, EXPORT);
    click(runner, button.center());
}

pub(super) fn is_export_menu_open(runner: &TestingRunner) -> bool {
    label_area(runner, |text| text == EXPORT_PNG).is_some()
}

fn choose_in_the_export_menu(runner: &mut TestingRunner, row: &str) {
    let row = area(runner, row);
    click(runner, row.center());
    runner.sync_and_update();
    runner.sync_and_update();
}

fn press_export_as(runner: &mut TestingRunner, row: &str) {
    open_export_menu(runner);
    choose_in_the_export_menu(runner, row);
}

fn press_export(runner: &mut TestingRunner) {
    press_export_as(runner, EXPORT_PNG);
}

fn says_that_the_export_failed(runner: &TestingRunner) -> bool {
    label_area(runner, |text| text == EXPORT_FAILED).is_some()
}

pub(super) fn show_exporting(
    dir: &TempDir,
    sheet: (u32, u32),
    display_scale: f64,
) -> TestingRunner {
    let dialog = FakeDialog::exporting(dir.path().join("sample.png"));
    show_sheet_with_dialogs(dir.path(), WINDOW, sheet, display_scale, dialog.dialogs())
}

fn drop_at_the_center(
    runner: &mut TestingRunner,
    dir: &Path,
    name: &str,
    size: u32,
    color: Rgba<u8>,
) {
    let [red, green, blue, _] = color.0;
    let file = plain_png(dir, name, size, [red, green, blue]);
    drop_files(runner, &[file], OUTSIDE_THE_SHEET);
}

pub(super) fn export(runner: &mut TestingRunner, dir: &TempDir) -> RgbaImage {
    press_export(runner);
    image::open(dir.path().join("sample.png"))
        .expect("missing the exported PNG file")
        .to_rgba8()
}

fn is_dark(pixel: &Rgba<u8>) -> bool {
    pixel.0[..3].iter().all(|channel| *channel < 128)
}

pub(super) fn dark_pixels(picture: &RgbaImage) -> Vec<(u32, u32)> {
    picture
        .enumerate_pixels()
        .filter(|(_, _, pixel)| is_dark(pixel))
        .map(|(x, y, _)| (x, y))
        .collect()
}

// ツールバーの「開く」のボタンの右に、「書き出す」のボタンがある。ボタンは、台紙より上にある。
#[test]
fn export_button_is_right_of_the_open_button_in_the_toolbar() {
    let dir = TempDir::new().unwrap();
    let runner = show(&dir, &FakeDialog::default());

    let open = area(&runner, OPEN);
    let export = area(&runner, EXPORT);
    let sheet = sheet_area(&runner);

    assert!(open.right() <= export.left, "{open:?} {export:?}");
    assert!(export.bottom() <= sheet.top, "{export:?} {sheet:?}");
}

// 台紙が作られる前の、スタートアップダイアログと台紙サイズのダイアログには、「書き出す」のボタンはない。
#[test]
fn export_button_is_not_shown_before_the_sheet_is_made() {
    let dir = TempDir::new().unwrap();
    let mut start_up = start_with_dialogs(dir.path(), WINDOW, 1., FakeDialog::default().dialogs());
    start_up.sync_and_update();
    let size_dialog = start_new_sheet(dir.path(), WINDOW, 1., FakeDialog::default().dialogs());

    assert!(label_area(&start_up, |text| text == NEW_SHEET).is_some());
    assert!(label_area(&size_dialog, |text| text == "台紙サイズ").is_some());
    for runner in [&start_up, &size_dialog] {
        assert!(label_area(runner, |text| text == EXPORT).is_none());
    }
}

// 「書き出す」を押すと、ボタンのすぐ下に、ボタンの左端にそろえて、メニューが開く。メニューには、「PNGで書き出す」と「PDFで書き出す」が、この順に上から並ぶ。押す前は、ない。開いただけでは、書き出す場所を尋ねるダイアログは出ない。
#[test]
fn pressing_export_opens_a_menu_with_the_two_kinds() {
    let dir = TempDir::new().unwrap();
    let dialog = FakeDialog::default();
    let mut runner = show(&dir, &dialog);
    assert!(label_area(&runner, |text| text == EXPORT_PNG).is_none());
    assert!(label_area(&runner, |text| text == EXPORT_PDF).is_none());

    open_export_menu(&mut runner);

    let button = area(&runner, EXPORT);
    let menu = role_areas(&runner, AccessibilityRole::Menu)[0];
    let png = area(&runner, EXPORT_PNG);
    let pdf = area(&runner, EXPORT_PDF);
    assert!((menu.left - button.left).abs() < 16., "{menu:?} {button:?}");
    assert!(
        menu.top >= button.bottom() - 1. && menu.top - button.bottom() < 16.,
        "{menu:?} {button:?}"
    );
    assert!(menu.top <= png.top, "{menu:?} {png:?}");
    assert!(png.bottom() <= pdf.top, "{png:?} {pdf:?}");
    assert!(pdf.bottom() <= menu.bottom(), "{pdf:?} {menu:?}");
    assert_eq!(dialog.export_asked(), [""; 0]);
}

// 保存の名前がまだない台紙で「PNGで書き出す」を選ぶと、PNGの場所を尋ねるダイアログが、「無題.png」を既定のファイル名にして出て、メニューは閉じる。選ぶたびに出る。保存する場所を尋ねるダイアログと、開くファイルを尋ねるダイアログは、出ない。
#[test]
fn choosing_png_shows_the_export_dialog_every_time() {
    let dir = TempDir::new().unwrap();
    let dialog = FakeDialog::default();
    let mut runner = show(&dir, &dialog);
    assert_eq!(dialog.export_asked(), [""; 0]);

    press_export(&mut runner);
    assert_eq!(dialog.export_asked(), ["無題.png"]);
    assert!(!is_export_menu_open(&runner));

    press_export(&mut runner);
    assert_eq!(dialog.export_asked(), ["無題.png", "無題.png"]);
    assert_eq!(dialog.export_kinds_asked(), [ExportKind::Png; 2]);
    assert_eq!(dialog.asked(), [""; 0]);
    assert_eq!(dialog.open_asked(), 0);
}

// 保存の名前がまだない台紙で「PDFで書き出す」を選ぶと、PDFの場所を尋ねるダイアログが、「無題.pdf」を既定のファイル名にして出て、メニューは閉じる。
#[test]
fn choosing_pdf_shows_the_export_dialog_for_a_pdf() {
    let dir = TempDir::new().unwrap();
    let dialog = FakeDialog::default();
    let mut runner = show(&dir, &dialog);

    press_export_as(&mut runner, EXPORT_PDF);

    assert_eq!(dialog.export_asked(), ["無題.pdf"]);
    assert_eq!(dialog.export_kinds_asked(), [ExportKind::Pdf]);
    assert!(!is_export_menu_open(&runner));
}

// 保存したあとに書き出すと、書き出す場所を尋ねるダイアログの既定のファイル名は、保存したファイルの名前の拡張子を、選んだ種類の拡張子に替えたものである。
#[test]
fn export_dialog_starts_with_the_name_of_the_saved_file_in_the_chosen_kind() {
    let dir = TempDir::new().unwrap();
    let dialog = FakeDialog::answering(dir.path().join("sample.zine"));
    let mut runner = show(&dir, &dialog);
    press_save(&mut runner);

    press_export(&mut runner);
    press_export_as(&mut runner, EXPORT_PDF);

    assert_eq!(dialog.export_asked(), ["sample.png", "sample.pdf"]);
}

// 書き出しのメニューの外を押すと、メニューが閉じ、書き出す場所を尋ねるダイアログは出ない。
#[test]
fn pressing_outside_the_export_menu_closes_it() {
    let dir = TempDir::new().unwrap();
    let dialog = FakeDialog::default();
    let mut runner = show(&dir, &dialog);
    open_export_menu(&mut runner);
    assert!(is_export_menu_open(&runner));

    let sheet = sheet_area(&runner);
    click(&mut runner, sheet.center());

    assert!(!is_export_menu_open(&runner));
    assert_eq!(dialog.export_asked(), [""; 0]);
}

// 書き出しのメニューが開いているときに「書き出す」をもう一度押すと、メニューが閉じる。
#[test]
fn pressing_export_again_closes_the_export_menu() {
    let dir = TempDir::new().unwrap();
    let mut runner = show(&dir, &FakeDialog::default());
    open_export_menu(&mut runner);

    open_export_menu(&mut runner);

    assert!(!is_export_menu_open(&runner));
}

// Escを押すと、書き出しのメニューが閉じ、書き出す場所を尋ねるダイアログは出ない。
#[test]
fn escape_closes_the_export_menu() {
    let dir = TempDir::new().unwrap();
    let dialog = FakeDialog::default();
    let mut runner = show(&dir, &dialog);
    open_export_menu(&mut runner);

    runner.press_key(Key::Named(NamedKey::Escape));
    runner.sync_and_update();

    assert!(!is_export_menu_open(&runner));
    assert_eq!(dialog.export_asked(), [""; 0]);
}

// 書き出しのメニューを開いたまま、×ボタンで保存するかを尋ねるダイアログが出ると、何も押さなくても、メニューは閉じる。そのあと、項目があった所を押しても、書き出す場所を尋ねるダイアログは出ない。
#[test]
fn question_from_the_close_button_closes_the_export_menu() {
    let dir = TempDir::new().unwrap();
    let mut launched = launch(&dir, &FakeDialog::default());
    let runner = &mut launched.runner;
    add_sample_text(runner);
    open_export_menu(runner);
    let row = area(runner, EXPORT_PDF);

    launched.exit.on_close();
    settle(runner);

    assert!(has_question(runner));
    assert!(!is_export_menu_open(runner));
    assert!(role_areas(runner, AccessibilityRole::Menu).is_empty());
    click(runner, row.center());
    assert!(has_question(runner));
    assert_eq!(launched.dialog.export_asked(), [""; 0]);
}

// 書き出しのメニューが開いている間は、選択しているテキストに文字が入らない。
#[test]
fn typing_does_not_reach_the_selected_text_behind_the_export_menu() {
    let dir = TempDir::new().unwrap();
    let mut runner = show(&dir, &FakeDialog::default());
    press_add_text(&mut runner);
    type_characters(&mut runner, "sample");
    let before = panel_names(&runner);

    open_export_menu(&mut runner);
    runner.write_text("x");
    runner.sync_and_update();

    assert!(is_export_menu_open(&runner));
    assert_eq!(panel_names(&runner), before);
}

// 書き出しのダイアログを取り消すと、ファイルは書かれず、画面には、何も表示されない。ダイアログは1回出て、画面は、その取り消しの答えを受け取っている。
#[test]
fn cancelled_dialog_exports_nothing() {
    let dir = TempDir::new().unwrap();
    let dialog = FakeDialog::default();
    let mut runner = show(&dir, &dialog);

    press_export(&mut runner);

    assert_eq!(dialog.export_asked().len(), 1);
    assert_eq!(dialog.answers_taken(), 1);
    assert_eq!(file_names(&dir), ["settings.json"]);
    assert!(!says_that_the_export_failed(&runner));
}

// 「保存できませんでした」の表示は、「書き出す」を押して書き出しのメニューを開いただけでは消えない。メニューの「PNGで書き出す」を選ぶと消える。書き出しのダイアログを取り消しても、戻らない。
#[test]
fn save_failure_message_goes_away_when_a_kind_is_chosen_in_the_export_menu() {
    let dir = TempDir::new().unwrap();
    let dialog = FakeDialog::answering(dir.path().join("missing").join("sample.zine"));
    let mut runner = show(&dir, &dialog);
    press_save(&mut runner);
    assert!(says_that_the_save_failed(&runner));

    open_export_menu(&mut runner);
    assert!(says_that_the_save_failed(&runner));
    choose_in_the_export_menu(&mut runner, EXPORT_PNG);

    assert!(!says_that_the_save_failed(&runner));
}

// 書き出す場所を選ぶと、その場所にPNGのファイルが書かれる。PNGの大きさは、台紙のピクセル数と同じである。画像のある所は画像の色で、オブジェクトのない所は台紙の白である。画像の端は、台紙のピクセルの位置とちょうど合う。画面には、何も表示されず、フォルダーに、ほかのファイルは残らない。
#[test]
fn chosen_place_gets_a_png_of_the_size_of_the_sheet() {
    let dir = TempDir::new().unwrap();
    let mut runner = show_exporting(&dir, (600, 400), 1.);
    drop_at_the_center(&mut runner, dir.path(), "red.png", 100, RED);

    let picture = export(&mut runner, &dir);

    assert_eq!(picture.dimensions(), (600, 400));
    assert_eq!(*picture.get_pixel(300, 200), RED);
    assert_eq!(*picture.get_pixel(250, 150), RED);
    assert_eq!(*picture.get_pixel(349, 249), RED);
    assert_eq!(*picture.get_pixel(249, 200), WHITE);
    assert_eq!(*picture.get_pixel(350, 200), WHITE);
    assert_eq!(*picture.get_pixel(300, 149), WHITE);
    assert_eq!(*picture.get_pixel(300, 250), WHITE);
    assert_eq!(*picture.get_pixel(0, 0), WHITE);
    assert_eq!(*picture.get_pixel(599, 399), WHITE);
    assert!(!says_that_the_export_failed(&runner));
    assert_eq!(file_names(&dir), ["red.png", "sample.png", "settings.json"]);
}

// 「PDFで書き出す」で場所を選ぶと、その場所に、1ページのPDFのファイルが書かれる。ページの大きさは、台紙のピクセル数を144dpiでptにした値である。ドロップした画像は、元のピクセル数のまま入る。画面には、何も表示されず、フォルダーに、ほかのファイルは残らない。
#[test]
fn chosen_place_of_a_pdf_export_gets_a_pdf_of_one_page() {
    let dir = TempDir::new().unwrap();
    let dialog = FakeDialog::exporting(dir.path().join("sample.PDF"));
    let mut runner = show_sheet_with_dialogs(dir.path(), WINDOW, (600, 400), 1., dialog.dialogs());
    drop_at_the_center(&mut runner, dir.path(), "red.png", 100, RED);

    press_export_as(&mut runner, EXPORT_PDF);

    let bytes = std::fs::read(dir.path().join("sample.PDF")).expect("missing the exported PDF");
    let pdf = String::from_utf8_lossy(&bytes);
    assert!(pdf.starts_with("%PDF-"));
    assert_eq!(pdf.matches("/Type /Page\n").count(), 1);
    assert!(pdf.contains("/MediaBox [0 0 300 200]"), "{pdf}");
    assert!(pdf.contains("/Width 100\n") && pdf.contains("/Height 100\n"));
    assert!(!says_that_the_export_failed(&runner));
    assert_eq!(file_names(&dir), ["red.png", "sample.PDF", "settings.json"]);
}

// 書き出すファイルの種類は、選んだメニューの項目で決まり、場所の拡張子では決まらない。「PDFで書き出す」で`sample.png`を選ぶと、`sample.png.pdf`にPDFが書かれる。「PNGで書き出す」で`sample.pdf`を選ぶと、`sample.pdf.png`にPNGが書かれる。
#[test]
fn kind_of_the_exported_file_follows_the_menu_and_not_the_extension() {
    let dir = TempDir::new().unwrap();
    let dialog = FakeDialog::exporting(dir.path().join("sample.png"));
    let mut runner = show(&dir, &dialog);

    press_export_as(&mut runner, EXPORT_PDF);
    dialog.export(Some(dir.path().join("sample.pdf")));
    press_export(&mut runner);

    let pdf = std::fs::read(dir.path().join("sample.png.pdf")).expect("missing the PDF");
    assert!(pdf.starts_with(b"%PDF-"));
    let png = image::open(dir.path().join("sample.pdf.png")).expect("missing the PNG");
    assert_eq!((png.width(), png.height()), (600, 400));
    assert_eq!(
        file_names(&dir),
        ["sample.pdf.png", "sample.png.pdf", "settings.json"]
    );
}

// 台紙が縮めて表示されていても、PNGの大きさは、台紙のピクセル数と同じである。画像も、縮まずに、元の大きさで描かれる。
#[test]
fn png_of_a_sheet_shown_shrunk_has_the_size_of_the_sheet() {
    let dir = TempDir::new().unwrap();
    let mut runner = show_exporting(&dir, (1192, 1684), 1.);
    assert!(sheet_area(&runner).width < 1192.);
    drop_at_the_center(&mut runner, dir.path(), "red.png", 100, RED);

    let picture = export(&mut runner, &dir);

    assert_eq!(picture.dimensions(), (1192, 1684));
    assert_eq!(*picture.get_pixel(546, 792), RED);
    assert_eq!(*picture.get_pixel(645, 891), RED);
    assert_eq!(*picture.get_pixel(545, 792), WHITE);
    assert_eq!(*picture.get_pixel(646, 891), WHITE);
    assert_eq!(*picture.get_pixel(546, 791), WHITE);
    assert_eq!(*picture.get_pixel(645, 892), WHITE);
}

// 画面の表示のスケールが2倍でも、PNGの大きさは、台紙のピクセル数と同じである。画像も、元の大きさで描かれる。
#[test]
fn png_does_not_depend_on_the_scale_of_the_display() {
    let dir = TempDir::new().unwrap();
    let mut runner = show_exporting(&dir, (600, 400), 2.);
    drop_at_the_center(&mut runner, dir.path(), "red.png", 100, RED);

    let picture = export(&mut runner, &dir);

    assert_eq!(picture.dimensions(), (600, 400));
    assert_eq!(*picture.get_pixel(250, 150), RED);
    assert_eq!(*picture.get_pixel(349, 249), RED);
    assert_eq!(*picture.get_pixel(249, 150), WHITE);
    assert_eq!(*picture.get_pixel(350, 249), WHITE);
}

// オブジェクトは、重ね順のとおりに描かれる。後からドロップした小さい画像は、前の画像の上に描かれ、その下の画像は隠れる。小さい画像の外では、前の画像が見える。
#[test]
fn objects_are_drawn_in_the_stacking_order() {
    let dir = TempDir::new().unwrap();
    let mut runner = show_exporting(&dir, (600, 400), 1.);
    drop_at_the_center(&mut runner, dir.path(), "red.png", 100, RED);
    drop_at_the_center(&mut runner, dir.path(), "green.png", 40, GREEN);

    let picture = export(&mut runner, &dir);

    assert_eq!(*picture.get_pixel(300, 200), GREEN);
    assert_eq!(*picture.get_pixel(280, 180), GREEN);
    assert_eq!(*picture.get_pixel(279, 180), RED);
    assert_eq!(*picture.get_pixel(320, 219), RED);
    assert_eq!(*picture.get_pixel(249, 200), WHITE);
}

// 台紙の外にはみ出した部分は、切られる。台紙の隅にドロップした画像は、PNGの大きさが台紙のピクセル数と同じまま、台紙の中の部分だけが画像の色である。
#[test]
fn part_of_an_object_outside_the_sheet_is_cut() {
    let dir = TempDir::new().unwrap();
    let mut runner = show_exporting(&dir, (60, 40), 1.);
    let file = plain_png(dir.path(), "red.png", 40, [255, 0, 0]);
    let sheet = sheet_area(&runner);
    drop_files(&mut runner, &[file], (sheet.left + 1., sheet.top + 1.));

    let picture = export(&mut runner, &dir);

    assert_eq!(picture.dimensions(), (60, 40));
    for (x, y) in [(0, 0), (10, 10)] {
        assert_eq!(*picture.get_pixel(x, y), RED, "({x}, {y})");
    }
    for (x, y) in [(30, 30), (59, 39)] {
        assert_eq!(*picture.get_pixel(x, y), WHITE, "({x}, {y})");
    }
}

// 選択の枠は、PNGに描かれない。画面では、選択されている画像の周りに枠がある。PNGでは、画像のすぐ外は、台紙の白である。
#[test]
fn selection_frame_is_not_drawn() {
    let dir = TempDir::new().unwrap();
    let mut runner = show_exporting(&dir, (600, 400), 1.);
    drop_at_the_center(&mut runner, dir.path(), "red.png", 100, RED);
    assert_eq!(frame_areas(&runner).len(), 1);

    let picture = export(&mut runner, &dir);

    for (x, y) in [
        (249, 200),
        (248, 200),
        (350, 200),
        (351, 200),
        (300, 149),
        (300, 251),
    ] {
        assert_eq!(*picture.get_pixel(x, y), WHITE, "({x}, {y})");
    }
}

// テキストオブジェクトの文字は、PNGに描かれる。文字は、テキストオブジェクトの枠の中にあり、枠の外は、台紙の白である。
#[test]
fn characters_of_a_text_object_are_drawn() {
    let dir = TempDir::new().unwrap();
    let mut runner = show_exporting(&dir, (600, 400), 1.);
    press_add_text(&mut runner);
    type_characters(&mut runner, "sample");

    let picture = export(&mut runner, &dir);

    let dark = dark_pixels(&picture);
    assert!(!dark.is_empty());
    for (x, y) in dark {
        assert!(
            (100..500).contains(&x) && (150..250).contains(&y),
            "({x}, {y})"
        );
    }
}

// 長い文字は、PNGでも、テキストオブジェクトの幅で折り返される。文字は、枠の右の端を越えず、2行目より下にも描かれる。
#[test]
fn long_characters_wrap_at_the_width_of_the_text_object() {
    let dir = TempDir::new().unwrap();
    let mut runner = show_exporting(&dir, (600, 400), 1.);
    press_add_text(&mut runner);
    type_characters(&mut runner, &"sample ".repeat(12));

    let picture = export(&mut runner, &dir);

    let dark = dark_pixels(&picture);
    assert!(dark.iter().all(|(x, _)| (100..500).contains(x)));
    assert!(dark.iter().any(|(_, y)| *y >= 200));
}

// テキストオブジェクトの枠の高さを超えた文字も、PNGに描かれる。枠は、台紙の上から150pxから250pxまでである。折り返して枠の下の辺を越えた行の文字が、250pxより下に描かれる。
#[test]
fn characters_beyond_the_height_of_the_text_object_are_drawn() {
    let dir = TempDir::new().unwrap();
    let mut runner = show_exporting(&dir, (600, 400), 1.);
    press_add_text(&mut runner);
    type_characters(&mut runner, &"sample ".repeat(30));

    let picture = export(&mut runner, &dir);

    let dark = dark_pixels(&picture);
    assert!(dark.iter().any(|(_, y)| (150..250).contains(y)));
    assert!(dark.iter().any(|(_, y)| *y >= 260));
    assert!(dark.iter().all(|(x, _)| (100..500).contains(x)));
}

// 日本語の文字も、PNGに描かれる。文字は、テキストオブジェクトの枠の中にあり、枠の外は、台紙の白である。
#[test]
fn japanese_characters_of_a_text_object_are_drawn() {
    let dir = TempDir::new().unwrap();
    let mut runner = show_exporting(&dir, (600, 400), 1.);
    press_add_text(&mut runner);
    type_characters(&mut runner, "日本語の文字");

    let picture = export(&mut runner, &dir);

    let dark = dark_pixels(&picture);
    assert!(!dark.is_empty());
    for (x, y) in dark {
        assert!(
            (100..500).contains(&x) && (150..250).contains(&y),
            "({x}, {y})"
        );
    }
}

// 機械にないフォントのテキストオブジェクトは、PNGでも、既定のフォントと同じに描かれる。
#[test]
fn font_missing_from_the_computer_is_drawn_in_the_default_font() {
    let dir = TempDir::new().unwrap();
    let mut runner = show_exporting(&dir, (600, 400), 1.);
    press_add_text(&mut runner);
    type_characters(&mut runner, "sample");
    let in_the_default_font = export(&mut runner, &dir);

    choose(&mut runner, "Sample Serif");
    let in_the_missing_font = export(&mut runner, &dir);

    assert!(!dark_pixels(&in_the_default_font).is_empty());
    assert_eq!(in_the_missing_font, in_the_default_font);
}

// カーソルと、変換中の文字は、PNGに描かれない。文字のないテキストオブジェクトを選択して、変換中の文字を入れても、PNGは、全体が台紙の白である。
#[test]
fn caret_and_composing_characters_are_not_drawn() {
    let dir = TempDir::new().unwrap();
    let mut runner = show_exporting(&dir, (600, 400), 1.);
    press_add_text(&mut runner);
    compose(&mut runner, "あ");

    let picture = export(&mut runner, &dir);

    assert!(picture.pixels().all(|pixel| *pixel == WHITE));
}

// PNGのファイルを書けなかったときは、ツールバーのすぐ下に「書き出せませんでした。」と表示される。フォルダーのない場所を選んで確かめる。押す前は、表示されない。表示は台紙より上にあり、ツールバーの高さも台紙の位置も変わらない。
#[test]
fn failed_export_is_told_below_the_toolbar() {
    let dir = TempDir::new().unwrap();
    let dialog = FakeDialog::exporting(dir.path().join("missing").join("sample.png"));
    let mut runner = show(&dir, &dialog);
    let toolbar = toolbar_area(&runner);
    let sheet = sheet_area(&runner);
    assert!(!says_that_the_export_failed(&runner));

    press_export(&mut runner);

    let message = area(&runner, EXPORT_FAILED);
    assert!(message.top >= toolbar.bottom(), "{message:?} {toolbar:?}");
    assert!(message.bottom() <= sheet.top, "{message:?} {sheet:?}");
    assert_eq!(toolbar_area(&runner), toolbar);
    assert_eq!(sheet_area(&runner), sheet);
    assert!(!says_that_the_save_failed(&runner));
}

// 「書き出せませんでした。」の表示は、描き手の次の操作で消える。「テキストを追加」を押して確かめる。
#[test]
fn export_failure_message_goes_away_at_the_next_operation() {
    let dir = TempDir::new().unwrap();
    let dialog = FakeDialog::exporting(dir.path().join("missing").join("sample.png"));
    let mut runner = show(&dir, &dialog);
    press_export(&mut runner);
    assert!(says_that_the_export_failed(&runner));

    press_add_text(&mut runner);

    assert!(!says_that_the_export_failed(&runner));
}

// 失敗の後で、書ける場所を選んで書き出すと、「書き出せませんでした。」の表示は消え、ファイルが書かれる。
#[test]
fn export_after_a_failed_export_clears_the_message() {
    let dir = TempDir::new().unwrap();
    let dialog = FakeDialog::exporting(dir.path().join("missing").join("sample.png"));
    let mut runner = show(&dir, &dialog);
    press_export(&mut runner);
    assert!(says_that_the_export_failed(&runner));
    let path = dir.path().join("sample.png");
    dialog.export(Some(path.clone()));

    press_export(&mut runner);

    assert!(!says_that_the_export_failed(&runner));
    assert!(path.exists());
}

fn animated_gif(dir: &Path, name: &str) -> std::path::PathBuf {
    let path = dir.join(name);
    let mut bytes = Vec::new();
    {
        let mut encoder = image::codecs::gif::GifEncoder::new(&mut bytes);
        let frames = [RED, Rgba([0, 0, 255, 255])].map(|color| {
            image::Frame::from_parts(
                RgbaImage::from_pixel(100, 100, color),
                0,
                0,
                image::Delay::from_numer_denom_ms(100, 1),
            )
        });
        encoder.encode_frames(frames).unwrap();
    }
    std::fs::write(&path, bytes).unwrap();
    path
}

// 動くGIFを置いて書き出すと、PNGには、1枚目の絵が描かれる。1枚目は赤く、2枚目は青い。
#[test]
fn animated_gif_is_exported_as_its_first_frame() {
    let dir = TempDir::new().unwrap();
    let mut runner = show_exporting(&dir, (600, 400), 1.);
    let file = animated_gif(dir.path(), "animated.gif");
    drop_files(&mut runner, &[file], OUTSIDE_THE_SHEET);

    let picture = export(&mut runner, &dir);

    let [red, green, blue, _] = picture.get_pixel(300, 200).0;
    assert!(
        red > 200 && green < 50 && blue < 50,
        "{:?}",
        (red, green, blue)
    );
}
