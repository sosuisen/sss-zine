use std::path::Path;

use freya_testing::prelude::*;
use tempfile::TempDir;

use super::sheet_view::{label_area, start};

const WINDOW: (f32, f32) = (1024., 768.);

pub(super) fn start_in_english(settings_dir: &Path) -> TestingRunner {
    std::fs::write(settings_dir.join("settings.json"), r#"{"language": "en"}"#).unwrap();
    let mut runner = start(settings_dir, WINDOW, 1.);
    runner.sync_and_update();
    runner
}

pub(super) fn has_label(runner: &TestingRunner, text: &str) -> bool {
    label_area(runner, |label| label == text).is_some()
}

// 設定の言語が英語なら、スタートアップダイアログのボタンは英語である。
#[test]
fn start_up_dialog_is_in_english_when_the_language_is_english() {
    let dir = TempDir::new().unwrap();

    let runner = start_in_english(dir.path());

    assert!(has_label(&runner, "New"));
    assert!(has_label(&runner, "Open a saved file"));
    assert!(!has_label(&runner, "新規作成"));
}
