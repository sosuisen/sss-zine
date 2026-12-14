use std::time::Duration;

use freya::prelude::*;
use freya_testing::prelude::*;
use tempfile::TempDir;

use super::SHORTCUT_KEY;
use super::saving::{FakeDialog, show};

fn press_s(runner: &mut TestingRunner, modifiers: Modifiers) {
    runner.send_event(PlatformEvent::Keyboard {
        name: KeyboardEventName::KeyDown,
        key: Key::Character("s".to_owned()),
        code: Code::KeyS,
        modifiers,
    });
    runner.poll_n(Duration::from_millis(1), 3);
}

// メニューバーがないとき、Ctrl+S（macOSではCmd+S）で、台紙を保存する。
#[test]
fn shortcut_key_and_s_save_the_sheet() {
    let dir = TempDir::new().unwrap();
    let path = dir.path().join("sample.zine");
    let dialog = FakeDialog::answering(path.clone());
    let mut runner = show(&dir, &dialog);

    press_s(&mut runner, SHORTCUT_KEY);

    assert!(path.exists());
}
