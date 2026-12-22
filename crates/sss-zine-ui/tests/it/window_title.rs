use std::{cell::RefCell, rc::Rc};

use freya::prelude::*;
use sss_zine_ui::WindowTitle;
use tempfile::TempDir;

use super::file_menu::press_item;
use super::opening::saved_file;
use super::saving::{FakeDialog, press_save};
use super::sheet_view::{
    NEW_SHEET, drop_files, plain_png, press_label, start_with_title,
    write_settings_without_the_start_screen,
};
use super::text::press_add_text;
use super::waiting::settle;

type Shown = Rc<RefCell<Vec<String>>>;

fn recorded() -> (WindowTitle, Shown) {
    let shown = Shown::default();
    let titles = shown.clone();
    let title = WindowTitle::new(move |title| {
        let _window = Platform::get().current_window();
        titles.borrow_mut().push(title);
    });
    (title, shown)
}

// ファイルを開いて起動すると、窓に、そのファイルの名前のタイトルが渡る。別名で保存すると新しい名前のタイトルが、新しい台紙を作ると「sss-zine」が渡る。台紙を変えただけでは、渡らない。
#[test]
fn window_gets_each_new_title_once() {
    let dir = TempDir::new().unwrap();
    let file = saved_file(dir.path());
    let dialog = FakeDialog::answering(dir.path().join("other.zine"));
    let (title, shown) = recorded();

    let mut runner = start_with_title(dir.path(), Some(file), dialog.dialogs(), title);
    settle(&mut runner);
    assert_eq!(*shown.borrow(), ["sample.zine - sss-zine"]);

    press_add_text(&mut runner);
    settle(&mut runner);
    assert_eq!(shown.borrow().len(), 1);

    press_item(&mut runner, "別名で保存...");
    settle(&mut runner);
    assert_eq!(shown.borrow()[1..], ["other.zine - sss-zine"]);

    press_label(&mut runner, NEW_SHEET);
    press_label(&mut runner, "作成");
    settle(&mut runner);
    assert_eq!(shown.borrow()[2..], ["sss-zine"]);
}

// 台紙のない画面に画像をドロップしてできた台紙を保存すると、保存のダイアログは、画像の名前の`.zine`を既定のファイル名にして出る。窓のタイトルは、保存するまで「sss-zine」のままで、保存するとファイルの名前になる。
#[test]
fn dropped_image_names_the_save_file_and_then_the_window() {
    let dir = TempDir::new().unwrap();
    write_settings_without_the_start_screen(dir.path());
    let dialog = FakeDialog::answering(dir.path().join("sample.zine"));
    let (title, shown) = recorded();
    let mut runner = start_with_title(dir.path(), None, dialog.dialogs(), title);
    let image = plain_png(dir.path(), "sample.png", 100, [255, 0, 0]);

    drop_files(&mut runner, &[image], (512., 400.));
    settle(&mut runner);
    assert_eq!(*shown.borrow(), ["sss-zine"]);

    press_save(&mut runner);
    settle(&mut runner);
    assert_eq!(dialog.asked(), ["sample.zine"]);
    assert_eq!(*shown.borrow(), ["sss-zine", "sample.zine - sss-zine"]);
}
