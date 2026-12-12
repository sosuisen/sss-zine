use std::{fs, path::Path};

use freya::prelude::*;
use freya_testing::prelude::*;
use tempfile::TempDir;

const DIALOG_TITLE: &str = "台紙サイズ";
const CREATE: &str = "作成";
const WIDTH: &str = "横";
const INVALID: &str = "横と縦は、1pxから16384pxまでの整数で入力してください。";

fn launch(settings_dir: &Path) -> TestingRunner {
    let settings_dir = settings_dir.to_path_buf();
    let (mut runner, _) = TestingRunner::new(
        move || sss_zine::root(settings_dir.clone()),
        (1024., 768.).into(),
        |_| (),
        1.,
    );
    runner.sync_and_update();
    runner
}

fn label_center(runner: &TestingRunner, text: &str) -> Option<(f64, f64)> {
    runner.find(|node, element| {
        Label::try_downcast(element)
            .filter(|label| label.text == text)
            .map(|_| {
                let center = node.layout().area.center();
                (center.x as f64, center.y as f64)
            })
    })
}

fn has_label(runner: &TestingRunner, text: &str) -> bool {
    label_center(runner, text).is_some()
}

fn click_label(runner: &mut TestingRunner, text: &str) {
    let point = label_center(runner, text).unwrap_or_else(|| panic!("missing label: {text}"));
    runner.click_cursor(point);
    runner.sync_and_update();
}

// Types into the width field. The field stands to the right of its label.
fn type_into_width(runner: &mut TestingRunner, text: &str) {
    let (x, y) = label_center(runner, WIDTH).expect("missing the width label");
    runner.click_cursor((x + 60., y));
    runner.sync_and_update();
    runner.write_text(text);
    runner.sync_and_update();
}

fn save_last_size(settings_dir: &Path, width: u32, height: u32) {
    fs::write(
        settings_dir.join("settings.json"),
        format!(r#"{{"sheet_width": {width}, "sheet_height": {height}}}"#),
    )
    .unwrap();
}

// 起動すると、台紙サイズのダイアログが出る。台紙は、まだ表示されない。
#[test]
fn sheet_size_dialog_is_shown_at_launch() {
    let dir = TempDir::new().unwrap();

    let runner = launch(dir.path());

    assert!(has_label(&runner, DIALOG_TITLE));
    assert!(!has_label(&runner, "1200px × 1600px"));
}

// 「作成」を押すと、ダイアログが閉じ、入力されていたサイズの台紙が表示される。初めての起動では、1200px×1600pxが入力されている。
#[test]
fn create_button_closes_the_dialog_and_shows_the_sheet() {
    let dir = TempDir::new().unwrap();
    let mut runner = launch(dir.path());

    click_label(&mut runner, CREATE);

    assert!(!has_label(&runner, DIALOG_TITLE));
    assert!(has_label(&runner, "1200px × 1600px"));
}

// ダイアログには、前回のサイズが入力されている。
#[test]
fn dialog_starts_with_the_last_sheet_size() {
    let dir = TempDir::new().unwrap();
    save_last_size(dir.path(), 640, 480);
    let mut runner = launch(dir.path());

    click_label(&mut runner, CREATE);

    assert!(has_label(&runner, "640px × 480px"));
}

// 入力欄に打った数が、台紙のサイズになる。1200の後ろに0を打つと、横は12000pxになる。
#[test]
fn typed_width_becomes_the_width_of_the_sheet() {
    let dir = TempDir::new().unwrap();
    let mut runner = launch(dir.path());

    type_into_width(&mut runner, "0");
    click_label(&mut runner, CREATE);

    assert!(has_label(&runner, "12000px × 1600px"));
}

// 入力が台紙サイズとして正しくないとき、その理由が表示され、「作成」を押しても台紙は作られない。
#[test]
fn create_button_does_nothing_while_the_input_is_not_a_sheet_size() {
    let dir = TempDir::new().unwrap();
    let mut runner = launch(dir.path());

    type_into_width(&mut runner, "abc");
    assert!(has_label(&runner, INVALID));
    click_label(&mut runner, CREATE);

    assert!(has_label(&runner, DIALOG_TITLE));
    assert!(!dir.path().join("settings.json").exists());
}

// 入力が正しい間は、正しくない理由は表示されない。
#[test]
fn no_reason_is_shown_while_the_input_is_a_sheet_size() {
    let dir = TempDir::new().unwrap();

    let runner = launch(dir.path());

    assert!(!has_label(&runner, INVALID));
}
