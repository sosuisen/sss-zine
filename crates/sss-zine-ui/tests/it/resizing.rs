use freya::prelude::*;
use freya_testing::prelude::*;
use sss_zine_core::ResizeHandle::{
    self, Bottom, BottomLeft, BottomRight, Left, Right, Top, TopLeft, TopRight,
};
use sss_zine_ui::shown_handles;
use tempfile::TempDir;

use super::dragging::{drag, point, send_right_button};
use super::exporting::{dark_pixels, export, show_exporting};
use super::selection::{click_item, frame_areas};
use super::sheet_view::{
    Area, assert_near, drop_files, plain_png, png, send_shift, sheet_area, show_sheet,
    show_sheet_at_display_scale, wait_for_color,
};
use super::text::{add_sample_text_without_its_dialog, labelled_areas, press_add_text, text_areas};
use super::typing::type_characters;

pub(super) const HANDLES: [(&str, (f32, f32)); 8] = [
    ("左上のハンドル", (0., 0.)),
    ("上のハンドル", (0.5, 0.)),
    ("右上のハンドル", (1., 0.)),
    ("右のハンドル", (1., 0.5)),
    ("右下のハンドル", (1., 1.)),
    ("下のハンドル", (0.5, 1.)),
    ("左下のハンドル", (0., 1.)),
    ("左のハンドル", (0., 0.5)),
];
const HANDLE_CURSORS: [(&str, CursorIcon); 8] = [
    ("左上のハンドル", CursorIcon::NwseResize),
    ("上のハンドル", CursorIcon::NsResize),
    ("右上のハンドル", CursorIcon::NeswResize),
    ("右のハンドル", CursorIcon::EwResize),
    ("右下のハンドル", CursorIcon::NwseResize),
    ("下のハンドル", CursorIcon::NsResize),
    ("左下のハンドル", CursorIcon::NeswResize),
    ("左のハンドル", CursorIcon::EwResize),
];
const RED: [u8; 3] = [255, 0, 0];
const WHITE: [u8; 3] = [255, 255, 255];

fn handle_areas(runner: &TestingRunner, name: &str) -> Vec<Area> {
    labelled_areas(runner, name)
}

fn handle_center(runner: &TestingRunner, name: &str) -> (f32, f32) {
    handle_areas(runner, name)[0].center()
}

fn show_text(dir: &TempDir, sheet: (u32, u32)) -> TestingRunner {
    let mut runner = show_sheet(dir.path(), (1024., 768.), sheet);
    add_sample_text_without_its_dialog(&mut runner);
    runner
}

pub(super) fn drag_handle(runner: &mut TestingRunner, name: &str, by: (f32, f32)) {
    let from = handle_center(runner, name);
    drag(runner, from, (from.0 + by.0, from.1 + by.1));
}

fn cursor_at(runner: &mut TestingRunner, at: (f32, f32)) -> CursorIcon {
    runner.move_cursor(point(at));
    runner.cursor_icon()
}

pub(super) fn assert_changed(after: Area, before: Area, change: (f32, f32, f32, f32), name: &str) {
    let expected = [
        before.left + change.0,
        before.top + change.1,
        before.width + change.2,
        before.height + change.3,
    ];
    let actual = [after.left, after.top, after.width, after.height];
    for (actual, expected) in actual.into_iter().zip(expected) {
        assert!(
            (actual - expected).abs() <= 1.,
            "{name}: {after:?} is not {before:?} changed by {change:?}"
        );
    }
}

