use std::fs;

use freya_testing::prelude::*;
use sss_zine_core::{MAX_SAVE_FILE_SIZE, read_zine};
use tempfile::TempDir;

use super::background_image::is_disabled;
use super::leaving::discard_question;
use super::saving::{FakeDialog, press_save, says_that_the_save_failed, show};
use super::sheet_size_dialog::{mouse_at, press_down, send_in_one_batch};
use super::sheet_view::label_area;
use super::text::{add_sample_text, click, press_add_text};

const SAVE: &str = "保存";
const OPEN: &str = "開く";

fn objects_in(path: &std::path::Path) -> usize {
    read_zine(&fs::read(path).unwrap(), MAX_SAVE_FILE_SIZE)
        .unwrap()
        .objects()
        .len()
}

// 台紙を作った直後は、「保存」を押せる。まだファイルがないためである。
#[test]
fn save_button_can_be_pressed_on_a_new_sheet() {
    let dir = TempDir::new().unwrap();
    let runner = show(&dir, &FakeDialog::default());

    assert!(!is_disabled(&runner, SAVE));
}

// 保存に成功すると、「保存」は押せなくなる。成功の知らせの文字は出ない。
#[test]
fn save_button_cannot_be_pressed_after_a_save() {
    let dir = TempDir::new().unwrap();
    let dialog = FakeDialog::answering(dir.path().join("sample.zine"));
    let mut runner = show(&dir, &dialog);

    press_save(&mut runner);

    assert!(is_disabled(&runner, SAVE));
    assert!(!says_that_the_save_failed(&runner));
}

// 保存した後でテキストオブジェクトを足すと、「保存」は、また押せるようになる。
#[test]
fn change_after_a_save_makes_the_save_button_pressable() {
    let dir = TempDir::new().unwrap();
    let dialog = FakeDialog::answering(dir.path().join("sample.zine"));
    let mut runner = show(&dir, &dialog);
    press_save(&mut runner);

    press_add_text(&mut runner);

    assert!(!is_disabled(&runner, SAVE));
}

// 一度保存した台紙で「保存」を押すと、ダイアログを出さずに、同じファイルに上書きで保存される。
#[test]
fn second_save_writes_over_the_file_without_a_dialog() {
    let dir = TempDir::new().unwrap();
    let path = dir.path().join("sample.zine");
    let dialog = FakeDialog::answering(path.clone());
    let mut runner = show(&dir, &dialog);
    press_save(&mut runner);
    assert_eq!(objects_in(&path), 0);
    add_sample_text(&mut runner);

    press_save(&mut runner);

    assert_eq!(dialog.asked().len(), 1);
    assert_eq!(objects_in(&path), 1);
    assert!(is_disabled(&runner, SAVE));
}

// 保存したファイルを開いた直後は、「保存」を押せない。
#[test]
fn save_button_cannot_be_pressed_after_opening_a_file() {
    let dir = TempDir::new().unwrap();
    let path = dir.path().join("sample.zine");
    let dialog = FakeDialog::answering(path.clone());
    let mut runner = show(&dir, &dialog);
    press_save(&mut runner);
    press_add_text(&mut runner);
    dialog.open(Some(path));

    let open = label_area(&runner, |text| text == OPEN).expect("missing the open button");
    click(&mut runner, open.center());
    discard_question(&mut runner);
    runner.sync_and_update();

    assert!(is_disabled(&runner, SAVE));
}

// 上書きの保存に失敗すると、「保存できませんでした」と表示され、「保存」は押せるままである。
#[test]
fn failed_write_over_the_file_keeps_the_save_button_pressable() {
    let dir = TempDir::new().unwrap();
    let folder = dir.path().join("folder");
    fs::create_dir(&folder).unwrap();
    let dialog = FakeDialog::answering(folder.join("sample.zine"));
    let mut runner = show(&dir, &dialog);
    press_save(&mut runner);
    fs::remove_dir_all(&folder).unwrap();
    press_add_text(&mut runner);

    press_save(&mut runner);

    assert!(says_that_the_save_failed(&runner));
    assert!(!is_disabled(&runner, SAVE));
    assert_eq!(dialog.asked().len(), 1);
}

// 上書きの「保存」を、描き直す前に2回まとめて押しても、止まらず、足したテキストオブジェクトがファイルに保存され、「保存」は押せなくなる。書いた回数は、ファイルの中身では見分けられないので、確かめない。
#[test]
fn pressing_save_twice_before_a_redraw_does_not_panic() {
    let dir = TempDir::new().unwrap();
    let path = dir.path().join("sample.zine");
    let dialog = FakeDialog::answering(path.clone());
    let mut runner = show(&dir, &dialog);
    press_save(&mut runner);
    add_sample_text(&mut runner);
    press_down(&mut runner, SAVE);
    let up = (0..2)
        .map(|_| mouse_at(&runner, MouseEventName::MouseUp, SAVE))
        .collect();

    send_in_one_batch(&mut runner, up);

    assert_eq!(objects_in(&path), 1);
    assert!(is_disabled(&runner, SAVE));
}

// 保存した後でテキストオブジェクトの文字を変え、元の文字に戻すと、「保存」は、また押せなくなる。
#[test]
fn change_back_to_the_saved_sheet_makes_the_save_button_unpressable() {
    let dir = TempDir::new().unwrap();
    let dialog = FakeDialog::answering(dir.path().join("sample.zine"));
    let mut runner = show(&dir, &dialog);
    add_sample_text(&mut runner);
    press_save(&mut runner);
    runner.write_text("a");
    runner.sync_and_update();
    assert!(!is_disabled(&runner, SAVE));

    runner.press_key(Key::Named(NamedKey::Backspace));
    runner.sync_and_update();

    assert!(is_disabled(&runner, SAVE));
}
