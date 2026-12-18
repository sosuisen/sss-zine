use std::time::Duration;

use freya_testing::prelude::*;

use crate::{
    sample::{Framed, length_color},
    screen::{
        Area, MARGIN, SIZE_BAND, WINDOW, area_of, assert_near, choose_free_size, click,
        frame_colors_of_the_picture, halves_colors, label_area, picture_area, resize, show_in,
        show_resizable, show_scaled,
    },
};

const BOTTOM_RIGHT: &str = "Bottom-right handle";
const RIGHT: &str = "Right handle";
const BOTTOM: &str = "Bottom handle";
const HANDLES: [(&str, (f32, f32)); 3] = [
    (BOTTOM_RIGHT, (1., 1.)),
    (RIGHT, (1., 0.5)),
    (BOTTOM, (0.5, 1.)),
];

fn handle_area(runner: &TestingRunner, name: &str) -> Option<Area> {
    runner.find(|node, element| {
        (element.accessibility().builder.label() == Some(name)).then(|| area_of(&node))
    })
}

fn size_labels(runner: &TestingRunner) -> Vec<(String, Area)> {
    runner.find_many(|node, element| {
        Label::try_downcast(element)
            .filter(|label| label.text.ends_with(" px"))
            .map(|label| (label.text.to_string(), area_of(&node)))
    })
}

fn frame_area(runner: &TestingRunner) -> Area {
    picture_area(runner).expect("missing the picture")
}

fn drag_handle(runner: &mut TestingRunner, name: &str, by: (f32, f32)) {
    let from = handle_area(runner, name).expect(name).center();
    let point = |at: (f32, f32)| (f64::from(at.0), f64::from(at.1));
    let to = (from.0 + by.0, from.1 + by.1);
    runner.move_cursor(point(from));
    runner.sync_and_update();
    runner.press_cursor(point(from));
    runner.sync_and_update();
    runner.move_cursor(point(to));
    runner.sync_and_update();
    runner.release_cursor(point(to));
    runner.poll(Duration::from_millis(10), Duration::from_millis(300));
}

fn assert_resized(after: Area, before: Area, by: (f32, f32)) {
    assert_near(after.left, before.left);
    assert_near(after.top, before.top);
    assert_near(after.width, before.width + by.0);
    assert_near(after.height, before.height + by.1);
}

// 「Free size」では、枠の右下の角と、右と下の辺の中央に、ハンドルが出る。「Keep the ratio」では、出ない。
#[test]
fn the_free_size_frame_has_handles_on_its_bottom_right_corner_and_its_right_and_bottom_edges() {
    let mut runner = show_in::<Framed>(WINDOW);
    for (name, _) in HANDLES {
        assert!(handle_area(&runner, name).is_none(), "{name}");
    }

    choose_free_size(&mut runner);

    let frame = frame_area(&runner);
    for (name, (across, down)) in HANDLES {
        let center = handle_area(&runner, name).expect(name).center();
        assert_near(center.0, frame.left + frame.width * across);
        assert_near(center.1, frame.top + frame.height * down);
    }
}

// 右のハンドルをドラッグすると、枠の幅だけが、カーソルの動いた分だけ変わる。枠の左と上は動かない。描画関数には、新しい幅が渡る。
#[test]
fn dragging_the_right_handle_changes_only_the_width_of_the_frame() {
    let mut runner = show_in::<Framed>(WINDOW);
    choose_free_size(&mut runner);
    let before = frame_area(&runner);

    drag_handle(&mut runner, RIGHT, (-100., 40.));

    assert_resized(frame_area(&runner), before, (-100., 0.));
    assert_eq!(
        halves_colors(&mut runner),
        frame_colors_of_the_picture(&runner)
    );
}

// 下のハンドルは、枠の高さだけを変える。右下のハンドルは、幅と高さを変える。
#[test]
fn the_bottom_handle_changes_the_height_and_the_corner_handle_changes_both() {
    let mut runner = show_in::<Framed>(WINDOW);
    choose_free_size(&mut runner);
    let before = frame_area(&runner);

    drag_handle(&mut runner, BOTTOM, (30., -120.));
    let after_bottom = frame_area(&runner);
    drag_handle(&mut runner, BOTTOM_RIGHT, (-50., -60.));

    assert_resized(after_bottom, before, (0., -120.));
    assert_resized(frame_area(&runner), after_bottom, (-50., -60.));
}

// 枠は、絵を置く場所の外までドラッグしても、場所の中で止まる。左や上へ越えてドラッグしても、1pxで止まる。
#[test]
fn the_dragged_frame_stays_inside_its_place_and_keeps_one_pixel() {
    let mut runner = show_in::<Framed>(WINDOW);
    choose_free_size(&mut runner);
    let filled = frame_area(&runner);
    drag_handle(&mut runner, BOTTOM_RIGHT, (-200., -200.));

    drag_handle(&mut runner, BOTTOM_RIGHT, (400., 400.));
    let outward = frame_area(&runner);
    drag_handle(&mut runner, BOTTOM_RIGHT, (-1000., -1000.));

    assert_resized(outward, filled, (0., 0.));
    assert_resized(
        frame_area(&runner),
        filled,
        (1. - filled.width, 1. - filled.height),
    );
}

