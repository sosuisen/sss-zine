use std::time::Duration;

use freya_testing::prelude::*;

use crate::{
    sample::Framed,
    screen::{
        Area, WINDOW, area_of, assert_near, frame_colors_of_the_picture, halves_colors,
        picture_area, show_in, stretch,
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

// 「Stretch to the window」では、枠の右下の角と、右と下の辺の中央に、ハンドルが出る。「Keep the ratio」では、出ない。
#[test]
fn the_stretched_frame_has_handles_on_its_bottom_right_corner_and_its_right_and_bottom_edges() {
    let mut runner = show_in::<Framed>(WINDOW);
    for (name, _) in HANDLES {
        assert!(handle_area(&runner, name).is_none(), "{name}");
    }

    stretch(&mut runner);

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
    stretch(&mut runner);
    let before = frame_area(&runner);

    drag_handle(&mut runner, RIGHT, (-100., 40.));

    assert_resized(frame_area(&runner), before, (-100., 0.));
    assert_eq!(
        halves_colors(&mut runner),
        frame_colors_of_the_picture(&runner)
    );
}
