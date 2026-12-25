use tempfile::TempDir;

use freya_testing::prelude::*;

use super::deselecting::button;
use super::drawing_options::{options_dialog, with_drawing};
use super::drawing_resizing::show_drawing_of_a_missing_plugin;
use super::format_dialog::close_dialog;
use super::object_opacity::{BACK, Color, Kind, LOWER, UPPER, file_with_look, opened};
use super::saving::FakeDialog;
use super::selection::{click_item, frame_areas};
use super::sheet_view::{Area, assert_near, label_area, painted_color, sheet_area, show_sheet};
use super::text::{click, items};
use super::typing::{shown_texts, type_characters};

const DUPLICATE: &str = "複製";
const OPTIONS: &str = "オプション";
const MISSING: &str = "プラグインが見つかりません";
const OFFSET: f32 = 16.;

fn press_duplicate(runner: &mut TestingRunner) {
    click(runner, button(runner, DUPLICATE).area.center());
    runner.sync_and_update();
}

fn opened_with(dir: &TempDir, kind: Kind) -> TestingRunner {
    opened(
        dir,
        file_with_look(dir.path(), kind, r#""opacity": 100"#),
        &FakeDialog::default(),
    )
}

fn scale(runner: &TestingRunner) -> f32 {
    sheet_area(runner).width / 600.
}

fn color_at(runner: &mut TestingRunner, (x, y): (f32, f32)) -> Color {
    let sheet = sheet_area(runner);
    let scale = scale(runner);
    painted_color(runner, (sheet.left + x * scale, sheet.top + y * scale))
}

fn assert_moved_by(after: Area, before: Area, by: f32) {
    assert_near(after.left - before.left, by);
    assert_near(after.top - before.top, by);
    assert_near(after.width, before.width);
    assert_near(after.height, before.height);
}

fn names(runner: &TestingRunner) -> Vec<(String, bool)> {
    items(runner)
        .into_iter()
        .map(|item| (item.name, item.is_selected))
        .collect()
}

// 「複製」は、オブジェクトを選択している間だけ押せる。何も選択していないときは、押せない形で表示される。
#[test]
fn duplicate_button_is_enabled_only_while_an_object_is_selected() {
    let dir = TempDir::new().unwrap();
    let mut runner = opened_with(&dir, Kind::Image);
    assert!(!button(&runner, DUPLICATE).is_enabled);

    click_item(&mut runner, 1);

    assert!(button(&runner, DUPLICATE).is_enabled);
}

// 画像を選択して「複製」を押すと、パネルの元の項目のすぐ上に、同じ名前の項目が増え、選択される。台紙では、複製は、元から右と下に16pxずれた所に、元の上で、元の上にあったオブジェクトの下に描かれる。
#[test]
fn duplicate_of_an_image_is_drawn_above_it_and_below_the_object_above_it() {
    let dir = TempDir::new().unwrap();
    let mut runner = opened_with(&dir, Kind::Image);
    click_item(&mut runner, 1);
    let original = frame_areas(&runner)[0];
    assert_eq!(color_at(&mut runner, (305., 360.)), BACK);

    press_duplicate(&mut runner);

    assert_eq!(
        names(&runner),
        [
            ("upper.png".to_owned(), false),
            ("lower.png".to_owned(), true),
            ("lower.png".to_owned(), false),
        ]
    );
    let frames = frame_areas(&runner);
    assert_eq!(frames.len(), 1);
    assert_moved_by(frames[0], original, OFFSET * scale(&runner));
    assert_eq!(color_at(&mut runner, (305., 360.)), LOWER);
    assert_eq!(color_at(&mut runner, (200., 200.)), UPPER);
}

// 続けて「複製」を押すと、選択されている複製が、さらに複製される。2つ目の複製は、1つ目の複製から、さらに16pxずれて、その上に入り、選択される。
#[test]
fn pressing_duplicate_twice_duplicates_the_duplicate() {
    let dir = TempDir::new().unwrap();
    let mut runner = opened_with(&dir, Kind::Image);
    click_item(&mut runner, 1);
    let original = frame_areas(&runner)[0];

    press_duplicate(&mut runner);
    press_duplicate(&mut runner);

    let selected: Vec<bool> = items(&runner).iter().map(|item| item.is_selected).collect();
    assert_eq!(selected, [false, true, false, false]);
    assert_moved_by(
        frame_areas(&runner)[0],
        original,
        2. * OFFSET * scale(&runner),
    );
}

// テキストオブジェクトを選択して「複製」を押すと、同じ文字の複製が選択され、編集できる。打った文字は、カーソルのある複製にだけ入り、元は変わらない。
#[test]
fn duplicate_of_a_text_is_selected_for_editing() {
    let dir = TempDir::new().unwrap();
    let mut runner = opened_with(&dir, Kind::Text);
    click_item(&mut runner, 0);
    let original = frame_areas(&runner)[0];

    press_duplicate(&mut runner);
    type_characters(&mut runner, "X");

    assert_eq!(items(&runner).len(), 3);
    assert!(items(&runner)[0].is_selected);
    assert_moved_by(frame_areas(&runner)[0], original, OFFSET * scale(&runner));
    let mut texts: Vec<(String, bool)> = shown_texts(&runner)
        .into_iter()
        .map(|text| (text.characters, text.cursor.is_some()))
        .collect();
    texts.sort();
    assert_eq!(
        texts,
        [("HHHH".to_owned(), false), ("HHHHX".to_owned(), true)]
    );
}

// 描画オブジェクトを選択して「複製」を押すと、複製が選択され、「描画オプション」のダイアログは出たままである。
#[test]
fn duplicate_of_a_drawing_is_selected_with_its_options() {
    let dir = TempDir::new().unwrap();
    let mut runner = with_drawing(&dir);
    assert!(options_dialog(&runner).is_some());
    let original = frame_areas(&runner)[0];

    press_duplicate(&mut runner);

    let selected: Vec<bool> = items(&runner).iter().map(|item| item.is_selected).collect();
    assert_eq!(selected, [true, false]);
    assert_moved_by(frame_areas(&runner)[0], original, OFFSET * scale(&runner));
    assert!(options_dialog(&runner).is_some());
}

// 「描画オプション」のダイアログを「×」で閉じてから描画オブジェクトを複製すると、複製が選択されるが、ダイアログは出ない。いちばん上の「オプション」は、押せる形である。
#[test]
fn duplicating_a_drawing_keeps_the_closed_options_dialog_closed() {
    let dir = TempDir::new().unwrap();
    let mut runner = with_drawing(&dir);
    close_dialog(&mut runner);

    press_duplicate(&mut runner);

    let selected: Vec<bool> = items(&runner).iter().map(|item| item.is_selected).collect();
    assert_eq!(selected, [true, false]);
    assert!(options_dialog(&runner).is_none());
    assert!(button(&runner, OPTIONS).is_enabled);
}

// プラグインが見つからない描画オブジェクトも、複製できる。複製が選択され、パネルは、プラグインが見つからないことを示す。
#[test]
fn drawing_of_a_missing_plugin_is_duplicated() {
    let dir = TempDir::new().unwrap();
    let mut runner = show_drawing_of_a_missing_plugin(&dir);

    press_duplicate(&mut runner);

    let selected: Vec<bool> = items(&runner).iter().map(|item| item.is_selected).collect();
    assert_eq!(selected, [true, false]);
    assert!(label_area(&runner, |text| text == MISSING).is_some());
}

// 最小の窓でも、パネルのいちばん上の行の「複製」は、「選択解除」と同じ大きさで、同じ高さに並ぶ。
#[test]
fn duplicate_button_fits_the_top_row_of_the_smallest_window() {
    let dir = TempDir::new().unwrap();

    let runner = show_sheet(dir.path(), sss_zine_ui::MIN_WINDOW_SIZE, (600, 400));

    let duplicate = button(&runner, DUPLICATE).area;
    let deselect = button(&runner, "選択解除").area;
    assert_near(duplicate.width, deselect.width);
    assert_near(duplicate.height, deselect.height);
    assert_near(duplicate.top, deselect.top);
}
