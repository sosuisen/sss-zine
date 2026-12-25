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

fn show_sheet_with_kept_positions(
    dir: &TempDir,
    format: (f32, f32),
    drawing: (f32, f32),
) -> TestingRunner {
    std::fs::write(
        dir.path().join("settings.json"),
        format!(
            r#"{{"sheet_width": 600, "sheet_height": 400,
                "format_dialog_left": {}, "format_dialog_top": {},
                "drawing_options_dialog_left": {}, "drawing_options_dialog_top": {}}}"#,
            format.0, format.1, drawing.0, drawing.1
        ),
    )
    .unwrap();
    put(dir.path(), "star.wasm", PROBE);
    let mut runner = start_new_sheet(dir.path(), WINDOW, 1., cancelled_dialogs());
    press_label(&mut runner, CREATE);
    runner
}

// 「文字の書式」のダイアログのタイトルバーをドラッグしている間は、場所は設定のファイルに書かれない。マウスのボタンを離すと、ダイアログの場所が書かれる。「描画オプション」の場所は、書かれない。
#[test]
fn only_the_format_dialog_is_written_to_the_settings_and_only_after_the_release() {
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
fn only_the_released_drawing_options_dialog_is_written_to_the_settings() {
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
    let mut runner = show_sheet_with_kept_positions(&dir, (200., 150.), (40., 300.));

    add_sample_text(&mut runner);
    let format = dialog_area(&runner);
    add_drawing(&mut runner);
    let drawing = options_dialog(&runner).unwrap();

    assert_eq!((format.left, format.top), (200., 150.));
    assert_eq!((drawing.left, drawing.top), (40., 300.));
}

// 覚えた場所がウィンドウの外になるときは、ダイアログは、左右の端とタイトルバーがウィンドウの中に収まる場所に出る。設定のファイルの場所は、覚えたまま残る。
#[test]
fn dialog_kept_outside_the_window_is_shown_inside_it_and_stays_kept() {
    let dir = TempDir::new().unwrap();
    let mut runner = show_sheet_with_kept_positions(&dir, (3000., 2000.), (3000., 2000.));

    add_sample_text(&mut runner);
    assert_inside_the_window(&runner, dialog_area(&runner), TITLE);
    add_drawing(&mut runner);
    assert_inside_the_window(&runner, options_dialog(&runner).unwrap(), DRAWING_TITLE);

    let kept = DialogPosition::new(3000., 2000.).unwrap();
    for dialog in [FloatingDialog::Format, FloatingDialog::DrawingOptions] {
        assert_eq!(kept_position(dir.path(), dialog), Some(kept));
    }
}

fn assert_inside_the_window(runner: &TestingRunner, dialog: Area, title: &str) {
    let title = label_area(runner, |text| text == title).expect("missing the title bar");
    assert!(
        dialog.left >= 0. && dialog.right() <= WINDOW.0,
        "{dialog:?}"
    );
    assert!(title.top >= 0. && title.bottom() <= WINDOW.1, "{title:?}");
}

// タイトルバーをドラッグしている間に、右のボタンを離しても、場所は設定のファイルに書かれない。
#[test]
fn releasing_the_right_button_during_a_drag_writes_nothing() {
    let dir = TempDir::new().unwrap();
    let mut runner = show_sheet(dir.path(), WINDOW, (600, 400));
    add_sample_text(&mut runner);
    drag_title(&mut runner, TITLE, (-60., 40.), false);
    let title = label_area(&runner, |text| text == TITLE).unwrap();
    let (x, y) = title.center();

    runner.send_event(PlatformEvent::Mouse {
        name: MouseEventName::MouseUp,
        cursor: (f64::from(x), f64::from(y)).into(),
        button: Some(MouseButton::Right),
    });
    runner.sync_and_update();
    runner.poll_n(std::time::Duration::from_millis(20), 5);

    assert_eq!(kept_position(dir.path(), FloatingDialog::Format), None);
}
