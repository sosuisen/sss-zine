use std::{cell::Cell, rc::Rc};

use accesskit::Toggled;
use color_picker::EyedropperCursor;
use freya::prelude::*;
use freya_testing::prelude::*;
use sss_zine_ui::sheet_reads;
use tempfile::TempDir;

use super::color_history::{focused_name, saved_history};
use super::color_panel::{button_area, panel_area};
use super::drawing_menu::{PROBE, PROBE_NAME, open_menu, press, put};
use super::format_dialog::{
    drag, is_dialog_shown, open_size_dialog, press_choice, press_escape, show_with_text,
};
use super::format_shadow::input;
use super::saving::FakeDialog;
use super::selection::frame_areas;
use super::sheet_size_dialog::{color_code_field, group_area};
use super::sheet_view::{
    Area, area_of, cancelled_dialogs, drop_files, image_areas, label_area, painted_color,
    plain_png, sheet_area, show_sheet_with_dialogs, show_sheet_with_eyedropper_cursor,
    start_new_sheet, toolbar_area, wait_for_color,
};
use super::text::{add_sample_text, click, labelled_areas};
use super::waiting::{click_into_field, settle, wait_until};
use super::zooming::{press_with_shortcut_key, release_shortcut_key};

const EYEDROPPER: &str = "スポイト";
const HEX: &str = "HEX";
const TEXT_COLOR: &str = "文字の色";
const TEXT_COLOR_CODE: &str = "文字の色のコード";
const HANDLE: &str = "ハンドル";
const FORMAT_TITLE: &str = "文字の書式";
const SHADOW: &str = "影";
const SHADOW_COLOR: &str = "影の色";
const SHADOW_COLOR_CODE: &str = "影の色のコード";
const DRAWING_COLOR: &str = "Fill";
const BACKGROUND_PICKER: &str = "背景色の選択";
const SETTINGS: &str = "設定";
const SETTINGS_TITLE: &str = "台紙の設定";
const RED: [u8; 3] = [255, 0, 0];
const BLACK: [u8; 3] = [0, 0, 0];
const FRAME_COLOR: [u8; 3] = [0, 120, 255];
const WINDOW: (f32, f32) = (1024., 768.);
const INSET: f32 = 3.;

struct Toggle {
    area: Area,
    is_on: bool,
    is_disabled: bool,
}

fn eyedropper(runner: &TestingRunner) -> Option<Toggle> {
    runner.find(|node, element| {
        let accessibility = element.accessibility();
        (accessibility.builder.role() == AccessibilityRole::Button
            && accessibility.builder.label() == Some(EYEDROPPER))
        .then(|| Toggle {
            area: area_of(&node),
            is_on: accessibility.builder.toggled() == Some(Toggled::True),
            is_disabled: accessibility.builder.is_disabled(),
        })
    })
}

fn shown_eyedropper(runner: &TestingRunner) -> Toggle {
    eyedropper(runner).expect("missing the eyedropper button")
}

fn press_eyedropper(runner: &mut TestingRunner) {
    let button = shown_eyedropper(runner).area;
    click(runner, button.center());
}

fn show_with_a_red_image_and_a_text(dir: &TempDir) -> (TestingRunner, (f32, f32)) {
    show_with_a_red_image_and_a_text_at(dir, 1.)
}

fn show_with_a_red_image_and_a_text_at(
    dir: &TempDir,
    display_scale: f64,
) -> (TestingRunner, (f32, f32)) {
    let (mut runner, at) = show_with_a_red_image_at(dir, display_scale);
    add_sample_text(&mut runner);
    (runner, at)
}

fn show_with_a_red_image_at(dir: &TempDir, display_scale: f64) -> (TestingRunner, (f32, f32)) {
    let scale = display_scale as f32;
    let window = (WINDOW.0 * scale, WINDOW.1 * scale);
    let mut runner = show_sheet_with_dialogs(
        dir.path(),
        window,
        (600, 400),
        display_scale,
        cancelled_dialogs(),
    );
    let sheet = sheet_area(&runner);
    let at = (sheet.left + 60. * scale, sheet.bottom() - 60. * scale);
    let file = plain_png(dir.path(), "sample.png", 80, RED);
    drop_files(&mut runner, &[file], at);
    wait_for_color(&mut runner, at, RED);
    (runner, at)
}

fn open_background_panel(runner: &mut TestingRunner) {
    let picker = group_area(runner, BACKGROUND_PICKER).expect("missing the background picker");
    click(runner, picker.center());
}

fn start_picking_the_background(dir: &TempDir) -> (TestingRunner, (f32, f32)) {
    let (mut runner, red) = show_with_a_red_image_at(dir, 1.);
    pick_the_background(&mut runner, red);
    (runner, red)
}

fn pick_the_background(runner: &mut TestingRunner, red: (f32, f32)) {
    let settings = label_area(runner, |text| text == SETTINGS).expect("missing the button");
    click(runner, settings.center());
    open_background_panel(runner);
    assert_ne!(painted_color(runner, red), RED);
    press_eyedropper_and_paint(runner);
}

fn is_settings_shown(runner: &TestingRunner) -> bool {
    label_area(runner, |text| text == SETTINGS_TITLE).is_some()
}

fn dialog_areas(runner: &TestingRunner) -> Vec<Area> {
    runner.find_many(|node, element| {
        (element.accessibility().builder.role() == AccessibilityRole::Dialog)
            .then(|| area_of(&node))
    })
}

