use freya_testing::prelude::*;

use crate::{
    sample::Framed,
    screen::{Area, WINDOW, area_of, assert_near, picture_area, show_in, stretch},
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
