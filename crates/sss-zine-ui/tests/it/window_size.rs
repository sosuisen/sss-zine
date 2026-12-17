use std::path::Path;

use freya::prelude::*;
use freya_testing::prelude::*;
use sss_zine_core::{Model, WindowSize};
use sss_zine_infra::Infra;
use sss_zine_ui::WindowFrame;
use tempfile::TempDir;

use super::sheet_view::start_with_frame;
use super::waiting::{settle, wait_until};

const WINDOW: (f32, f32) = (1000., 700.);

fn kept_window_size(settings_dir: &Path) -> Option<WindowSize> {
    Model::new(Infra::new(settings_dir).read_settings().as_deref()).window_size()
}

fn resize_window(runner: &mut TestingRunner, (width, height): (f32, f32)) {
    runner.run_in(|| {
        let mut root_size = Platform::get().current_window().root_size;
        let mut size = *root_size.peek();
        size.width = width;
        size.height = height;
        root_size.set(size);
    });
}

// 窓の大きさが変わると、その論理の大きさが設定のファイルに書かれる。台紙がなく、スタートアップダイアログが出ているときでも書かれる。
#[test]
fn resized_window_is_written_to_the_settings() {
    let dir = TempDir::new().unwrap();
    let mut runner = start_with_frame(dir.path(), WINDOW, WindowFrame::new(|| async { true }));

    resize_window(&mut runner, (900.5, 650.));

    let resized = WindowSize::new(900.5, 650.).unwrap();
    wait_until(&mut runner, "the resized window in the settings", |_| {
        kept_window_size(dir.path()) == Some(resized)
    });
}

// 最大化しているときのように、窓が自分の大きさを見せていないときは、大きさが変わっても、設定のファイルに書かれない。
#[test]
fn window_that_shows_no_size_of_its_own_is_not_written_to_the_settings() {
    let dir = TempDir::new().unwrap();
    let mut runner = start_with_frame(dir.path(), WINDOW, WindowFrame::new(|| async { false }));

    resize_window(&mut runner, (1920., 1080.));
    settle(&mut runner);

    assert_eq!(kept_window_size(dir.path()), None);
}
