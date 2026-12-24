use std::{cell::Cell, rc::Rc};

use color_picker::{
    ColorHistory, ColorPanel, CursorPicture, CursorUnit, EyedropperCursor,
    eyedropper_cursor_picture,
};
use freya::prelude::*;
use freya_testing::prelude::*;

use crate::panel::{INSIDE_THE_SWATCH, WINDOW, texts};

const SQUARE: &str = "Saturation and value";
const HUE: &str = "Hue";
const PANEL_PADDING: f64 = 4.;

fn opened(cursor: Option<EyedropperCursor>) -> TestingRunner {
    opened_in(WINDOW, cursor)
}

fn opened_in(window: (f32, f32), cursor: Option<EyedropperCursor>) -> TestingRunner {
    let (mut runner, ()) = TestingRunner::new(
        || {
            ColorHistory::use_in_memory().provide();
            ColorPanel::new(Color::RED, texts(), |_: Color| {})
        },
        window.into(),
        |runner| {
            if let Some(cursor) = cursor {
                runner.provide_root_context(move || cursor);
            }
        },
        1.,
    );
    runner.sync_and_update();
    runner.click_cursor(INSIDE_THE_SWATCH);
    runner.sync_and_update();
    runner.sync_and_update();
    runner
}

fn center_of(runner: &TestingRunner, name: &str) -> (f64, f64) {
    runner
        .find(|node, element| {
            (element.accessibility().builder.label() == Some(name))
                .then(|| node.layout().area.center())
        })
        .map(|center| (f64::from(center.x), f64::from(center.y)))
        .unwrap_or_else(|| panic!("missing {name}"))
}

fn left_edge_of_the_panel(runner: &TestingRunner) -> (f64, f64) {
    let square = center_of(runner, SQUARE);
    let left = runner
        .find(|node, element| {
            (element.accessibility().builder.label() == Some(SQUARE))
                .then(|| node.layout().area.min_x())
        })
        .expect("missing the square");
    (f64::from(left) - PANEL_PADDING, square.1)
}

fn move_to(runner: &mut TestingRunner, at: (f64, f64)) {
    runner.move_cursor(at);
    runner.sync_and_update();
}

// 彩度と明度の面にポインターが入るたびに、スポイトのカーソルを1回頼む。色相の帯とパネルの余白では、頼まず、カーソルは元の形である。
#[test]
fn pointer_entering_the_area_of_saturation_and_value_asks_for_the_eyedropper_cursor() {
    let shown = Rc::new(Cell::new(0));
    let counted = shown.clone();
    let mut runner = opened(Some(EyedropperCursor::new(move || {
        counted.set(counted.get() + 1);
    })));
    let square = center_of(&runner, SQUARE);
    let outsides = [center_of(&runner, HUE), left_edge_of_the_panel(&runner)];
    assert_eq!(shown.get(), 0);

    for (index, outside) in outsides.into_iter().enumerate() {
        move_to(&mut runner, square);
        move_to(&mut runner, (square.0 + 10., square.1 + 10.));
        assert_eq!(shown.get(), index + 1);
        assert_eq!(runner.cursor_icon(), CursorIcon::Crosshair);

        move_to(&mut runner, outside);
        assert_eq!(shown.get(), index + 1);
        assert_eq!(runner.cursor_icon(), CursorIcon::Default);
    }
}

// ホストがスポイトのカーソルを渡さないとき、彩度と明度の面の上のカーソルは、OSの十字である。
#[test]
fn cursor_over_the_area_of_saturation_and_value_is_a_crosshair_without_the_eyedropper_cursor() {
    let mut runner = opened(None);
    let square = center_of(&runner, SQUARE);

    move_to(&mut runner, square);

    assert_eq!(runner.cursor_icon(), CursorIcon::Crosshair);
}

fn pixel(picture: &CursorPicture, side: u16, (x, y): (u16, u16)) -> [u8; 4] {
    let start = (usize::from(y) * usize::from(side) + usize::from(x)) * 4;
    picture.pixels[start..start + 4].try_into().unwrap()
}

// スポイトのカーソルの絵は、一辺の長さの正方形で、指す点は、左下の先端の黒い画素である。その左下は透明である。macOSの一辺16でも、表示の倍率が変わっても同じである。
#[test]
fn hot_spot_of_the_eyedropper_cursor_is_the_black_tip_at_the_lower_left() {
    for side in [16, 32, 40, 48, 64, 96] {
        let picture = eyedropper_cursor_picture(side);
        let (x, y) = picture.hot_spot;

        assert_eq!(picture.pixels.len(), usize::from(side).pow(2) * 4);
        let [red, green, blue, alpha] = pixel(&picture, side, (x, y));
        assert!(red < 128 && green < 128 && blue < 128, "side {side}");
        assert_eq!(alpha, 255, "side {side}");
        let gap = (side / 10).max(2);
        assert_eq!(pixel(&picture, side, (x - gap, y + gap))[3], 0);
        assert!(x < side / 4 && y > side * 3 / 4, "side {side}");
    }
}