fn assert_uncovered(runner: &TestingRunner, at: (f32, f32)) {
    let covers = dialog_areas(runner).into_iter().chain(panel_area(runner));
    for cover in covers {
        assert!(!cover.contains(at), "{at:?} is under {cover:?}");
    }
}

fn press_eyedropper_and_paint(runner: &mut TestingRunner) {
    press_eyedropper(runner);
    runner.render_to_surface();
}

fn pick_at(runner: &mut TestingRunner, at: (f32, f32)) {
    press_eyedropper_and_paint(runner);
    assert_uncovered(runner, at);
    click(runner, at);
}

fn picks_around_the_corner_of_the_image(runner: &mut TestingRunner) -> [String; 2] {
    open_panel(runner, TEXT_COLOR);
    let image = image_areas(runner)[0];
    [
        (image.left + INSET, image.top + INSET),
        (image.left - INSET, image.top + INSET),
    ]
    .map(|at| {
        pick_at(runner, at);
        input(runner, HEX).text
    })
}

fn handle_count(runner: &TestingRunner) -> usize {
    runner
        .find_many(|_, element| {
            element
                .accessibility()
                .builder
                .label()
                .filter(|label| label.ends_with(HANDLE))
                .map(|_| ())
        })
        .len()
}

fn move_to(runner: &mut TestingRunner, at: (f32, f32)) {
    runner.move_cursor((f64::from(at.0), f64::from(at.1)));
    settle(runner);
}

fn press_with(runner: &mut TestingRunner, button: MouseButton, at: (f32, f32)) {
    for name in [MouseEventName::MouseDown, MouseEventName::MouseUp] {
        runner.send_event(PlatformEvent::Mouse {
            name,
            cursor: (f64::from(at.0), f64::from(at.1)).into(),
            button: Some(button),
        });
    }
    settle(runner);
}

fn start_picking_the_text_color(dir: &TempDir) -> (TestingRunner, (f32, f32)) {
    let (mut runner, red) = show_with_a_red_image_and_a_text(dir);
    open_panel(&mut runner, TEXT_COLOR);
    press_eyedropper_and_paint(&mut runner);
    assert_uncovered(&runner, red);
    (runner, red)
}

fn assert_picking_ended_without_a_color(runner: &mut TestingRunner) {
    assert_eq!(frame_areas(runner).len(), 1);
    assert_eq!(input(runner, TEXT_COLOR_CODE).text, "#000000");
    let swatch = button_area(runner, TEXT_COLOR).center();
    assert_eq!(painted_color(runner, swatch), BLACK);
}

fn open_panel(runner: &mut TestingRunner, swatch: &str) {
    let swatch = button_area(runner, swatch);
    click(runner, swatch.center());
}

// 色を選ぶパネルのHEXの欄の右に、スポイトのボタンがある。ボタンは、HEXの欄と同じ行にあり、欄より高くなく、パネルの中に収まる。
#[test]
fn eyedropper_button_is_at_the_right_of_the_hex_field_in_the_same_row() {
    let dir = TempDir::new().unwrap();
    let mut runner = show_with_text(&dir, &FakeDialog::default());

    open_panel(&mut runner, TEXT_COLOR);

    let button = eyedropper(&runner)
        .expect("missing the eyedropper button")
        .area;
    let field = input(&runner, HEX).area;
    let panel = panel_area(&runner).expect("missing the panel");
    assert!(field.right() <= button.left, "{field:?} {button:?}");
    assert!(button.right() < panel.right(), "{button:?} {panel:?}");
    assert!((button.center().1 - field.center().1).abs() <= 1.);
    assert!(button.height <= field.height, "{button:?} {field:?}");
}

// 色を選ぶパネルは、書式のダイアログの文字の色から開いても、台紙の設定の背景色から開いても、同じ大きさである。書式のダイアログの小さい文字は、パネルの中には及ばず、HEXの欄の高さも同じである。
#[test]
fn panel_opened_from_the_format_dialog_is_as_large_as_the_one_of_the_background_color() {
    let dir = TempDir::new().unwrap();
    let (runner, _) = start_picking_the_background(&dir);
    let expected = (
        panel_area(&runner).expect("missing the panel"),
        input(&runner, HEX).area,
    );

    let dir = TempDir::new().unwrap();
    let mut runner = show_with_text(&dir, &FakeDialog::default());
    open_panel(&mut runner, TEXT_COLOR);

    let panel = panel_area(&runner).expect("missing the panel");
    let field = input(&runner, HEX).area;
    assert_eq!(
        (panel.width, panel.height),
        (expected.0.width, expected.0.height)
    );
    assert_eq!(field.height, expected.1.height);
}

// 文字の色のパネルでスポイトのボタンを押すと、ボタンは押された状態になる。そのあと台紙の上の赤い画像を押すと、文字の色は赤になり、HEXの欄と色のコードの欄は#ff0000になる。パネルは開いたままで、ボタンは押された状態でなくなる。
#[test]
fn pressing_the_sheet_with_the_eyedropper_takes_the_color_painted_there() {
    let dir = TempDir::new().unwrap();
    let (mut runner, red) = show_with_a_red_image_and_a_text(&dir);
    open_panel(&mut runner, TEXT_COLOR);
    assert!(!shown_eyedropper(&runner).is_on);

    press_eyedropper_and_paint(&mut runner);
    assert!(shown_eyedropper(&runner).is_on);
    assert_uncovered(&runner, red);
    click(&mut runner, red);

    assert_eq!(input(&runner, HEX).text, "#ff0000");
    assert_eq!(input(&runner, TEXT_COLOR_CODE).text, "#ff0000");
    assert!(panel_area(&runner).is_some());
    assert!(!shown_eyedropper(&runner).is_on);
}

