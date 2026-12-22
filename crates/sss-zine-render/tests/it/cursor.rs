use sss_zine_render::rotate_cursor_pixels;

fn pixel(pixels: &[u8], side: u16, (x, y): (u16, u16)) -> [u8; 4] {
    let at = (usize::from(y) * usize::from(side) + usize::from(x)) * 4;
    pixels[at..at + 4]
        .try_into()
        .expect("a pixel has four bytes")
}

fn count(pixels: &[u8], wanted: fn([u8; 4]) -> bool) -> usize {
    pixels
        .as_chunks::<4>()
        .0
        .iter()
        .filter(|rgba| wanted(**rgba))
        .count()
}

fn covered_area(pixels: &[u8]) -> f64 {
    pixels
        .as_chunks::<4>()
        .0
        .iter()
        .map(|rgba| f64::from(rgba[3]) / 255.)
        .sum()
}

fn is_opaque_black(rgba: [u8; 4]) -> bool {
    rgba == [0, 0, 0, 255]
}

fn is_opaque_white(rgba: [u8; 4]) -> bool {
    rgba == [255, 255, 255, 255]
}

// 回転のカーソルの絵は、一辺の画素の数の2乗の、4バイトずつの画素である。
#[test]
fn rotate_cursor_has_four_bytes_for_each_pixel_of_the_square() {
    assert_eq!(rotate_cursor_pixels(32).len(), 32 * 32 * 4);
    assert_eq!(rotate_cursor_pixels(48).len(), 48 * 48 * 4);
}

// 回転のカーソルの絵は、黒い矢印を白い縁が囲み、隅は透明である。
#[test]
fn rotate_cursor_is_a_black_arrow_with_a_white_edge_on_a_clear_square() {
    let pixels = rotate_cursor_pixels(32);

    assert!(count(&pixels, is_opaque_black) > 40);
    assert!(count(&pixels, is_opaque_white) > 40);
    for corner in [(0, 0), (31, 0), (0, 31), (31, 31)] {
        assert_eq!(pixel(&pixels, 32, corner)[3], 0);
    }
}

// 回転のカーソルの絵は、一辺を2倍にすると、同じ形が2倍の大きさで描かれる。
#[test]
fn rotate_cursor_of_twice_the_side_draws_the_same_shape_twice_as_large() {
    let small = rotate_cursor_pixels(32);
    let large = rotate_cursor_pixels(64);

    let ratio = covered_area(&large) / covered_area(&small);
    assert!((3.5..4.5).contains(&ratio), "{ratio}");
    for y in 0..32 {
        for x in 0..32 {
            if is_opaque_black(pixel(&small, 32, (x, y))) {
                assert_eq!(pixel(&large, 64, (x * 2, y * 2))[3], 255, "at ({x}, {y})");
            }
        }
    }
}

fn covered_rows(pixels: &[u8], side: u16) -> (u16, u16) {
    let rows: Vec<u16> = (0..side)
        .filter(|&y| (0..side).any(|x| pixel(pixels, side, (x, y))[3] >= 128))
        .collect();
    (rows[0], rows[rows.len() - 1])
}

// 回転のカーソルの絵は、どの行でも、左半分と右半分が同じだけ塗られている。
#[test]
fn rotate_cursor_covers_each_row_as_much_on_the_left_as_on_the_right() {
    let pixels = rotate_cursor_pixels(32);

    for y in 0..32 {
        let half = |xs: std::ops::Range<u16>| -> i32 {
            xs.map(|x| i32::from(pixel(&pixels, 32, (x, y))[3])).sum()
        };
        let (left, right) = (half(0..16), half(16..32));
        assert!((left - right).abs() <= 128, "row {y}: {left} and {right}");
    }
}

// 回転のカーソルの絵は、上下の真ん中に描かれ、上下に絵の半分ほどの幅を持つ。カーソルの指す所は、絵の真ん中である。
#[test]
fn rotate_cursor_is_drawn_around_the_middle_row() {
    let (top, bottom) = covered_rows(&rotate_cursor_pixels(32), 32);

    assert!(
        (f32::from(top + bottom) / 2. - 15.5).abs() <= 1.5,
        "{top}..{bottom}"
    );
    assert!((13..=20).contains(&(bottom - top)), "{top}..{bottom}");
}

// 回転のカーソルの矢印は、真ん中の列で上に膨らんだ黒い弧で、弧の下の真ん中は透明である。
#[test]
fn rotate_cursor_arcs_up_over_a_clear_middle() {
    let pixels = rotate_cursor_pixels(32);

    assert!(is_opaque_black(pixel(&pixels, 32, (15, 11))));
    assert!(is_opaque_black(pixel(&pixels, 32, (16, 11))));
    for y in 15..=24 {
        assert_eq!(pixel(&pixels, 32, (15, y))[3], 0, "at (15, {y})");
    }
}

// 回転のカーソルの弧は、切れ目なく、左右の矢じりにつながる。
#[test]
fn rotate_cursor_arc_meets_both_arrow_heads() {
    let pixels = rotate_cursor_pixels(32);

    for at in [(8, 15), (23, 15)] {
        assert!(is_dark(pixel(&pixels, 32, at)), "at {at:?}");
    }
}

fn is_dark(rgba: [u8; 4]) -> bool {
    rgba[0] < 60 && rgba[3] > 200
}

fn is_light(rgba: [u8; 4]) -> bool {
    rgba[0] > 200 && rgba[3] > 200
}

// 回転のカーソルの矢じりは、左右の下の外側を向き、先にも白い縁がある。
#[test]
fn rotate_cursor_heads_point_down_and_out_with_a_white_edge_at_their_tips() {
    let pixels = rotate_cursor_pixels(32);

    for (tip, beyond) in [((5, 21), (4, 23)), ((26, 21), (27, 23))] {
        assert!(is_dark(pixel(&pixels, 32, tip)), "at {tip:?}");
        assert!(is_light(pixel(&pixels, 32, beyond)), "at {beyond:?}");
    }
}

// 回転のカーソルの矢じりは、弧の線より、外側にも内側にも広い。
#[test]
fn rotate_cursor_heads_are_wider_than_the_arc_on_both_sides() {
    let pixels = rotate_cursor_pixels(32);

    for corner in [(3, 14), (10, 17), (21, 17), (28, 14)] {
        assert!(is_dark(pixel(&pixels, 32, corner)), "at {corner:?}");
    }
}
