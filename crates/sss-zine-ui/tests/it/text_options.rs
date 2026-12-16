use tempfile::TempDir;

use super::format_dialog::is_dialog_shown;
use super::saving::{FakeDialog, show};
use super::text::add_sample_text;

// テキストオブジェクトを足すと、「文字の書式」のダイアログが、ボタンを押さなくても出る。足す前は、出ていない。
#[test]
fn adding_a_text_object_shows_the_dialog() {
    let dir = TempDir::new().unwrap();
    let mut runner = show(&dir, &FakeDialog::default());
    assert!(!is_dialog_shown(&runner));

    add_sample_text(&mut runner);

    assert!(is_dialog_shown(&runner));
}