// 表示の倍率が75%でも125%でも、押した点に描かれた色が取れる。赤い画像の左上の角の3px内側を押すと赤が、3px外側を押すと台紙の白が取れる。
#[test]
fn eyedropper_takes_the_color_at_the_pressed_point_at_other_zooms() {
    for key in ["-", "+"] {
        let dir = TempDir::new().unwrap();
        let (mut runner, _) = show_with_a_red_image_and_a_text(&dir);
        let width = sheet_area(&runner).width;
        press_with_shortcut_key(&mut runner, key);
        release_shortcut_key(&mut runner);
        assert_ne!(sheet_area(&runner).width, width);

        let picked = picks_around_the_corner_of_the_image(&mut runner);

        assert_eq!(picked, ["#ff0000", "#ffffff"], "zoomed with {key}");
    }
}

// 画面の倍率が1.25、1.5、2でも、押した点に描かれた色が取れる。赤い画像の左上の角の3px内側を押すと赤が、3px外側を押すと台紙の白が取れる。
#[test]
fn eyedropper_takes_the_color_at_the_pressed_point_at_other_display_scales() {
    for display_scale in [1.25, 1.5, 2.] {
        let dir = TempDir::new().unwrap();
        let (mut runner, _) = show_with_a_red_image_and_a_text_at(&dir, display_scale);

        let picked = picks_around_the_corner_of_the_image(&mut runner);

        assert_eq!(picked, ["#ff0000", "#ffffff"], "{display_scale}");
    }
}

// 色を取る間、選択の枠と、リサイズのハンドルと、回転のハンドルは描かれない。枠の線があった点を押すと、線の青ではなく、下の台紙の白が取れる。取り終えると、枠とハンドルは戻る。
#[test]
fn selection_frame_and_handles_are_hidden_while_the_eyedropper_picks() {
    let dir = TempDir::new().unwrap();
    let (mut runner, _) = show_with_a_red_image_and_a_text(&dir);
    open_panel(&mut runner, TEXT_COLOR);
    let frame = frame_areas(&runner)[0];
    let handles = handle_count(&runner);
    assert!(handles > 4, "{handles}");
    let on_the_line = (frame.left - 1., frame.center().1 + 10.);
    assert_eq!(painted_color(&mut runner, on_the_line), FRAME_COLOR);

    press_eyedropper_and_paint(&mut runner);

    assert_eq!(frame_areas(&runner), []);
    assert_eq!(handle_count(&runner), 0);
    assert_uncovered(&runner, on_the_line);
    click(&mut runner, on_the_line);
    assert_eq!(input(&runner, HEX).text, "#ffffff");
    assert_eq!(frame_areas(&runner), [frame]);
    assert_eq!(handle_count(&runner), handles);
}

// 色を取る間、カーソルは、台紙の上でも、選んだテキストの枠のすぐ外でも、十字である。取り終えると、十字でなくなる。
#[test]
fn cursor_is_a_crosshair_while_the_eyedropper_picks() {
    let dir = TempDir::new().unwrap();
    let (mut runner, red) = show_with_a_red_image_and_a_text(&dir);
    open_panel(&mut runner, TEXT_COLOR);
    let frame = frame_areas(&runner)[0];
    let beside_the_text = (frame.left - 4., frame.center().1 + 10.);
    move_to(&mut runner, beside_the_text);
    assert_eq!(runner.cursor_icon(), CursorIcon::Move);

    press_eyedropper_and_paint(&mut runner);

    for at in [beside_the_text, red] {
        move_to(&mut runner, at);
        assert_eq!(runner.cursor_icon(), CursorIcon::Crosshair, "at {at:?}");
    }
    click(&mut runner, red);
    move_to(&mut runner, red);
    assert_ne!(runner.cursor_icon(), CursorIcon::Crosshair);
}

// 色を取る間、ポインターが台紙に入るたびに、スポイトのカーソルを1回頼む。文字の書式のダイアログとパネルの上では、頼まず、カーソルは元の形に戻る。取り終えると、台紙の上でも元の形である。
#[test]
fn sheet_asks_for_the_eyedropper_cursor_while_the_eyedropper_picks() {
    let dir = TempDir::new().unwrap();
    let shown = Rc::new(Cell::new(0));
    let counted = shown.clone();
    let cursor = EyedropperCursor::new(move || counted.set(counted.get() + 1));
    let mut runner = show_sheet_with_eyedropper_cursor(dir.path(), cursor);
    add_sample_text(&mut runner);
    let sheet = sheet_area(&runner);
    let on_the_sheet = (sheet.left + 60., sheet.bottom() - 60.);
    move_to(&mut runner, on_the_sheet);
    assert_eq!(shown.get(), 0);
    open_panel(&mut runner, TEXT_COLOR);
    press_eyedropper_and_paint(&mut runner);
    assert_uncovered(&runner, on_the_sheet);
    let panel = panel_area(&runner).expect("missing the panel");
    let title = label_area(&runner, |text| text == FORMAT_TITLE).expect("missing the title");
    let dialog = dialog_areas(&runner)[0];
    let outsides = [
        [
            input(&runner, HEX).area.center(),
            (panel.left + 3., panel.center().1),
        ],
        [title.center(), (dialog.left + 3., dialog.bottom() - 3.)],
    ];

    for (index, [marked, plain]) in outsides.into_iter().enumerate() {
        move_to(&mut runner, on_the_sheet);
        assert_eq!(shown.get(), index + 1);
        assert_eq!(runner.cursor_icon(), CursorIcon::Crosshair);

        move_to(&mut runner, marked);
        assert_ne!(runner.cursor_icon(), CursorIcon::Crosshair);
        move_to(&mut runner, plain);
        assert_eq!(runner.cursor_icon(), CursorIcon::Default, "at {plain:?}");
        assert_eq!(shown.get(), index + 1);
    }
    move_to(&mut runner, on_the_sheet);
    click(&mut runner, on_the_sheet);
    move_to(&mut runner, (on_the_sheet.0 + 1., on_the_sheet.1));
    assert_eq!(runner.cursor_icon(), CursorIcon::Default);
    assert_eq!(shown.get(), 3);
}

