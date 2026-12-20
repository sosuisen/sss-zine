use freya::prelude::Modifiers;
use freya_testing::prelude::*;
use sss_zine_ui::{bitmap_draws, direct_paints};
use tempfile::TempDir;

use super::dragging::point;
use super::drawing_menu::{PROBE, PROBE_NAME, open_menu, press, put};
use super::drawing_picture::{RED, RED_SQUARE, heavy, opened, svg_of};
use super::format_dialog::close_dialog;
use super::resizing::{HANDLES, assert_changed, drag_handle};
use super::selection::{click_item, frame_areas};
use super::sheet_view::{assert_near, label_area, painted_color, send_shift, show_sheet};
use super::text::labelled_areas;

const DRAWING: &str = "描画オブジェクト";
const MISSING: &str = "プラグインが見つかりません";

fn show_added_drawing(dir: &TempDir) -> TestingRunner {
    put(dir.path(), "star.wasm", PROBE);
    let mut runner = show_sheet(dir.path(), (1024., 768.), (600, 400));
    open_menu(&mut runner);
    press(&mut runner, PROBE_NAME);
    close_dialog(&mut runner);
    runner
}

const COLORED: &[u8] =
    include_bytes!("../../../../drawing-function/drawing-function-host/tests/plugins/colored.wasm");

fn show_added_colored_drawing(dir: &TempDir) -> TestingRunner {
    put(dir.path(), "colored.wasm", COLORED);
    let mut runner = show_sheet(dir.path(), (1024., 768.), (600, 400));
    open_menu(&mut runner);
    press(&mut runner, PROBE_NAME);
    close_dialog(&mut runner);
    runner
}

fn picture_center(runner: &TestingRunner) -> (f32, f32) {
    labelled_areas(runner, DRAWING)[0].center()
}

// 追加した描画オブジェクトの絵は、枠の大きさを渡さずに描いたSVGの大きさで枠を作り、その枠の大きさを渡してもう一度描いた絵である。テスト用のプラグインは、枠がないと赤で、枠があると幅と高さを256で割った余りの色（200 x 100なら#c864ff）で塗る。
#[test]
fn added_drawing_shows_the_picture_drawn_in_the_frame_made_from_the_first_svg() {
    let dir = TempDir::new().unwrap();

    let mut runner = show_added_colored_drawing(&dir);

    let center = picture_center(&runner);
    assert_eq!(painted_color(&mut runner, center), [200, 100, 255]);
}

// 描画オブジェクトのハンドルをドラッグしている間は、描き直さない。ボタンを離すと、新しい枠の大きさを渡して描き直した絵になる。Shiftを押しながら右のハンドルを右へ30px動かすので、比を保たず、高さの色（100）は変わらず、幅の色が、画面の上の枠の幅の比から求めた新しい幅の色になる。
#[test]
fn released_handle_of_a_drawing_draws_the_picture_again_in_the_new_frame_size() {
    let dir = TempDir::new().unwrap();
    let mut runner = show_added_colored_drawing(&dir);
    let before = frame_areas(&runner)[0];
    let from = labelled_areas(&runner, "右のハンドル")[0].center();
    let to = (from.0 + 30., from.1);
    send_shift(&mut runner, KeyboardEventName::KeyDown, Modifiers::SHIFT);

    runner.press_cursor(point(from));
    runner.move_cursor(point(to));
    runner.sync_and_update();

    let center = picture_center(&runner);
    assert_eq!(painted_color(&mut runner, center), [200, 100, 255]);

    runner.release_cursor(point(to));
    runner.sync_and_update();

    let width = (200. * frame_areas(&runner)[0].width / before.width).round() as u32;
    let center = picture_center(&runner);
    assert_eq!(
        painted_color(&mut runner, center),
        [(width % 256) as u8, 100, 255]
    );
    assert_ne!(width, 200);
}

pub(super) fn show_drawing_of_a_missing_plugin(dir: &TempDir) -> TestingRunner {
    show_drawing_with(dir, &svg_of(RED_SQUARE))
}

