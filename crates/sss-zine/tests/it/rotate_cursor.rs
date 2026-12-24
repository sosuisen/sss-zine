use sss_zine::rotate_cursor_picture;

// 回転のカーソルの絵は一辺の長さの正方形で、指す点はその真ん中である。macOSの16でも、WindowsとLinuxの32や64でも同じである。
#[test]
fn hot_spot_of_the_rotate_cursor_is_the_middle_of_its_picture() {
    for side in [16, 32, 64] {
        let picture = rotate_cursor_picture(side);

        assert_eq!(picture.pixels.len(), usize::from(side).pow(2) * 4);
        assert_eq!(picture.hot_spot, (side / 2, side / 2), "side {side}");
    }
}