// 台紙の背景色を取る間、台紙から設定のダイアログの上に戻ると、カーソルは元の形である。
#[test]
fn cursor_over_the_settings_is_the_default_while_the_eyedropper_picks_the_background() {
    let dir = TempDir::new().unwrap();
    let (mut runner, red) = start_picking_the_background(&dir);
    let title = label_area(&runner, |text| text == SETTINGS_TITLE).expect("missing the title");
    move_to(&mut runner, red);
    assert_eq!(runner.cursor_icon(), CursorIcon::Crosshair);

    move_to(&mut runner, title.center());

    assert_eq!(runner.cursor_icon(), CursorIcon::Default);
}

// 台紙の背景色を取る間も、文字の書式のダイアログの上では、カーソルは元の形である。そこを押しても、色は取れず、状態は続く。
#[test]
fn cursor_over_the_format_dialog_is_the_default_while_the_eyedropper_picks_the_background() {
    let dir = TempDir::new().unwrap();
    let (mut runner, red) = show_with_a_red_image_and_a_text(&dir);
    pick_the_background(&mut runner, red);
    let title = label_area(&runner, |text| text == FORMAT_TITLE).expect("missing the title");
    let dialog = dialog_areas(&runner)
        .into_iter()
        .find(|dialog| dialog.contains(title.center()))
        .expect("missing the dialog");
    let on_the_dialog = (dialog.left + 3., dialog.bottom() - 3.);
    let settings = label_area(&runner, |text| text == SETTINGS_TITLE).expect("missing the title");

    for beside in [red, settings.center()] {
        move_to(&mut runner, beside);
        move_to(&mut runner, on_the_dialog);
        assert_eq!(runner.cursor_icon(), CursorIcon::Default, "from {beside:?}");
    }
    move_to(&mut runner, red);
    assert_eq!(runner.cursor_icon(), CursorIcon::Crosshair);
    click(&mut runner, on_the_dialog);
    assert!(is_settings_shown(&runner));
    assert!(shown_eyedropper(&runner).is_on);
}

// 色を取る間、ポインターを赤い画像の上に動かすと、文字の色の見本は赤く描かれる。文字の色は変わらない。ポインターを台紙の外に動かすと、見本は元の黒に戻る。
#[test]
fn swatch_shows_the_color_under_the_pointer_while_the_eyedropper_picks() {
    let dir = TempDir::new().unwrap();
    let (mut runner, red) = show_with_a_red_image_and_a_text(&dir);
    open_panel(&mut runner, TEXT_COLOR);
    let swatch = button_area(&runner, TEXT_COLOR).center();
    let sheet = sheet_area(&runner);
    let off_the_sheet = (sheet.left - 10., sheet.center().1);
    press_eyedropper_and_paint(&mut runner);

    move_to(&mut runner, red);

    assert_eq!(painted_color(&mut runner, swatch), RED);
    assert_eq!(input(&runner, TEXT_COLOR_CODE).text, "#000000");
    assert_eq!(input(&runner, HEX).text, "#000000");
    move_to(&mut runner, off_the_sheet);
    assert_eq!(painted_color(&mut runner, swatch), BLACK);
}

// 影をオンにして、影の色のパネルのスポイトで色を取る間、ポインターを赤い画像の上に動かしても、文字の色の見本は黒のままである。影の色の見本だけが赤く描かれる。
#[test]
fn only_the_swatch_of_the_open_panel_shows_the_color_under_the_pointer() {
    let dir = TempDir::new().unwrap();
    let (mut runner, red) = show_with_a_red_image_and_a_text(&dir);
    press_choice(&mut runner, SHADOW);
    open_panel(&mut runner, SHADOW_COLOR);
    let other = button_area(&runner, TEXT_COLOR).center();
    assert_uncovered_by_the_panel(&runner, other);
    press_eyedropper_and_paint(&mut runner);

    move_to(&mut runner, red);

    let swatch = button_area(&runner, SHADOW_COLOR).center();
    assert_eq!(painted_color(&mut runner, swatch), RED);
    assert_eq!(painted_color(&mut runner, other), BLACK);
}

fn assert_uncovered_by_the_panel(runner: &TestingRunner, at: (f32, f32)) {
    let panel = panel_area(runner).expect("missing the panel");
    assert!(!panel.contains(at), "{at:?} is under {panel:?}");
}