// 選択されているテキストオブジェクトの選択の枠の、四隅と四辺の中央に、8つのハンドルが出る。ハンドルは、画面の上で8pxの四角で、中心が枠の角か辺の中央にある。
#[test]
fn selected_text_object_shows_eight_handles_on_its_frame() {
    let dir = TempDir::new().unwrap();
    let mut runner = show_sheet(dir.path(), (1024., 768.), (600, 400));

    add_sample_text_without_its_dialog(&mut runner);

    let frame = frame_areas(&runner)[0];
    for (name, (across, down)) in HANDLES {
        let handles = handle_areas(&runner, name);
        assert_eq!(handles.len(), 1, "{name}");
        let center = handles[0].center();
        assert_near(center.0, frame.left + frame.width * across);
        assert_near(center.1, frame.top + frame.height * down);
        assert_near(handles[0].width, 8.);
        assert_near(handles[0].height, 8.);
    }
}

// 選択されている画像にも、選択の枠の四隅と四辺の中央に、8つのハンドルが出る。選択されていないテキストオブジェクトには、出ない。テキストオブジェクトを足してから画像をドロップすると、画像が選択される。
#[test]
fn selected_image_shows_eight_handles_and_the_text_object_shows_none() {
    let dir = TempDir::new().unwrap();
    let mut runner = show_sheet(dir.path(), (1024., 768.), (600, 400));
    add_sample_text_without_its_dialog(&mut runner);
    let file = plain_png(dir.path(), "sample.png", 50, RED);
    let center = sheet_area(&runner).center();

    drop_files(&mut runner, &[file], center);

    let frames = frame_areas(&runner);
    assert_eq!(frames.len(), 1);
    assert_near(frames[0].width, 50.);
    for (name, (across, down)) in HANDLES {
        let handles = handle_areas(&runner, name);
        assert_eq!(handles.len(), 1, "{name}");
        let center = handles[0].center();
        assert_near(center.0, frames[0].left + frames[0].width * across);
        assert_near(center.1, frames[0].top + frames[0].height * down);
    }
}

// ハンドルは、上に重なった画像に隠れない。ハンドルの中は白い。テキストオブジェクトの左上の角に、500px×500pxの赤い画像の中心を重ねてから、パネルでテキストオブジェクトを選択して確かめる。画像は、左上と上のハンドルを覆う。
#[test]
fn handle_is_not_hidden_by_an_image_above_the_text_object() {
    let dir = TempDir::new().unwrap();
    let mut runner = show_sheet(dir.path(), (1024., 768.), (600, 400));
    add_sample_text_without_its_dialog(&mut runner);
    let frame = frame_areas(&runner)[0];
    let file = plain_png(dir.path(), "sample.png", 500, RED);
    drop_files(&mut runner, &[file], (frame.left, frame.top));
    wait_for_color(&mut runner, (frame.left + 20., frame.top + 20.), RED);

    click_item(&mut runner, 1);

    for name in ["左上のハンドル", "上のハンドル"] {
        let center = handle_center(&runner, name);
        assert!(center.0 < frame.left + 240., "{name}");
        wait_for_color(&mut runner, center, WHITE);
    }
}

// ハンドルをドラッグすると、つかんだ辺や角だけが、カーソルが動いた分だけ動く。反対側の辺や角は動かない。文字の位置と幅も、枠に付いて変わる。どのハンドルも、右へ30px、下へ20pxドラッグする。
#[test]
fn dragged_handle_moves_only_its_own_side_or_corner() {
    let cases = [
        ("左上のハンドル", (30., 20., -30., -20.)),
        ("上のハンドル", (0., 20., 0., -20.)),
        ("右上のハンドル", (0., 20., 30., -20.)),
        ("右のハンドル", (0., 0., 30., 0.)),
        ("右下のハンドル", (0., 0., 30., 20.)),
        ("下のハンドル", (0., 0., 0., 20.)),
        ("左下のハンドル", (30., 0., -30., 20.)),
        ("左のハンドル", (30., 0., -30., 0.)),
    ];

    for (name, change) in cases {
        let dir = TempDir::new().unwrap();
        let mut runner = show_text(&dir, (600, 400));
        let before = frame_areas(&runner)[0];

        drag_handle(&mut runner, name, (30., 20.));

        let after = frame_areas(&runner)[0];
        assert_changed(after, before, change, name);
        let text = text_areas(&runner)[0];
        assert_near(text.left, after.left);
        assert_near(text.top, after.top);
        assert_near(text.width, after.width);
    }
}

