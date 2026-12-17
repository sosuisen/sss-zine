use sss_zine::{DEFAULT_WINDOW_SIZE, window_size};
use sss_zine_core::WindowSize;

const LARGE_SCREEN: Option<(f64, f64)> = Some((3840., 2160.));

fn kept(width: f32, height: f32) -> Option<WindowSize> {
    Some(WindowSize::new(width, height).unwrap())
}

// 覚えた大きさがなければ、窓は既定の大きさで開く。
#[test]
fn window_opens_with_the_default_size_without_a_kept_size() {
    assert_eq!(window_size(None, LARGE_SCREEN), DEFAULT_WINDOW_SIZE);
}

// 覚えた大きさがあれば、窓はその大きさで開く。端数も、そのまま使う。
#[test]
fn window_opens_with_the_kept_size() {
    assert_eq!(
        window_size(kept(800.5, 600.25), LARGE_SCREEN),
        (800.5, 600.25)
    );
}

// 覚えた大きさが画面の9割より大きければ、はみ出す辺だけを、画面の辺の9割の長さに縮める。タイトルバーと、タスクバーやDockの分を空けるためである。
#[test]
fn kept_size_larger_than_most_of_the_screen_shrinks_to_most_of_the_screen() {
    let screen = Some((1280., 720.));

    assert_eq!(window_size(kept(2000., 600.), screen), (1152., 600.));
    assert_eq!(window_size(kept(1000., 900.), screen), (1000., 648.));
    assert_eq!(window_size(kept(1152., 648.), screen), (1152., 648.));
}

// 既定の大きさも、画面の9割より大きければ、画面の9割に収める。
#[test]
fn default_size_larger_than_most_of_the_screen_shrinks_to_most_of_the_screen() {
    assert_eq!(window_size(None, Some((800., 600.))), (720., 540.));
}

// 画面の大きさが分からないときは、覚えた大きさをそのまま使う。
#[test]
fn kept_size_is_used_as_it_is_when_the_screen_is_unknown() {
    assert_eq!(window_size(kept(5000., 4000.), None), (5000., 4000.));
}