// 色を取る間にEscを押すと、色を取らずに状態が終わる。ボタンは押された状態でなくなり、見本は元の色に戻り、選択の枠が戻る。パネルと書式のダイアログは開いたままである。そのあと台紙の赤い画像を押すと、色は取らずに、その画像を選ぶ。
#[test]
fn escape_ends_the_picking_without_a_color_and_keeps_the_panel_and_the_dialog() {
    let dir = TempDir::new().unwrap();
    let (mut runner, red) = start_picking_the_text_color(&dir);
    move_to(&mut runner, red);

    press_escape(&mut runner);

    assert!(!shown_eyedropper(&runner).is_on);
    assert!(panel_area(&runner).is_some());
    assert!(is_dialog_shown(&runner));
    assert_picking_ended_without_a_color(&mut runner);
    assert_eq!(input(&runner, TEXT_COLOR_CODE).text, "#000000");
    click(&mut runner, red);
    assert_selects(&runner, red);
}

fn assert_selects(runner: &TestingRunner, at: (f32, f32)) {
    let frames = frame_areas(runner);
    assert_eq!(frames.len(), 1, "{frames:?}");
    assert!(frames[0].contains(at), "{frames:?} {at:?}");
}

// 色を取る間にスポイトのボタンをもう一度押すと、色を取らずに状態が終わる。パネルは開いたままである。そのあと台紙の赤い画像を押すと、色は取らずに、その画像を選ぶ。
#[test]
fn pressing_the_eyedropper_button_again_ends_the_picking_without_a_color() {
    let dir = TempDir::new().unwrap();
    let (mut runner, red) = start_picking_the_text_color(&dir);
    move_to(&mut runner, red);

    press_eyedropper(&mut runner);

    assert!(!shown_eyedropper(&runner).is_on);
    assert!(panel_area(&runner).is_some());
    assert_picking_ended_without_a_color(&mut runner);
    assert_eq!(input(&runner, TEXT_COLOR_CODE).text, "#000000");
    click(&mut runner, red);
    assert_selects(&runner, red);
}

// 色を取る間に台紙の外を押しても、色は取れず、状態は続き、パネルは開いたままである。そのあと台紙の赤い画像を押すと、赤が取れる。
#[test]
fn press_off_the_sheet_takes_nothing_and_keeps_the_picking() {
    let dir = TempDir::new().unwrap();
    let (mut runner, red) = start_picking_the_text_color(&dir);
    let sheet = sheet_area(&runner);
    let off_the_sheet = (sheet.left - 10., sheet.center().1);

    click(&mut runner, off_the_sheet);

    assert!(shown_eyedropper(&runner).is_on);
    assert_eq!(input(&runner, TEXT_COLOR_CODE).text, "#000000");
    runner.render_to_surface();
    click(&mut runner, red);
    assert_eq!(input(&runner, TEXT_COLOR_CODE).text, "#ff0000");
}

// 色を取る間に主ボタンでないボタンで台紙の赤い画像を押しても、色は取れず、状態は続く。
#[test]
fn press_with_the_secondary_button_takes_nothing_and_keeps_the_picking() {
    let dir = TempDir::new().unwrap();
    let (mut runner, red) = start_picking_the_text_color(&dir);

    press_with(&mut runner, MouseButton::Right, red);

    assert!(shown_eyedropper(&runner).is_on);
    assert!(panel_area(&runner).is_some());
    assert_eq!(input(&runner, TEXT_COLOR_CODE).text, "#000000");
}

// 色を取る間に書式のダイアログの題を押すと、パネルの外を押したことになり、パネルが閉じて、色を取らずに状態が終わる。
#[test]
fn press_on_the_dialog_closes_the_panel_and_ends_the_picking_without_a_color() {
    let dir = TempDir::new().unwrap();
    let (mut runner, _) = start_picking_the_text_color(&dir);
    let title = label_area(&runner, |text| text == FORMAT_TITLE).expect("missing the title");

    click(&mut runner, title.center());

    assert!(panel_area(&runner).is_none());
    assert_picking_ended_without_a_color(&mut runner);
    assert_ne!(runner.cursor_icon(), CursorIcon::Crosshair);
}

// 色を取る間に見本のボタンを押すと、パネルが閉じて、色を取らずに状態が終わる。パネルを開き直すと、スポイトのボタンは押された状態でない。
#[test]
fn closing_the_panel_with_the_swatch_ends_the_picking_without_a_color() {
    let dir = TempDir::new().unwrap();
    let (mut runner, _) = start_picking_the_text_color(&dir);

    open_panel(&mut runner, TEXT_COLOR);

    assert!(panel_area(&runner).is_none());
    assert_picking_ended_without_a_color(&mut runner);
    open_panel(&mut runner, TEXT_COLOR);
    assert!(!shown_eyedropper(&runner).is_on);
}

// スポイトで取った色は、パネルを開いている間は履歴に入らず、パネルを閉じると、色の履歴に入る。
#[test]
fn color_taken_with_the_eyedropper_enters_the_history_when_the_panel_is_closed() {
    let dir = TempDir::new().unwrap();
    let (mut runner, red) = start_picking_the_text_color(&dir);
    click(&mut runner, red);
    assert!(saved_history(dir.path()).is_empty());

    open_panel(&mut runner, TEXT_COLOR);

    assert!(panel_area(&runner).is_none());
    assert_eq!(saved_history(dir.path()), ["#ff0000"]);
}

// 台紙ができる前の台紙サイズのダイアログでは、スポイトのボタンは押せない。押しても、押された状態にならない。
#[test]
fn eyedropper_button_is_disabled_before_the_sheet_is_made() {
    let dir = TempDir::new().unwrap();
    let mut runner = start_new_sheet(dir.path(), WINDOW, 1., cancelled_dialogs());
    open_background_panel(&mut runner);
    assert!(shown_eyedropper(&runner).is_disabled);

    press_eyedropper(&mut runner);

    assert!(!shown_eyedropper(&runner).is_on);
    assert!(panel_area(&runner).is_some());
}