pub(super) fn show_image(dir: &TempDir) -> TestingRunner {
    let mut runner = show_sheet(dir.path(), (1024., 768.), (600, 400));
    let file = plain_png(dir.path(), "sample.png", 100, RED);
    let center = sheet_area(&runner).center();
    drop_files(&mut runner, &[file], center);
    runner
}

pub(super) fn show_image_off_center(dir: &TempDir) -> TestingRunner {
    let mut runner = show_sheet(dir.path(), (1024., 768.), (600, 400));
    let file = plain_png(dir.path(), "sample.png", 100, RED);
    let center = sheet_area(&runner).center();
    drop_files(&mut runner, &[file], (center.0 - 150., center.1 - 80.));
    runner
}

// 画像の角のハンドルをドラッグすると、縦横の比を保って大きさが変わり、反対の角は動かない。横と縦のうち、大きく動いたほうに合わせる。画像は、100px×100pxである。
#[test]
fn dragged_corner_handle_of_an_image_keeps_the_ratio() {
    let cases = [
        ("右下のハンドル", (40., 10.), (0., 0., 40., 40.)),
        ("左上のハンドル", (-10., -30.), (-30., -30., 30., 30.)),
    ];

    for (name, by, change) in cases {
        let dir = TempDir::new().unwrap();
        let mut runner = show_image(&dir);
        let before = frame_areas(&runner)[0];

        drag_handle(&mut runner, name, by);

        assert_changed(frame_areas(&runner)[0], before, change, name);
    }
}

// 縦横比固定がオンのとき、画像の辺のハンドルをドラッグすると、つかんだ辺はカーソルに付いて動き、もう一方の向きは比を保って、枠の中心の線の両側へ同じだけ伸び縮みする。向かいの辺は動かない。画像は、台紙の中央から外れた100px×100pxで、どのハンドルも右へ30px、下へ20pxドラッグする。
#[test]
fn dragged_side_handle_of_an_image_keeps_the_ratio_around_the_center_line() {
    let cases = [
        ("上のハンドル", (10., 20., -20., -20.)),
        ("右のハンドル", (0., -15., 30., 30.)),
        ("下のハンドル", (-10., 0., 20., 20.)),
        ("左のハンドル", (30., 15., -30., -30.)),
    ];

    for (name, change) in cases {
        let dir = TempDir::new().unwrap();
        let mut runner = show_image_off_center(&dir);
        let before = frame_areas(&runner)[0];

        drag_handle(&mut runner, name, (30., 20.));

        assert_changed(frame_areas(&runner)[0], before, change, name);
    }
}

// 角のハンドルが保つ比は、ドラッグを始めたときの画像の幅と高さの比である。200px×150pxの画像の右下のハンドルを、左上の角の向こうまで動かしてから、右へ200px動かした所で離す。向こうまで動かすと、画像は13px×10pxになり、比が少しずれる。離したときの画像は、400px×300pxになる。
#[test]
fn corner_handle_keeps_the_ratio_of_the_image_at_the_start_of_the_drag() {
    let dir = TempDir::new().unwrap();
    let mut runner = show_sheet(dir.path(), (1024., 768.), (600, 400));
    let file = png(dir.path(), "sample.png", 200, 150);
    let center = sheet_area(&runner).center();
    drop_files(&mut runner, &[file], center);
    let before = frame_areas(&runner)[0];
    let from = handle_center(&runner, "右下のハンドル");

    runner.press_cursor(point(from));
    runner.move_cursor(point((from.0 - 400., from.1 - 400.)));
    runner.sync_and_update();
    runner.move_cursor(point((from.0 + 200., from.1)));
    runner.sync_and_update();
    runner.release_cursor(point((from.0 + 200., from.1)));
    runner.sync_and_update();

    assert_changed(
        frame_areas(&runner)[0],
        before,
        (0., 0., 200., 150.),
        "右下のハンドル",
    );
}