// 「Free size」では、枠のすぐ下に、枠の幅と高さがpxで出る。その文字は、絵を置く場所の中に収まり、ドラッグすると新しい大きさに変わる。「Keep the ratio」では出ない。
#[test]
fn the_size_of_the_free_size_frame_is_shown_under_it_and_follows_a_drag() {
    let mut runner = show_in::<Framed>(WINDOW);
    assert!(size_labels(&runner).is_empty());
    choose_free_size(&mut runner);
    let assert_shown = |runner: &TestingRunner| {
        let frame = frame_area(runner);
        let labels = size_labels(runner);
        assert_eq!(labels.len(), 1);
        let (text, area) = &labels[0];
        assert_eq!(*text, format!("{}×{} px", frame.width, frame.height));
        assert_near(area.left, frame.left);
        assert!(frame.bottom() <= area.top && area.top <= frame.bottom() + 8.);
        assert!(area.bottom() <= WINDOW.1);
    };
    assert_shown(&runner);

    drag_handle(&mut runner, BOTTOM_RIGHT, (-150., -90.));

    assert_shown(&runner);
}

// 窓を大きくしても、枠の大きさは変わらない。場所が枠より小さくなると、枠は場所に収まり、窓を大きく戻しても、収まった大きさのままである。
#[test]
fn resizing_the_window_changes_the_frame_only_to_fit_it_into_the_place() {
    let (mut runner, place) = show_resizable::<Framed>(WINDOW);
    choose_free_size(&mut runner);
    let filled = frame_area(&runner);

    resize(&mut runner, place, (WINDOW.0 + 200., WINDOW.1 + 100.));
    let enlarged = frame_area(&runner);
    resize(&mut runner, place, (WINDOW.0 - 100., WINDOW.1 - 50.));
    let fitted = frame_area(&runner);
    resize(&mut runner, place, WINDOW);

    assert_resized(enlarged, filled, (0., 0.));
    assert_resized(fitted, filled, (-100., -50.));
    assert_resized(frame_area(&runner), fitted, (0., 0.));
}

// 「Keep the ratio」から「Free size」に戻すと、枠は、前にドラッグした大きさではなく、また場所いっぱいで始まる。
#[test]
fn choosing_free_size_again_starts_with_a_frame_that_fills_the_place() {
    let mut runner = show_in::<Framed>(WINDOW);
    choose_free_size(&mut runner);
    let filled = frame_area(&runner);
    drag_handle(&mut runner, BOTTOM_RIGHT, (-150., -90.));

    let keep = label_area(&runner, "Keep the ratio").center();
    click(&mut runner, keep);
    choose_free_size(&mut runner);

    assert_resized(frame_area(&runner), filled, (0., 0.));
}

// 場所が、枠の上限（16384px）より広くても、枠は上限で止まり、描画関数にも上限の幅が渡る。画面の倍率を0.5にして、広い場所を作る。
#[test]
fn the_free_size_frame_stops_at_the_upper_limit_of_a_frame() {
    let mut runner = show_scaled::<Framed>((9000., 640.), 0.5, None);

    choose_free_size(&mut runner);

    let frame = frame_area(&runner);
    assert_near(frame.width, 16384. * 0.5);
    assert_eq!(halves_colors(&mut runner).0, length_color(16384.));
}

// 「Free size」の項目を、もう一度押しても、ドラッグした枠の大きさは変わらない。
#[test]
fn pressing_free_size_again_keeps_the_dragged_frame() {
    let mut runner = show_in::<Framed>(WINDOW);
    choose_free_size(&mut runner);
    let filled = frame_area(&runner);
    drag_handle(&mut runner, BOTTOM_RIGHT, (-150., -90.));

    choose_free_size(&mut runner);

    assert_resized(frame_area(&runner), filled, (-150., -90.));
}

// 画面の倍率が2倍でも、場所いっぱいの枠の下には、論理の大きさで同じ帯が残る。画面の画素では、余白と帯の2倍になる。
#[test]
fn the_band_under_the_free_size_frame_is_scaled_at_a_display_scale_of_two() {
    let mut runner = show_scaled::<Framed>((WINDOW.0 * 2., WINDOW.1 * 2.), 2., None);

    choose_free_size(&mut runner);

    assert_near(
        frame_area(&runner).height,
        (WINDOW.1 - MARGIN - SIZE_BAND) * 2.,
    );
}

// 画面の倍率が2倍でも、枠は、カーソルが動いた分だけ変わる。左上へ越えてドラッグすると、枠は論理の1px、画面の画素の2pxで止まる。
#[test]
fn the_dragged_frame_follows_the_cursor_and_keeps_one_logical_pixel_at_a_display_scale_of_two() {
    let mut runner = show_scaled::<Framed>((WINDOW.0 * 2., WINDOW.1 * 2.), 2., None);
    choose_free_size(&mut runner);
    let filled = frame_area(&runner);

    drag_handle(&mut runner, BOTTOM_RIGHT, (-200., -100.));
    let dragged = frame_area(&runner);
    drag_handle(&mut runner, BOTTOM_RIGHT, (-2000., -2000.));

    assert_resized(dragged, filled, (-200., -100.));
    let smallest = frame_area(&runner);
    assert_eq!((smallest.width, smallest.height), (2., 2.));
}

// 枠が1pxになって3つのハンドルが重なっても、右下のハンドルが上にあり、幅と高さを一緒に伸ばせる。
#[test]
fn the_corner_handle_is_on_top_of_the_others_on_the_smallest_frame() {
    let mut runner = show_in::<Framed>(WINDOW);
    choose_free_size(&mut runner);
    drag_handle(&mut runner, BOTTOM_RIGHT, (-1000., -1000.));
    let smallest = frame_area(&runner);

    drag_handle(&mut runner, BOTTOM_RIGHT, (100., 50.));

    assert_resized(frame_area(&runner), smallest, (100., 50.));
}