// 影をオンにして、影の色のパネルのスポイトで台紙の赤い画像を押すと、影の色が赤になる。文字の色は変わらない。
#[test]
fn eyedropper_of_the_shadow_color_takes_the_color_for_the_shadow() {
    let dir = TempDir::new().unwrap();
    let (mut runner, red) = show_with_a_red_image_and_a_text(&dir);
    press_choice(&mut runner, SHADOW);
    open_panel(&mut runner, SHADOW_COLOR);

    pick_at(&mut runner, red);

    assert_eq!(input(&runner, SHADOW_COLOR_CODE).text, "#ff0000");
    assert_eq!(input(&runner, TEXT_COLOR_CODE).text, "#000000");
    let swatch = button_area(&runner, SHADOW_COLOR).center();
    assert_eq!(painted_color(&mut runner, swatch), RED);
}

// 描画オプションの色のパネルのスポイトで台紙の赤い画像を押すと、描画オブジェクトの色の引数が赤になり、色の見本は赤く描かれる。
#[test]
fn eyedropper_of_a_drawing_color_takes_the_color_for_the_argument() {
    let dir = TempDir::new().unwrap();
    put(dir.path(), "star.wasm", PROBE);
    let (mut runner, red) = show_with_a_red_image_at(&dir, 1.);
    open_menu(&mut runner);
    press(&mut runner, PROBE_NAME);
    open_panel(&mut runner, DRAWING_COLOR);
    let swatch = button_area(&runner, DRAWING_COLOR).center();
    assert_ne!(painted_color(&mut runner, swatch), RED);

    pick_at(&mut runner, red);

    assert_eq!(input(&runner, HEX).text, "#ff0000");
    assert_eq!(painted_color(&mut runner, swatch), RED);
}

// 台紙の設定の背景色のパネルでスポイトのボタンを押すと、色を取る間、台紙は暗くならず、赤い画像は赤のまま描かれる。画像を押すと、台紙の背景色が赤になり、色のコードの欄は#ff0000になる。取り終えると、台紙はまた暗くなる。
#[test]
fn eyedropper_of_the_sheet_settings_takes_the_undimmed_color_for_the_background() {
    let dir = TempDir::new().unwrap();
    let (mut runner, red) = start_picking_the_background(&dir);
    assert_eq!(painted_color(&mut runner, red), RED);

    click(&mut runner, red);

    assert_eq!(color_code_field(&runner).text, "#ff0000");
    assert!(is_settings_shown(&runner));
    assert!(panel_area(&runner).is_some());
    let sheet = sheet_area(&runner);
    let corner = (sheet.left + 4., sheet.top + 4.);
    assert_eq!(painted_color(&mut runner, corner), [153, 0, 0]);
}

// 台紙の設定で色を取る間、ツールバーのボタンを押しても何も起きず、状態は続く。
#[test]
fn toolbar_stays_out_of_reach_while_the_eyedropper_of_the_sheet_settings_picks() {
    let dir = TempDir::new().unwrap();
    let (mut runner, _) = start_picking_the_background(&dir);
    let add_text = label_area(&runner, |text| text == "テキストを追加").expect("missing");

    click(&mut runner, add_text.center());

    assert!(shown_eyedropper(&runner).is_on);
    assert!(is_settings_shown(&runner));
    assert!(label_area(&runner, |text| text == FORMAT_TITLE).is_none());
}

// 台紙の設定で色を取る間にEscを押すと、色を取る状態だけが終わり、ダイアログとパネルは開いたままである。もう一度Escを押すと、ダイアログが閉じる。
#[test]
fn escape_in_the_sheet_settings_ends_the_picking_first_and_closes_the_dialog_next() {
    let dir = TempDir::new().unwrap();
    let (mut runner, _) = start_picking_the_background(&dir);

    press_escape(&mut runner);

    assert!(is_settings_shown(&runner));
    assert!(panel_area(&runner).is_some());
    assert!(!shown_eyedropper(&runner).is_on);
    assert_eq!(color_code_field(&runner).text, "#ffffff");
    press_escape(&mut runner);
    assert!(!is_settings_shown(&runner));
}

// HEXの欄からTabを押すと、スポイトのボタンにフォーカスが移り、ボタンの縁は青く描かれる。テキストオブジェクトを選んでいても、フォーカスはボタンに残る。EnterかSpaceを押すと、色を取る状態になり、もう一度押すと、状態が終わる。
#[test]
fn eyedropper_button_is_reached_with_tab_and_pressed_with_the_keyboard() {
    for key in [Key::Named(NamedKey::Enter), Key::Character(" ".to_owned())] {
        let dir = TempDir::new().unwrap();
        let (mut runner, _) = show_with_a_red_image_and_a_text(&dir);
        open_panel(&mut runner, TEXT_COLOR);
        let hex = input(&runner, HEX).area;
        click_into_field(&mut runner, hex.center());
        let button = shown_eyedropper(&runner).area;
        let edge = (button.left + 0.5, button.center().1);
        let [red, _, blue] = painted_color(&mut runner, edge);
        assert!(blue < red + 50, "{red} {blue}");

        runner.press_key(Key::Named(NamedKey::Tab));
        wait_until(&mut runner, "the focus on the eyedropper", |runner| {
            focused_name(runner).as_deref() == Some(EYEDROPPER)
        });
        settle(&mut runner);

        assert_eq!(focused_name(&mut runner).as_deref(), Some(EYEDROPPER));
        let [red, _, blue] = painted_color(&mut runner, edge);
        assert!(blue > red + 50, "{red} {blue}");
        runner.press_key(key.clone());
        settle(&mut runner);
        assert!(shown_eyedropper(&runner).is_on, "{key:?}");
        runner.press_key(key.clone());
        settle(&mut runner);
        assert!(!shown_eyedropper(&runner).is_on, "{key:?}");
    }
}