fn show_drawing_with(dir: &TempDir, svg: &str) -> TestingRunner {
    let mut runner = opened(dir, svg, 1.);
    click_item(&mut runner, 0);
    assert!(label_area(&runner, |text| text == MISSING).is_some());
    runner
}

// 選択されている描画オブジェクトの選択の枠の、四隅と四辺の中央に、8つのハンドルが出る。ハンドルは、画面の上で8pxの四角で、中心が枠の角か辺の中央にある。
#[test]
fn selected_drawing_shows_eight_handles_on_its_frame() {
    let dir = TempDir::new().unwrap();

    let runner = show_added_drawing(&dir);

    let frame = frame_areas(&runner)[0];
    for (name, (across, down)) in HANDLES {
        let handles = labelled_areas(&runner, name);
        assert_eq!(handles.len(), 1, "{name}");
        let center = handles[0].center();
        assert_near(center.0, frame.left + frame.width * across);
        assert_near(center.1, frame.top + frame.height * down);
        assert_near(handles[0].width, 8.);
        assert_near(handles[0].height, 8.);
    }
}

// 描画オプションパネルが入力欄を出している描画オブジェクトの、辺のハンドルをShiftを押しながらドラッグすると、比を保たず、その向きだけ伸び縮みする。描画オブジェクトの絵の枠も、選択の枠に付いて変わる。どのハンドルも、右へ30px、下へ20pxドラッグする。
#[test]
fn shift_and_a_side_handle_stretch_a_drawing_only_in_its_own_direction() {
    let cases = [
        ("上のハンドル", (0., 20., 0., -20.)),
        ("右のハンドル", (0., 0., 30., 0.)),
        ("下のハンドル", (0., 0., 0., 20.)),
        ("左のハンドル", (30., 0., -30., 0.)),
    ];

    for (name, change) in cases {
        let dir = TempDir::new().unwrap();
        let mut runner = show_added_drawing(&dir);
        let before = frame_areas(&runner)[0];
        send_shift(&mut runner, KeyboardEventName::KeyDown, Modifiers::SHIFT);

        drag_handle(&mut runner, name, (30., 20.));

        let after = frame_areas(&runner)[0];
        assert_changed(after, before, change, name);
        assert_changed(
            labelled_areas(&runner, DRAWING)[0],
            after,
            (0., 0., 0., 0.),
            name,
        );
    }
}

// プラグインが見つからない描画オブジェクトも、ハンドルでリサイズできる。角のハンドルは、画像と同じく、ドラッグを始めたときの枠の縦横の比を保ち、大きく動いたほうに合わせる。反対の角は動かない。枠は、100px×60pxである。
#[test]
fn dragged_corner_handle_of_a_drawing_of_a_missing_plugin_keeps_the_ratio() {
    let cases = [
        ("右下のハンドル", (40., 10.), (0., 0., 40., 24.)),
        ("左上のハンドル", (-10., -30.), (-50., -30., 50., 30.)),
    ];

    for (name, by, change) in cases {
        let dir = TempDir::new().unwrap();
        let mut runner = show_drawing_of_a_missing_plugin(&dir);
        let before = frame_areas(&runner)[0];

        drag_handle(&mut runner, name, by);

        assert_changed(frame_areas(&runner)[0], before, change, name);
    }
}

// Shiftを押しながら描画オブジェクトの角のハンドルをドラッグすると、画像と同じく、縦横の比を保たない。幅と高さは、カーソルが動いた分だけ、それぞれ変わる。反対の角は動かない。
#[test]
fn shift_and_a_corner_handle_resize_a_drawing_without_keeping_the_ratio() {
    let cases = [
        ("右下のハンドル", (40., 10.), (0., 0., 40., 10.)),
        ("左上のハンドル", (-10., -30.), (-10., -30., 10., 30.)),
    ];

    for (name, by, change) in cases {
        let dir = TempDir::new().unwrap();
        let mut runner = show_drawing_of_a_missing_plugin(&dir);
        let before = frame_areas(&runner)[0];
        send_shift(&mut runner, KeyboardEventName::KeyDown, Modifiers::SHIFT);

        drag_handle(&mut runner, name, by);

        assert_changed(frame_areas(&runner)[0], before, change, name);
    }
}

