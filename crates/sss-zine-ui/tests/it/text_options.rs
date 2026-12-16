use tempfile::TempDir;

use super::format_dialog::{close_dialog, is_dialog_shown, press_deselect};
use super::saving::{FakeDialog, show};
use super::selection::click_item;
use super::sheet_view::{drop_files, png, sheet_area};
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

// 画像を選択している間は、「文字の書式」のダイアログは出ない。テキストオブジェクトを選んだ後に画像をドロップして、画像が選択されたときも、消える。
#[test]
fn dialog_is_not_shown_while_an_image_is_selected() {
    let dir = TempDir::new().unwrap();
    let mut runner = show(&dir, &FakeDialog::default());
    add_sample_text(&mut runner);
    let file = png(dir.path(), "sample.png", 40, 40);
    let at = sheet_area(&runner).center();

    drop_files(&mut runner, &[file], at);

    assert!(!is_dialog_shown(&runner));
}

// 閉じたダイアログは、別のテキストオブジェクトを選択すると、また出る。上の項目が、後から足したテキストオブジェクトである。
#[test]
fn closed_dialog_is_shown_again_when_another_text_object_is_selected() {
    let dir = TempDir::new().unwrap();
    let mut runner = show(&dir, &FakeDialog::default());
    add_sample_text(&mut runner);
    add_sample_text(&mut runner);
    close_dialog(&mut runner);
    assert!(!is_dialog_shown(&runner));

    click_item(&mut runner, 1);

    assert!(is_dialog_shown(&runner));
}

// 閉じたダイアログは、同じテキストオブジェクトを選択したまま文字を打っても、出ない。選択を外して、同じテキストオブジェクトを選び直すと、また出る。
#[test]
fn closed_dialog_stays_closed_until_the_text_object_is_selected_again() {
    let dir = TempDir::new().unwrap();
    let mut runner = show(&dir, &FakeDialog::default());
    add_sample_text(&mut runner);
    close_dialog(&mut runner);

    runner.write_text("あ");
    runner.sync_and_update();
    assert!(!is_dialog_shown(&runner));
    press_deselect(&mut runner);
    click_item(&mut runner, 0);

    assert!(is_dialog_shown(&runner));
}