// Shiftを押しながら画像の角のハンドルをドラッグすると、縦横の比を保たない。幅と高さは、カーソルが動いた分だけ、それぞれ変わる。反対の角は動かない。画像は、100px×100pxである。
#[test]
fn shift_and_a_corner_handle_resize_an_image_without_keeping_the_ratio() {
    let cases = [
        ("右下のハンドル", (40., 10.), (0., 0., 40., 10.)),
        ("左上のハンドル", (-10., -30.), (-10., -30., 10., 30.)),
        ("右上のハンドル", (20., 30.), (0., 30., 20., -30.)),
        ("左下のハンドル", (20., 30.), (20., 0., -20., 30.)),
    ];

    for (name, by, change) in cases {
        let dir = TempDir::new().unwrap();
        let mut runner = show_image(&dir);
        let before = frame_areas(&runner)[0];
        send_shift(&mut runner, KeyboardEventName::KeyDown, Modifiers::SHIFT);

        drag_handle(&mut runner, name, by);

        assert_changed(frame_areas(&runner)[0], before, change, name);
    }
}

// ドラッグの途中でShiftを押すと、次にカーソルが動いたときから、比を保たない。Shiftを離すと、次にカーソルが動いたときから、ドラッグを始めたときの比に戻る。Shiftを押したり離したりしただけでは、大きさは変わらない。200px×150pxの画像の、右下のハンドルで確かめる。
#[test]
fn shift_pressed_or_released_during_a_drag_takes_effect_at_the_next_move() {
    let dir = TempDir::new().unwrap();
    let mut runner = show_sheet(dir.path(), (1024., 768.), (600, 400));
    let file = png(dir.path(), "sample.png", 200, 150);
    let center = sheet_area(&runner).center();
    drop_files(&mut runner, &[file], center);
    let before = frame_areas(&runner)[0];
    let from = handle_center(&runner, "右下のハンドル");
    let name = "右下のハンドル";

    runner.press_cursor(point(from));
    runner.move_cursor(point((from.0 + 40., from.1)));
    runner.sync_and_update();
    assert_changed(frame_areas(&runner)[0], before, (0., 0., 40., 30.), name);

    send_shift(&mut runner, KeyboardEventName::KeyDown, Modifiers::SHIFT);
    assert_changed(frame_areas(&runner)[0], before, (0., 0., 40., 30.), name);
    runner.move_cursor(point((from.0 + 40., from.1 + 10.)));
    runner.sync_and_update();
    assert_changed(frame_areas(&runner)[0], before, (0., 0., 40., 10.), name);

    send_shift(&mut runner, KeyboardEventName::KeyUp, Modifiers::empty());
    assert_changed(frame_areas(&runner)[0], before, (0., 0., 40., 10.), name);
    runner.move_cursor(point((from.0 + 40., from.1)));
    runner.sync_and_update();
    assert_changed(frame_areas(&runner)[0], before, (0., 0., 40., 30.), name);

    runner.release_cursor(point((from.0 + 40., from.1)));
    runner.sync_and_update();
}

// Shiftのキーを押したことは、修飾キーの印がまだ付いていなくても伝わる。離したことは、印がまだ残っていても伝わる。macOSでは、印がキーより後に変わる。
#[test]
fn shift_counts_by_its_own_key_even_when_the_modifier_flag_comes_late() {
    let dir = TempDir::new().unwrap();
    let mut runner = show_image(&dir);
    let before = frame_areas(&runner)[0];

    send_shift(&mut runner, KeyboardEventName::KeyDown, Modifiers::empty());
    drag_handle(&mut runner, "右下のハンドル", (40., 10.));
    let free = frame_areas(&runner)[0];
    assert_changed(free, before, (0., 0., 40., 10.), "右下のハンドル");

    send_shift(&mut runner, KeyboardEventName::KeyUp, Modifiers::SHIFT);
    drag_handle(&mut runner, "右下のハンドル", (14., 0.));
    assert_changed(
        frame_areas(&runner)[0],
        free,
        (0., 0., 14., 11.),
        "右下のハンドル",
    );
}

