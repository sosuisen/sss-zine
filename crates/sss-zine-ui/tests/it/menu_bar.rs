use sss_zine_ui::{AppExit, MenuBar};
use tempfile::TempDir;

use super::leaving::has_label;
use super::sheet_view::{cancelled_dialogs, show_sheet_with_menu_bar};

const FILE: &str = "ファイル";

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