// 色を取る間、ポインターを赤い画像の上から書式のダイアログの上に動かすと、見本は元の黒に戻る。
#[test]
fn swatch_goes_back_when_the_pointer_moves_onto_the_dialog() {
    let dir = TempDir::new().unwrap();
    let (mut runner, red) = start_picking_the_text_color(&dir);
    let swatch = button_area(&runner, TEXT_COLOR).center();
    let title = label_area(&runner, |text| text == FORMAT_TITLE).expect("missing the title");
    move_to(&mut runner, red);
    assert_eq!(painted_color(&mut runner, swatch), RED);

    move_to(&mut runner, title.center());

    assert_eq!(painted_color(&mut runner, swatch), BLACK);
    assert!(shown_eyedropper(&runner).is_on);
}

// 色を取る間、書式のダイアログの何もない縁が台紙に重なっている所では、ポインターを置いても見本は黒のままで、押しても色は取れない。押すと、パネルが閉じて、状態が終わる。
#[test]
fn blank_edge_of_the_dialog_over_the_sheet_gives_no_color() {
    let dir = TempDir::new().unwrap();
    let (mut runner, _) = start_picking_the_text_color(&dir);
    let swatch = button_area(&runner, TEXT_COLOR).center();
    let dialog = dialog_areas(&runner)[0];
    let sheet = sheet_area(&runner);
    let edge = (dialog.left + 3., dialog.bottom() - 20.);
    assert!(sheet.contains(edge) && dialog.contains(edge), "{edge:?}");

    move_to(&mut runner, edge);
    assert_eq!(painted_color(&mut runner, swatch), BLACK);
    click(&mut runner, edge);

    assert!(panel_area(&runner).is_none());
    assert_picking_ended_without_a_color(&mut runner);
}

fn takes_at(runner: &mut TestingRunner, at: (f32, f32)) -> Option<String> {
    if !shown_eyedropper(runner).is_on {
        press_eyedropper_and_paint(runner);
    }
    assert_uncovered(runner, at);
    click(runner, at);
    (!shown_eyedropper(runner).is_on).then(|| input(runner, HEX).text)
}

// 台紙の縁の2px内側を押すと、台紙の白が取れる。2px外側を押すと、何も取れず、色を取る状態が続く。表示の倍率が100%でも75%でも、同じである。
#[test]
fn only_points_inside_the_edges_of_the_sheet_are_taken() {
    for zooms_out in [false, true] {
        let dir = TempDir::new().unwrap();
        let (mut runner, _) = show_with_a_red_image_and_a_text(&dir);
        if zooms_out {
            press_with_shortcut_key(&mut runner, "-");
            release_shortcut_key(&mut runner);
        }
        let title = label_area(&runner, |text| text == FORMAT_TITLE).expect("missing the title");
        drag(&mut runner, title.center(), (-226., -200.), true);
        open_panel(&mut runner, TEXT_COLOR);
        let sheet = sheet_area(&runner);
        let (left, right, bottom) = (sheet.left, sheet.right(), sheet.bottom());

        for inside in [(left + 2., bottom - 2.), (right - 2., bottom - 2.)] {
            let taken = takes_at(&mut runner, inside);
            assert_eq!(taken.as_deref(), Some("#ffffff"), "{inside:?}");
        }
        for outside in [
            (left - 2., bottom - 2.),
            (left + 2., bottom + 2.),
            (right + 2., bottom - 2.),
        ] {
            assert_eq!(takes_at(&mut runner, outside), None, "{outside:?}");
        }
    }
}

// 台紙を大きく表示して、台紙が表示の範囲からはみ出しているとき、ツールバーの上を押しても、何も取れず、色を取る状態が続く。
#[test]
fn part_of_the_sheet_outside_the_view_is_not_taken() {
    let dir = TempDir::new().unwrap();
    let (mut runner, _) = show_with_a_red_image_and_a_text(&dir);
    for _ in 0..4 {
        press_with_shortcut_key(&mut runner, "+");
    }
    release_shortcut_key(&mut runner);
    open_panel(&mut runner, TEXT_COLOR);
    let toolbar = toolbar_area(&runner);
    let sheet = sheet_area(&runner);
    let on_the_toolbar = (toolbar.left + 300., toolbar.center().1);
    assert!(sheet.contains(on_the_toolbar), "{sheet:?} {toolbar:?}");

    assert_eq!(takes_at(&mut runner, on_the_toolbar), None);
    assert_eq!(input(&runner, TEXT_COLOR_CODE).text, "#000000");
}

// 台紙の上に出した台紙サイズのダイアログでも、スポイトのボタンは押せない。
#[test]
fn eyedropper_button_is_disabled_in_the_size_dialog_over_the_sheet() {
    let dir = TempDir::new().unwrap();
    let (mut runner, _) = show_with_a_red_image_at(&dir, 1.);
    open_size_dialog(&mut runner);
    open_background_panel(&mut runner);
    assert!(shown_eyedropper(&runner).is_disabled);

    press_eyedropper(&mut runner);

    assert!(!shown_eyedropper(&runner).is_on);
}

