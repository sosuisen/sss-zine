use sss_zine::rotate_cursor_picture;

fn middle_of_the_drawing(pixels: &[u8], side: u16) -> (u16, u16) {
    let drawn: Vec<(u16, u16)> = (0..side)
        .flat_map(|y| (0..side).map(move |x| (x, y)))
        .filter(|&(x, y)| pixels[(usize::from(y) * usize::from(side) + usize::from(x)) * 4 + 3] > 0)
        .collect();
    let middle = |along: fn(&(u16, u16)) -> u16| {
        let low = drawn.iter().map(along).min().unwrap();
        let high = drawn.iter().map(along).max().unwrap();
        (low + high).div_ceil(2)
    };
    (middle(|at| at.0), middle(|at| at.1))
}

// 回転のカーソルの絵は一辺の長さの正方形で、指す点は、macOSの16でもWindowsとLinuxの32や64でも、描いた形の真ん中である。
#[test]
fn hot_spot_of_the_rotate_cursor_is_the_middle_of_its_drawing() {
    for side in [16, 32, 64] {
        let picture = rotate_cursor_picture(side);
        let (x, y) = picture.hot_spot;
        let (middle_x, middle_y) = middle_of_the_drawing(&picture.pixels, side);

        assert_eq!(
            picture.pixels.len(),
            usize::from(side).pow(2) * 4,
            "side {side}"
        );
        assert!(x.abs_diff(middle_x) <= 1, "side {side}: {x} {middle_x}");
        assert!(y.abs_diff(middle_y) <= 1, "side {side}: {y} {middle_y}");
    }
}
