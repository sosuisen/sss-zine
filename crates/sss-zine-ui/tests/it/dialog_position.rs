use std::path::Path;

use freya_testing::prelude::*;
use sss_zine_core::{DialogPosition, FloatingDialog, Model};
use sss_zine_infra::Infra;
use tempfile::TempDir;

use super::drawing_menu::{PROBE, PROBE_NAME, open_menu, press, put};
use super::drawing_options::options_dialog;
use super::format_dialog::{TITLE, drag};
use super::format_spacing::dialog_area;
use super::sheet_view::{
    Area, cancelled_dialogs, label_area, press_label, show_sheet, start_new_sheet,
};
use super::text::add_sample_text;
use super::waiting::wait_until;

const WINDOW: (f32, f32) = (1024., 768.);
const DRAWING_TITLE: &str = "描画オプション";
const CREATE: &str = "作成";

fn kept_position(settings_dir: &Path, dialog: FloatingDialog) -> Option<DialogPosition> {
    Model::new(Infra::new(settings_dir).read_settings().as_deref()).dialog_position(dialog)
}

fn position_of(area: Area) -> DialogPosition {
    DialogPosition::new(area.left, area.top).unwrap()
}

fn add_drawing(runner: &mut TestingRunner) {
    open_menu(runner);
    press(runner, PROBE_NAME);
}

fn drag_title(runner: &mut TestingRunner, title: &str, by: (f32, f32), up: bool) {
    let title = label_area(runner, |text| text == title).expect("missing the title bar");
    drag(runner, title.center(), by, up);
}

fn show_sheet_with_kept_positions(dir: &TempDir) -> TestingRunner {
    std::fs::write(
        dir.path().join("settings.json"),
        r#"{"sheet_width": 600, "sheet_height": 400,
            "format_dialog_left": 200, "format_dialog_top": 150,
            "drawing_options_dialog_left": 40, "drawing_options_dialog_top": 300}"#,
    )
    .unwrap();
    put(dir.path(), "star.wasm", PROBE);
    let mut runner = start_new_sheet(dir.path(), WINDOW, 1., cancelled_dialogs());
    press_label(&mut runner, CREATE);
    runner
}

// 「文字の書式」のダイアログのタイトルバーをドラッグしている間は、場所は設定のファイルに書かれない。マウスのボタンを離すと、ダイアログの場所が書かれる。「描画オプション」の場所は、書かれない。
#[test]
fn released_format_dialog_is_written_to_the_settings() {
    let dir = TempDir::new().unwrap();
    let mut runner = show_sheet(dir.path(), WINDOW, (600, 400));
    add_sample_text(&mut runner);

    drag_title(&mut runner, TITLE, (-60., 40.), false);
    runner.poll_n(std::time::Duration::from_millis(20), 5);
    assert_eq!(kept_position(dir.path(), FloatingDialog::Format), None);
    drag_title(&mut runner, TITLE, (-30., 20.), true);

    let released = position_of(dialog_area(&runner));
    wait_until(&mut runner, "the place of the format dialog", |_| {
        kept_position(dir.path(), FloatingDialog::Format) == Some(released)
    });
    assert_eq!(
        kept_position(dir.path(), FloatingDialog::DrawingOptions),
        None
    );
}

// 「描画オプション」のダイアログのタイトルバーをドラッグしてマウスのボタンを離すと、ダイアログの場所が設定のファイルに書かれる。「文字の書式」の場所は、書かれない。
#[test]
fn released_drawing_options_dialog_is_written_to_the_settings() {
    let dir = TempDir::new().unwrap();
    put(dir.path(), "star.wasm", PROBE);
    let mut runner = show_sheet(dir.path(), WINDOW, (600, 400));
    add_drawing(&mut runner);

    drag_title(&mut runner, DRAWING_TITLE, (-60., 40.), true);

    let released = position_of(options_dialog(&runner).unwrap());
    wait_until(&mut runner, "the place of the options dialog", |_| {
        kept_position(dir.path(), FloatingDialog::DrawingOptions) == Some(released)
    });
    assert_eq!(kept_position(dir.path(), FloatingDialog::Format), None);
}

// 設定のファイルにダイアログの場所があると、起動のあとに初めて出る「文字の書式」と「描画オプション」のダイアログは、それぞれの覚えた場所に出る。
#[test]
fn dialogs_are_first_shown_at_the_places_kept_in_the_settings() {
    let dir = TempDir::new().unwrap();
    let mut runner = show_sheet_with_kept_positions(&dir);

    add_sample_text(&mut runner);
    let format = dialog_area(&runner);
    add_drawing(&mut runner);
    let drawing = options_dialog(&runner).unwrap();

    assert_eq!((format.left, format.top), (200., 150.));
    assert_eq!((drawing.left, drawing.top), (40., 300.));
}
