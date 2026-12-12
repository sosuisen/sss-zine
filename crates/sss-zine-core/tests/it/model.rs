use std::fs;

use sss_zine_core::{Event, Model, SheetSize};
use tempfile::TempDir;

fn size(width: u32, height: u32) -> SheetSize {
    SheetSize::parse(&width.to_string(), &height.to_string()).unwrap()
}

// アプリは、台紙がない状態で始まる。
#[test]
fn model_starts_without_a_sheet() {
    let dir = TempDir::new().unwrap();

    let model = Model::new(dir.path());

    assert!(model.sheet().is_none());
}

// 台紙を作るイベントで、指定のサイズの台紙が作られる。
#[test]
fn create_sheet_event_makes_a_sheet_of_the_given_size() {
    let dir = TempDir::new().unwrap();
    let mut model = Model::new(dir.path());

    model.handle(Event::CreateSheet(size(800, 600)));

    assert_eq!(model.sheet().unwrap().size(), size(800, 600));
}

// 台紙があるときに台紙を作るイベントが届くと、panicする。台紙を作れるのは、起動のときの1回だけである。
#[test]
#[should_panic]
fn create_sheet_event_panics_when_a_sheet_exists() {
    let dir = TempDir::new().unwrap();
    let mut model = Model::new(dir.path());
    model.handle(Event::CreateSheet(size(800, 600)));

    model.handle(Event::CreateSheet(size(800, 600)));
}

// 初めての起動では、前回のサイズは、最初の規定値であるA4(144dpi)の1192px×1684pxである。
#[test]
fn last_sheet_size_is_the_default_on_the_first_launch() {
    let dir = TempDir::new().unwrap();

    let model = Model::new(dir.path());

    assert_eq!(model.last_sheet_size(), size(1192, 1684));
}

// 台紙を作ると、そのサイズが設定のフォルダーに保存され、次の起動で読まれる。
#[test]
fn created_sheet_size_is_read_on_the_next_launch() {
    let dir = TempDir::new().unwrap();
    let mut first = Model::new(dir.path());
    first.handle(Event::CreateSheet(size(640, 480)));

    let second = Model::new(dir.path());

    assert_eq!(second.last_sheet_size(), size(640, 480));
}

// 設定のフォルダーがまだないときは、台紙を作るときに作られる。
#[test]
fn settings_folder_is_made_when_it_does_not_exist() {
    let dir = TempDir::new().unwrap();
    let settings_dir = dir.path().join("deep").join(".sss-zine");
    let mut first = Model::new(&settings_dir);
    first.handle(Event::CreateSheet(size(640, 480)));

    let second = Model::new(&settings_dir);

    assert_eq!(second.last_sheet_size(), size(640, 480));
}

// 設定のファイルが壊れているとき、または台紙サイズとして正しくない値を持つときは、既定の値になる。
#[test]
fn broken_settings_file_gives_the_default_size() {
    for content in [
        "not json",
        "{}",
        r#"{"sheet_width": 0, "sheet_height": 100}"#,
        r#"{"sheet_width": 100, "sheet_height": 99999}"#,
        r#"{"sheet_width": "wide", "sheet_height": 100}"#,
    ] {
        let dir = TempDir::new().unwrap();
        fs::write(dir.path().join("settings.json"), content).unwrap();

        let model = Model::new(dir.path());

        assert_eq!(model.last_sheet_size(), size(1192, 1684), "{content}");
    }
}

// 設定を保存できなくても、台紙は作られる。前回のサイズは、入力の手間を省くだけのものだからである。
#[test]
fn sheet_is_made_even_when_the_settings_cannot_be_saved() {
    let dir = TempDir::new().unwrap();
    // A file stands where the settings folder should be.
    let blocked = dir.path().join("blocked");
    fs::write(&blocked, "").unwrap();
    let mut model = Model::new(&blocked);

    model.handle(Event::CreateSheet(size(800, 600)));

    assert_eq!(model.sheet().unwrap().size(), size(800, 600));
}