// 色を取る間、台紙の上でホイールを回しても、表示は動かない。色を取る前は、同じ操作で動く。
#[test]
fn wheel_does_not_scroll_the_view_while_the_eyedropper_picks() {
    let dir = TempDir::new().unwrap();
    let (mut runner, _) = show_with_a_red_image_and_a_text(&dir);
    for _ in 0..4 {
        press_with_shortcut_key(&mut runner, "+");
    }
    release_shortcut_key(&mut runner);
    open_panel(&mut runner, TEXT_COLOR);
    let view = toolbar_area(&runner);
    let at = (view.left + 100., view.bottom() + 300.);
    let turn_wheel = |runner: &mut TestingRunner| {
        runner.scroll((f64::from(at.0), f64::from(at.1)), (0., -120.));
        settle(runner);
        sheet_area(runner).top
    };
    let first = sheet_area(&runner).top;
    let scrolled = turn_wheel(&mut runner);
    assert_ne!(scrolled, first);

    press_eyedropper_and_paint(&mut runner);

    assert_eq!(turn_wheel(&mut runner), scrolled);
}

fn zoom_out(runner: &mut TestingRunner) -> (f32, f32) {
    let before = image_areas(runner)[0];
    press_with_shortcut_key(runner, "-");
    release_shortcut_key(runner);
    let image = image_areas(runner)[0];
    assert!(image.width < before.width, "{image:?} {before:?}");
    let red = image.center();
    assert_uncovered(runner, red);
    red
}

// 一度色を取ったあとで表示を小さくし、もう一度色を取る状態にする。画面が描かれる前に赤い画像を押しても、前に見た色は取れず、状態が続く。画面が描かれたあとに押すと、赤が取れる。
#[test]
fn new_picking_never_takes_a_color_seen_by_the_picking_before() {
    let dir = TempDir::new().unwrap();
    let (mut runner, _) = show_with_a_red_image_and_a_text(&dir);
    open_panel(&mut runner, TEXT_COLOR);
    let image = image_areas(&runner)[0];
    pick_at(&mut runner, (image.left - INSET, image.top + INSET));
    assert_eq!(input(&runner, HEX).text, "#ffffff");
    let red = zoom_out(&mut runner);

    press_eyedropper(&mut runner);
    click(&mut runner, red);

    assert!(shown_eyedropper(&runner).is_on);
    assert_eq!(input(&runner, HEX).text, "#ffffff");
    runner.render_to_surface();
    click(&mut runner, red);
    assert_eq!(input(&runner, HEX).text, "#ff0000");
}

// 色を取る間に表示を小さくすると、小さくなった赤い画像の上を押したときに、赤が取れる。画像の3px外側を押すと、台紙の白が取れる。
#[test]
fn view_zoomed_while_the_eyedropper_picks_is_seen_again() {
    for is_inside in [true, false] {
        let dir = TempDir::new().unwrap();
        let (mut runner, _) = start_picking_the_text_color(&dir);
        let red = zoom_out(&mut runner);
        let image = image_areas(&runner)[0];
        let (at, color) = if is_inside {
            (red, "#ff0000")
        } else {
            ((image.left - INSET, image.top + INSET), "#ffffff")
        };
        runner.render_to_surface();

        click(&mut runner, at);

        assert_eq!(input(&runner, HEX).text, color);
    }
}

fn scroll_bar_count(runner: &TestingRunner) -> usize {
    ["縦のスクロールバー", "横のスクロールバー"]
        .map(|bar| labelled_areas(runner, bar).len())
        .iter()
        .sum()
}

// 色を取る間、スクロールバーは表示されない。状態が終わると、戻る。
#[test]
fn scroll_bars_are_hidden_while_the_eyedropper_picks() {
    let dir = TempDir::new().unwrap();
    let (mut runner, _) = show_with_a_red_image_and_a_text(&dir);
    for _ in 0..4 {
        press_with_shortcut_key(&mut runner, "+");
    }
    release_shortcut_key(&mut runner);
    open_panel(&mut runner, TEXT_COLOR);
    assert_eq!(scroll_bar_count(&runner), 2);

    press_eyedropper(&mut runner);

    assert_eq!(scroll_bar_count(&runner), 0);
    press_escape(&mut runner);
    assert_eq!(scroll_bar_count(&runner), 2);
}

// 台紙の画素は、色を取る状態が始まったあとに1回だけ読まれる。ポインターを動かして見本が描き直されても、読み直されない。色を取る前は、読まれない。
#[test]
fn pointer_moves_do_not_read_the_sheet_again() {
    let dir = TempDir::new().unwrap();
    let (mut runner, red) = show_with_a_red_image_and_a_text(&dir);
    open_panel(&mut runner, TEXT_COLOR);
    let swatch = button_area(&runner, TEXT_COLOR).center();
    let image = image_areas(&runner)[0];
    let white = (image.left - INSET, image.top + INSET);
    runner.render_to_surface();
    assert_eq!(sheet_reads(), 0);

    press_eyedropper_and_paint(&mut runner);
    assert_eq!(sheet_reads(), 1);
    for (at, color) in [(red, RED), (white, [255; 3]), (red, RED)] {
        move_to(&mut runner, at);
        assert_eq!(painted_color(&mut runner, swatch), color);
    }

    assert_eq!(sheet_reads(), 1);
}