// ハンドルは、リサイズの後も、新しい枠の角と辺の中央にある。右下のハンドルをドラッグして確かめる。
#[test]
fn handles_follow_the_resized_frame() {
    let dir = TempDir::new().unwrap();
    let mut runner = show_text(&dir, (600, 400));

    drag_handle(&mut runner, "右下のハンドル", (50., 40.));

    let frame = frame_areas(&runner)[0];
    for (name, (across, down)) in HANDLES {
        let center = handle_center(&runner, name);
        assert_near(center.0, frame.left + frame.width * across);
        assert_near(center.1, frame.top + frame.height * down);
    }
}

// 幅も高さも、10pxより小さくならない。右下のハンドルを、左上の角の向こうまでドラッグすると、枠は幅10px、高さ10pxで止まり、左上の角は動かない。左上のハンドルを、右下の角の向こうまでドラッグすると、右下の角は動かない。
#[test]
fn frame_stops_at_10_pixels_and_the_opposite_corner_stays() {
    let dir = TempDir::new().unwrap();
    let mut runner = show_text(&dir, (600, 400));
    let before = frame_areas(&runner)[0];

    drag_handle(&mut runner, "右下のハンドル", (-450., -150.));
    assert_changed(
        frame_areas(&runner)[0],
        before,
        (0., 0., 10. - before.width, 10. - before.height),
        "右下のハンドル",
    );

    let dir = TempDir::new().unwrap();
    let mut runner = show_text(&dir, (600, 400));

    drag_handle(&mut runner, "左上のハンドル", (450., 150.));
    assert_changed(
        frame_areas(&runner)[0],
        before,
        (
            before.width - 10.,
            before.height - 10.,
            10. - before.width,
            10. - before.height,
        ),
        "左上のハンドル",
    );
}

// 縮めて表示された台紙でも、つかんだ角は、カーソルが動いた分だけ画面の上で動く。
#[test]
fn dragged_handle_follows_the_cursor_on_a_shrunk_sheet() {
    let dir = TempDir::new().unwrap();
    let mut runner = show_text(&dir, (2400, 1600));
    let before = frame_areas(&runner)[0];
    assert!(before.width < 200.);

    drag_handle(&mut runner, "右下のハンドル", (40., 30.));

    assert_changed(
        frame_areas(&runner)[0],
        before,
        (0., 0., 40., 30.),
        "右下のハンドル",
    );
}

// 拡大率が150%の画面でも、つかんだ辺は、カーソルが動いた分だけ動く。
#[test]
fn dragged_handle_follows_the_cursor_on_a_display_scaled_to_150_percent() {
    let dir = TempDir::new().unwrap();
    let mut runner = show_sheet_at_display_scale(dir.path(), (1536., 1152.), (600, 400), 1.5);
    add_sample_text_without_its_dialog(&mut runner);
    let before = frame_areas(&runner)[0];

    drag_handle(&mut runner, "左のハンドル", (-60., 0.));

    assert_changed(
        frame_areas(&runner)[0],
        before,
        (-60., 0., 60., 0.),
        "左のハンドル",
    );
}

