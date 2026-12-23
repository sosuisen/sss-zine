use std::{cell::Cell, path::Path, rc::Rc, time::Duration};

use freya::prelude::*;
use freya_testing::prelude::*;
use sss_zine_core::{Model, WindowSize};
use sss_zine_infra::Infra;
use sss_zine_ui::WindowFrame;
use tempfile::TempDir;

use super::sheet_view::start_with_frame;
use super::waiting::wait_until;

const WINDOW: (f32, f32) = (1000., 700.);
const LONGER_THAN_THE_WAIT: Duration = Duration::from_secs(1);
const STEP: Duration = Duration::from_millis(20);

fn kept_window_size(settings_dir: &Path) -> Option<WindowSize> {
    Model::new(Infra::new(settings_dir).read_settings().as_deref()).window_size()
}

pub(super) fn resize_window(runner: &mut TestingRunner, (width, height): (f32, f32)) {
    runner.run_in(|| {
        let mut root_size = Platform::get().current_window().root_size;
        let mut size = *root_size.peek();
        size.width = width;
        size.height = height;
        root_size.set(size);
    });
}

fn frame_of_the_window(asked: Rc<Cell<u32>>) -> WindowFrame {
    WindowFrame::new(move || {
        asked.set(asked.get() + 1);
        let size = *Platform::get().current_window().root_size.peek();
        async move { Some((size.width, size.height)) }
    })
}

// 窓の大きさが変わると、その大きさが設定のファイルに書かれる。台紙がなく、スタートアップダイアログが出ているときでも書かれる。
#[test]
fn resized_window_is_written_to_the_settings() {
    let dir = TempDir::new().unwrap();
    let mut runner = start_with_frame(dir.path(), WINDOW, frame_of_the_window(Rc::default()));

    resize_window(&mut runner, (900.5, 650.));

    let resized = WindowSize::new(900.5, 650.).unwrap();
    wait_until(&mut runner, "the resized window in the settings", |_| {
        kept_window_size(dir.path()) == Some(resized)
    });
}

// 大きさが続けて変わるときは、変わり終えてから、窓に1度だけ大きさを聞き、最後の大きさだけを書く。
#[test]
fn window_resized_again_and_again_is_asked_once_after_the_last_size() {
    let dir = TempDir::new().unwrap();
    let asked = Rc::new(Cell::new(0));
    let mut runner = start_with_frame(dir.path(), WINDOW, frame_of_the_window(asked.clone()));

    for width in [900., 880., 860.] {
        resize_window(&mut runner, (width, 650.));
        runner.poll(STEP, Duration::from_millis(100));
    }
    let last = WindowSize::new(860., 650.).unwrap();
    wait_until(&mut runner, "the last size in the settings", |_| {
        kept_window_size(dir.path()) == Some(last)
    });
    runner.poll(STEP, LONGER_THAN_THE_WAIT);

    assert_eq!(asked.get(), 1);
}

// 起動しただけでは、窓の大きさは設定のファイルに書かれない。画面に収めて開いた大きさで、覚えた大きさを書き換えないためである。
#[test]
fn launching_writes_no_window_size() {
    let dir = TempDir::new().unwrap();
    let asked = Rc::new(Cell::new(0));
    let mut runner = start_with_frame(dir.path(), WINDOW, frame_of_the_window(asked.clone()));

    runner.poll(STEP, LONGER_THAN_THE_WAIT);

    assert_eq!(asked.get(), 0);
    assert_eq!(kept_window_size(dir.path()), None);
}

// 最大化しているときのように、窓が自分の大きさを見せていないときは、大きさが変わっても、設定のファイルに書かれない。
#[test]
fn window_that_shows_no_size_of_its_own_is_not_written_to_the_settings() {
    let dir = TempDir::new().unwrap();
    let asked = Rc::new(Cell::new(0));
    let counted = asked.clone();
    let frame = WindowFrame::new(move || {
        counted.set(counted.get() + 1);
        async { None }
    });
    let mut runner = start_with_frame(dir.path(), WINDOW, frame);

    resize_window(&mut runner, (1920., 1080.));
    wait_until(&mut runner, "the window to be asked", |_| asked.get() == 1);
    runner.poll(STEP, Duration::from_millis(100));

    assert_eq!(kept_window_size(dir.path()), None);
}
