use std::time::Duration;

use freya_testing::prelude::*;
use sss_zine_ui::{AppExit, MenuBar, MenuCommand};
use tempfile::TempDir;

use super::leaving::has_label;
use super::sheet_view::{cancelled_dialogs, show_sheet_with_menu_bar, start_with_menu_bar};

const FILE: &str = "ファイル";
const SHEET_SIZE: &str = "台紙サイズ";

fn press(runner: &mut TestingRunner, menu_bar: &MenuBar, command: MenuCommand) {
    menu_bar.press(command);
    runner.poll_n(Duration::from_millis(1), 3);
}

fn show_sheet(dir: &TempDir, menu_bar: &MenuBar) -> TestingRunner {
    show_sheet_with_menu_bar(
        dir.path(),
        cancelled_dialogs(),
        AppExit::new(|| ()),
        menu_bar.clone(),
    )
}

// メニューバーがあるとき、ウィンドウにファイルのメニューの行がない。
#[test]
fn window_has_no_file_menu_with_a_menu_bar() {
    let dir = TempDir::new().unwrap();
    let runner = show_sheet_with_menu_bar(
        dir.path(),
        cancelled_dialogs(),
        AppExit::new(|| ()),
        MenuBar::new(),
    );

    assert!(!has_label(&runner, FILE));
}

// 台紙を作る前に、メニューバーの「新規...」で、台紙サイズのダイアログが出る。
#[test]
fn new_item_of_the_menu_bar_shows_the_size_dialog_before_the_sheet() {
    let dir = TempDir::new().unwrap();
    let menu_bar = MenuBar::new();
    let mut runner = start_with_menu_bar(
        dir.path(),
        cancelled_dialogs(),
        AppExit::new(|| ()),
        menu_bar.clone(),
    );
    assert!(!has_label(&runner, SHEET_SIZE));

    press(&mut runner, &menu_bar, MenuCommand::New);

    assert!(has_label(&runner, SHEET_SIZE));
}