// ドラッグの途中でも、枠はカーソルに付いて変わる。ボタンを離した後は、カーソルを動かしても変わらない。
#[test]
fn frame_changes_during_the_drag_and_stops_after_the_release() {
    let dir = TempDir::new().unwrap();
    let mut runner = show_text(&dir, (600, 400));
    let before = frame_areas(&runner)[0];
    let from = handle_center(&runner, "右のハンドル");

    runner.press_cursor(point(from));
    runner.move_cursor(point((from.0 + 20., from.1)));
    runner.sync_and_update();
    assert_changed(frame_areas(&runner)[0], before, (0., 0., 20., 0.), "during");
    runner.move_cursor(point((from.0 + 45., from.1 + 10.)));
    runner.sync_and_update();
    assert_changed(frame_areas(&runner)[0], before, (0., 0., 45., 0.), "during");
    runner.release_cursor(point((from.0 + 45., from.1 + 10.)));
    runner.sync_and_update();
    runner.move_cursor(point((from.0 - 100., from.1 + 100.)));
    runner.sync_and_update();

    assert_changed(frame_areas(&runner)[0], before, (0., 0., 45., 0.), "after");
}

// ハンドルの四角の中なら、枠の外側をつかんでも、リサイズになる。ハンドルの中心からずれた所をつかんでも、角は、カーソルが動いた分だけ動く。右下の角のハンドルの、枠から右へ3px、下へ3px外をつかむ。
#[test]
fn outer_part_of_a_handle_also_resizes() {
    let dir = TempDir::new().unwrap();
    let mut runner = show_text(&dir, (600, 400));
    let before = frame_areas(&runner)[0];
    let from = (before.right() + 3., before.bottom() + 3.);

    drag(&mut runner, from, (from.0 + 25., from.1 + 15.));

    assert_changed(
        frame_areas(&runner)[0],
        before,
        (0., 0., 25., 15.),
        "右下のハンドル",
    );
}

// ハンドルのない所で枠の線をつかんでドラッグすると、テキストオブジェクトは動き、大きさは変わらない。枠の上の辺のすぐ外側で、左上のハンドルから20px右をつかむ。
#[test]
fn drag_that_starts_beside_a_handle_moves_the_text_object() {
    let dir = TempDir::new().unwrap();
    let mut runner = show_text(&dir, (600, 400));
    let before = frame_areas(&runner)[0];
    let from = (before.left + 20., before.top - 2.);

    drag(&mut runner, from, (from.0 + 35., from.1 + 25.));

    assert_changed(frame_areas(&runner)[0], before, (35., 25., 0., 0.), "move");
}

// 右のボタンでハンドルを押してカーソルを動かしても、枠は変わらない。
#[test]
fn right_button_on_a_handle_does_not_start_a_resize() {
    let dir = TempDir::new().unwrap();
    let mut runner = show_text(&dir, (600, 400));
    let before = frame_areas(&runner)[0];
    let from = handle_center(&runner, "右下のハンドル");

    send_right_button(&mut runner, MouseEventName::MouseDown, from);
    runner.move_cursor(point((from.0 + 50., from.1 + 30.)));
    runner.sync_and_update();

    assert_changed(
        frame_areas(&runner)[0],
        before,
        (0., 0., 0., 0.),
        "右下のハンドル",
    );
}

// 幅を狭くすると、文字の折り返しが変わり、文字の行が増える。高さを変えても、文字の表示は変わらない。最初の文字は1行である。
#[test]
fn width_changes_how_the_characters_wrap_and_height_does_not() {
    let dir = TempDir::new().unwrap();
    let mut runner = show_text(&dir, (600, 400));
    let one_line = text_areas(&runner)[0];

    drag_handle(&mut runner, "右のハンドル", (-340., 0.));

    let narrow = text_areas(&runner)[0];
    assert_near(narrow.width, 60.);
    assert!(
        narrow.height > one_line.height * 1.5,
        "{} is not taller than one line of {}",
        narrow.height,
        one_line.height
    );

    drag_handle(&mut runner, "下のハンドル", (0., -60.));

    assert_near(frame_areas(&runner)[0].height, 40.);
    let short = text_areas(&runner)[0];
    assert_near(short.width, narrow.width);
    assert_near(short.height, narrow.height);
}