// 重い描画オブジェクトのハンドルをドラッグしている間は、絵を描き直さず、今あるビットマップを新しい枠いっぱいに引き伸ばす。ボタンを離すと、新しい大きさのビットマップに描き直し、枠は新しい大きさのままである。その後は、窓を描き直しても、描き直さない。赤い四角の絵の、右のハンドルを、Shiftを押しながら右へ60px動かし、元の枠の右の端から50px右の点で確かめる。
#[test]
fn picture_of_a_drawing_is_stretched_during_the_drag_and_drawn_again_at_the_release() {
    let dir = TempDir::new().unwrap();
    let mut runner = show_drawing_with(&dir, &heavy(&svg_of(RED_SQUARE)));
    let before = frame_areas(&runner)[0];
    let from = labelled_areas(&runner, "右のハンドル")[0].center();
    let to = (from.0 + 60., from.1);
    let added = (before.right() + 50., from.1);
    assert_ne!(painted_color(&mut runner, added), RED.0[..3]);
    let draws = bitmap_draws();
    send_shift(&mut runner, KeyboardEventName::KeyDown, Modifiers::SHIFT);

    runner.press_cursor(point(from));
    runner.move_cursor(point(to));
    runner.sync_and_update();

    assert_eq!(painted_color(&mut runner, added), RED.0[..3]);
    assert_eq!(bitmap_draws(), draws);

    runner.release_cursor(point(to));
    runner.sync_and_update();

    assert_eq!(painted_color(&mut runner, added), RED.0[..3]);
    let drawn_again = bitmap_draws();
    assert!(drawn_again > draws, "{drawn_again} {draws}");
    assert_changed(
        frame_areas(&runner)[0],
        before,
        (0., 0., 60., 0.),
        "右のハンドル",
    );
    runner.render();
    assert_eq!(bitmap_draws(), drawn_again);
}

// 軽い描画オブジェクトのハンドルをドラッグしている間は、窓を描くたびに、絵を新しい枠いっぱいに、窓に直接描く。台紙のビットマップは、ドラッグの間も、ボタンを離した後も、作らない。サムネイルのビットマップは、ドラッグの間は作り直さず、ボタンを離すと、新しい枠の縦横の比で1度だけ作り直す。赤い四角の絵の、右のハンドルを、Shiftを押しながら右へ60px動かし、元の枠の右の端から50px右の点で確かめる。
#[test]
fn picture_of_a_light_drawing_is_painted_directly_at_the_new_frame_during_the_drag() {
    let dir = TempDir::new().unwrap();
    let bitmaps = bitmap_draws();
    let mut runner = show_drawing_of_a_missing_plugin(&dir);
    let before = frame_areas(&runner)[0];
    let from = labelled_areas(&runner, "右のハンドル")[0].center();
    let to = (from.0 + 60., from.1);
    let added = (before.right() + 50., from.1);
    assert_ne!(painted_color(&mut runner, added), RED.0[..3]);
    assert_eq!(bitmap_draws(), bitmaps + 1);
    send_shift(&mut runner, KeyboardEventName::KeyDown, Modifiers::SHIFT);

    runner.press_cursor(point(from));
    runner.move_cursor(point(to));
    runner.sync_and_update();

    let paints = direct_paints();
    assert_eq!(painted_color(&mut runner, added), RED.0[..3]);
    assert!(direct_paints() > paints);
    assert_eq!(bitmap_draws(), bitmaps + 1);

    runner.release_cursor(point(to));
    runner.sync_and_update();

    assert_eq!(painted_color(&mut runner, added), RED.0[..3]);
    assert_changed(
        frame_areas(&runner)[0],
        before,
        (0., 0., 60., 0.),
        "右のハンドル",
    );
    runner.render();
    assert_eq!(bitmap_draws(), bitmaps + 2);
}
