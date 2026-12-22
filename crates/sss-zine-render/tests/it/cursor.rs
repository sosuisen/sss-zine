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