// 画面の上で枠の幅が24pxより小さいときは、上と下のハンドルは出ず、ほかの6つは出る。表示倍率100%の23pxと、50%の47pxで確かめる。
#[test]
fn top_and_bottom_handles_are_hidden_below_24_pixels_of_width_on_screen() {
    for (width, scale) in [(23., 1.), (47., 0.5)] {
        assert_eq!(
            shown_handles(width, 100., scale),
            [Right, Left, TopLeft, TopRight, BottomRight, BottomLeft],
            "{width} {scale}"
        );
    }
}

// 画面の上で枠の高さが24pxより小さいときは、左と右のハンドルは出ず、ほかの6つは出る。表示倍率100%の23pxと、50%の47pxで確かめる。
#[test]
fn left_and_right_handles_are_hidden_below_24_pixels_of_height_on_screen() {
    for (height, scale) in [(23., 1.), (47., 0.5)] {
        assert_eq!(
            shown_handles(100., height, scale),
            [Top, Bottom, TopLeft, TopRight, BottomRight, BottomLeft],
            "{height} {scale}"
        );
    }
}

// 画面の上で枠の幅と高さがちょうど24pxのときは、8つのハンドルがすべて出る。表示倍率100%の24pxと、50%の48pxで確かめる。
#[test]
fn all_handles_are_shown_at_24_pixels_on_screen() {
    for (size, scale) in [(24., 1.), (48., 0.5)] {
        assert_eq!(
            shown_handles(size, size, scale),
            ResizeHandle::ALL,
            "{size} {scale}"
        );
    }
}

// 画面の上で枠の幅も高さも24pxより小さいときは、四隅のハンドルだけが出る。
#[test]
fn only_the_corner_handles_are_shown_when_both_sides_are_below_24_pixels() {
    assert_eq!(
        shown_handles(23., 23., 1.),
        [TopLeft, TopRight, BottomRight, BottomLeft]
    );
}

// 画面の上で幅20px、高さ6pxほどの小さなテキストオブジェクトも、枠の線の上側の中央をつかんでドラッグすると動き、大きさは変わらない。四隅のハンドルの間に、つかめる所が残る。縮めて表示された台紙で、右下のハンドルで小さくしてから確かめる。
#[test]
fn small_text_object_moves_when_the_middle_of_its_top_line_is_grabbed() {
    let dir = TempDir::new().unwrap();
    let mut runner = show_text(&dir, (2400, 1600));
    let before = frame_areas(&runner)[0];
    drag_handle(
        &mut runner,
        "右下のハンドル",
        (20. - before.width, 6. - before.height),
    );
    let small = frame_areas(&runner)[0];
    assert!(small.width < 24. && small.height <= 8., "{small:?}");
    let from = (small.center().0, small.top - 5.);

    drag(&mut runner, from, (from.0 + 30., from.1 + 20.));

    assert_changed(frame_areas(&runner)[0], small, (30., 20., 0., 0.), "move");
}

// ハンドルの上では、カーソルが、そのハンドルで変わる向きの、リサイズの形になる。
#[test]
fn cursor_over_a_handle_shows_the_direction_of_its_resize() {
    let dir = TempDir::new().unwrap();
    let mut runner = show_text(&dir, (600, 400));

    for (name, cursor) in HANDLE_CURSORS {
        let center = handle_center(&runner, name);
        assert_eq!(cursor_at(&mut runner, center), cursor, "{name}");
    }
}

// 画像のハンドルの上でも、カーソルは、テキストオブジェクトと同じリサイズの形になる。
#[test]
fn cursor_over_a_handle_of_an_image_shows_the_direction_of_its_resize() {
    let dir = TempDir::new().unwrap();
    let mut runner = show_image(&dir);

    for (name, cursor) in HANDLE_CURSORS {
        let center = handle_center(&runner, name);
        assert_eq!(cursor_at(&mut runner, center), cursor, "{name}");
    }
}