// スポイトのカーソルの絵の黒い所は、どこも、透明な所と直に接しない。白い縁があるので、暗い背景でも形が見える。
#[test]
fn eyedropper_cursor_has_a_white_edge_around_its_black_shape() {
    let side = 32;
    let picture = eyedropper_cursor_picture(side);
    let is_black = |at| {
        let [red, _, _, alpha] = pixel(&picture, side, at);
        alpha > 200 && red < 60
    };
    let blacks: Vec<(u16, u16)> = (0..side)
        .flat_map(|y| (0..side).map(move |x| (x, y)))
        .filter(|at| is_black(*at))
        .collect();

    assert!(blacks.len() > 60);
    for (x, y) in blacks {
        for beside in [(x - 1, y), (x + 1, y), (x, y - 1), (x, y + 1)] {
            assert!(pixel(&picture, side, beside)[3] > 60, "beside {x}, {y}");
        }
    }
}

// 窓がカーソルの絵の一辺を画素で数えるとき（WindowsとLinux）は、一辺は表示の倍率が1なら32で、倍率と同じ割合で大きくなる。
#[test]
fn side_of_a_cursor_counted_in_pixels_follows_the_scale_of_the_display() {
    let side_in_pixels = |scale_factor| CursorPicture::side_at(scale_factor, CursorUnit::Pixel);

    assert_eq!([1., 1.25, 2.].map(side_in_pixels), [32, 40, 64]);
}

// 窓がカーソルの絵の一辺をポイントで数えるとき（macOS）は、一辺は表示の倍率によらず16である。
#[test]
fn side_of_a_cursor_counted_in_points_is_16_at_every_scale() {
    let side_in_points = |scale_factor| CursorPicture::side_at(scale_factor, CursorUnit::Point);

    assert_eq!([1., 1.25, 2.].map(side_in_points), [16, 16, 16]);
}

// 窓がカーソルの絵の一辺を数える単位は、macOSではポイント、WindowsとLinuxでは画素である。
#[test]
fn window_takes_the_side_of_a_cursor_in_points_only_on_macos() {
    let expected = if cfg!(target_os = "macos") {
        CursorUnit::Point
    } else {
        CursorUnit::Pixel
    };

    assert_eq!(CursorUnit::of_os(), expected);
}

// スポイトを使えないホストでは、スポイトのボタンの上で、カーソルは元の形である。
#[test]
fn disabled_eyedropper_button_does_not_show_the_hand() {
    let mut runner = opened(None);
    let button = center_of(&runner, "Eyedropper");

    move_to(&mut runner, button);

    assert_eq!(runner.cursor_icon(), CursorIcon::Default);
}

// スポイトのカーソルの絵は、左下の先端から右上へ伸びる線について、両側が同じ形である。
#[test]
fn eyedropper_cursor_is_the_same_on_both_sides_of_its_axis() {
    const SIDE: u16 = 256;
    const ROUNDING: u32 = 128;
    let picture = eyedropper_cursor_picture(SIDE);
    let side = usize::from(SIDE);
    let pixel = |x: usize, y: usize| {
        let start = (y * side + x) * 4;
        let (red, alpha) = (picture.pixels[start], picture.pixels[start + 3]);
        [u32::from(red) * u32::from(alpha) / 255, u32::from(alpha)]
    };

    for (x, y) in (0..side).flat_map(|y| (0..side).map(move |x| (x, y))) {
        let (one, other) = (pixel(x, y), pixel(side - 1 - y, side - 1 - x));
        let is_same = one
            .iter()
            .zip(other)
            .all(|(a, b)| a.abs_diff(b) <= ROUNDING);
        assert!(is_same, "({x}, {y}) {one:?} {other:?}");
    }
}

// パネルを開く色の見本の上では、カーソルは指先の形になる。見本に重なったパネルの上へ移ると、元の形に戻る。
#[test]
fn swatch_shows_the_hand_except_where_the_panel_covers_it() {
    const NARROW: (f32, f32) = (280., 480.);
    const UNCOVERED: (f64, f64) = (10., 12.);
    const COVERED: (f64, f64) = (22., 12.);
    let mut runner = opened_in(NARROW, None);

    move_to(&mut runner, UNCOVERED);
    assert_eq!(runner.cursor_icon(), CursorIcon::Pointer);

    move_to(&mut runner, COVERED);
    assert_eq!(runner.cursor_icon(), CursorIcon::Default);
}