// ハンドルも枠もつかめる所もない所では、カーソルは、ふつうの矢印のままである。
#[test]
fn cursor_away_from_the_handles_stays_the_default_arrow() {
    let dir = TempDir::new().unwrap();
    let mut runner = show_text(&dir, (600, 400));
    let sheet = sheet_area(&runner);

    for at in [
        (sheet.right() - 10., sheet.bottom() - 10.),
        (sheet.left - 10., sheet.top),
    ] {
        assert_eq!(cursor_at(&mut runner, at), CursorIcon::Default, "{at:?}");
    }
}

// リサイズのドラッグの間は、カーソルがハンドルから外れても、ボタンを離すまで、そのハンドルのカーソルのままである。離した所は、広がった枠の線の上なので、離すと移動の形になる。
#[test]
fn cursor_keeps_the_resize_shape_until_the_button_is_released() {
    let dir = TempDir::new().unwrap();
    let mut runner = show_text(&dir, (600, 400));
    let from = handle_center(&runner, "右のハンドル");
    let to = (from.0 + 45., from.1 + 30.);
    runner.press_cursor(point(from));

    assert_eq!(cursor_at(&mut runner, to), CursorIcon::EwResize);
    runner.release_cursor(point(to));
    assert_eq!(cursor_at(&mut runner, to), CursorIcon::Move);
}

// リサイズしたテキストオブジェクトの文字は、PNGでも、新しい幅で折り返される。ハンドルは、PNGに描かれない。左の辺を右へ200px動かすと、枠は、台紙の左から300pxから500pxまでになる。
#[test]
fn exported_png_wraps_the_characters_at_the_new_width() {
    let dir = TempDir::new().unwrap();
    let mut runner = show_exporting(&dir, (600, 400), 1.);
    press_add_text(&mut runner);
    type_characters(&mut runner, &"sample ".repeat(12));
    drag_handle(&mut runner, "左のハンドル", (200., 0.));

    let picture = export(&mut runner, &dir);

    let dark = dark_pixels(&picture);
    assert!(!dark.is_empty());
    assert!(dark.iter().all(|(x, _)| (300..500).contains(x)));
}

// リサイズした画像は、新しい幅と高さに合わせて伸びて描かれる。100px×100pxの赤い画像の右の辺を、右へ60px動かすと、枠の右の端の近くまで赤い。
#[test]
fn resized_image_is_drawn_stretched_to_its_frame() {
    let dir = TempDir::new().unwrap();
    let mut runner = show_image(&dir);

    drag_handle(&mut runner, "右のハンドル", (60., 0.));

    let frame = frame_areas(&runner)[0];
    assert_near(frame.width, 160.);
    wait_for_color(&mut runner, (frame.right() - 5., frame.center().1), RED);
}

// 書き出すPNGでも、リサイズした画像は、新しい幅と高さに合わせて伸びて描かれる。100px×100pxの赤い画像は、台紙の左から250pxから350pxまでにある。右の辺を右へ60px動かすと、410pxの手前まで赤く、その先は白い。
#[test]
fn exported_png_draws_a_resized_image_stretched() {
    let dir = TempDir::new().unwrap();
    let mut runner = show_exporting(&dir, (600, 400), 1.);
    let file = plain_png(dir.path(), "red.png", 100, RED);
    drop_files(&mut runner, &[file], (500., 5.));
    drag_handle(&mut runner, "右のハンドル", (60., 0.));

    let picture = export(&mut runner, &dir);

    assert_eq!(picture.get_pixel(250, 200).0, [255, 0, 0, 255]);
    assert_eq!(picture.get_pixel(409, 200).0, [255, 0, 0, 255]);
    assert_eq!(picture.get_pixel(410, 200).0, [255, 255, 255, 255]);
}
