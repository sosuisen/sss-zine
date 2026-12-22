use std::{
    fs,
    io::{Cursor, Write},
    path::{Path, PathBuf},
};

use freya::prelude::*;
use freya_testing::prelude::*;
use sss_zine_dispatcher::Dispatcher;
use sss_zine_infra::Infra;
use sss_zine_ui::{AppExit, Clock, FileDialogs, FontFamilies, MenuBar, MenuCommand};
use tempfile::TempDir;
use zip::{CompressionMethod, ZipWriter, write::SimpleFileOptions};

use super::language::{in_each_language, tr};
use super::saving::FakeDialog;
use super::sheet_view::{FONT_FAMILIES, cancelled_dialogs, label_area};
use super::text::click;
use super::waiting::settle;

pub(super) const MISSING: &str = "No Such Font Sample";
const OTHER_MISSING: &str = "Another Missing Sample";
const SHEET_SIZE: &str = "台紙サイズ";

pub(super) fn file_with_fonts(dir: &Path, fonts: &[&str]) -> PathBuf {
    named_file_with_fonts(dir, "fonts.zine", fonts)
}

fn named_file_with_fonts(dir: &Path, name: &str, fonts: &[&str]) -> PathBuf {
    let objects: Vec<String> = fonts
        .iter()
        .map(|family| {
            format!(
                r#"{{"type": "text", "x": 0, "y": 0, "width": 400, "height": 100, "font_size": 32, "font_family": "{family}", "text": "文字"}}"#
            )
        })
        .collect();
    let manifest = format!(
        r#"{{"version": 1, "sheet": {{"width": 600, "height": 400}}, "objects": [{}]}}"#,
        objects.join(",")
    );
    let mut zip = ZipWriter::new(Cursor::new(Vec::new()));
    let options = SimpleFileOptions::default().compression_method(CompressionMethod::Stored);
    zip.start_file("manifest.json", options).unwrap();
    zip.write_all(manifest.as_bytes()).unwrap();
    let path = dir.join(name);
    fs::write(&path, zip.finish().unwrap().into_inner()).unwrap();
    path
}

pub(super) fn started_with(settings_dir: &Path, file: PathBuf) -> TestingRunner {
    launched(settings_dir, file, cancelled_dialogs(), None)
}

fn started_with_menu_bar(settings_dir: &Path, file: PathBuf, menu_bar: MenuBar) -> TestingRunner {
    launched(settings_dir, file, cancelled_dialogs(), Some(menu_bar))
}

fn launched(
    settings_dir: &Path,
    file: PathBuf,
    dialogs: FileDialogs,
    menu_bar: Option<MenuBar>,
) -> TestingRunner {
    let dispatcher = Dispatcher::new(Infra::new(settings_dir))
        .with_os_language(Some(tr("ja-JP", "en-US").to_owned()))
        .with_font_families(FONT_FAMILIES.map(str::to_owned).to_vec());
    let store = dispatcher.start_with(Some(file));
    let families = FontFamilies::new(FONT_FAMILIES.map(str::to_owned));
    let (mut runner, ()) = TestingRunner::new(
        move || {
            sss_zine_ui::root(
                store.clone(),
                dispatcher.clone(),
                dialogs.clone(),
                families.clone(),
                Clock::system(),
                AppExit::platform(),
                menu_bar.clone(),
            )
        },
        (1024., 768.).into(),
        |_| (),
        1.,
    );
    runner.animation_clock().disable();
    runner.sync_and_update();
    runner.sync_and_update();
    runner
}

pub(super) fn notice(runner: &TestingRunner) -> bool {
    label_area(runner, |text| {
        text == tr(
            "このファイルの次のフォントは、このパソコンにありません。文字は、既定のフォントで表示します。",
            "This computer does not have these fonts of the file. Their text is shown in the default font.",
        )
    })
    .is_some()
}

fn shown(runner: &TestingRunner, name: &str) -> usize {
    runner
        .find_many(|_, element| {
            Label::try_downcast(element)
                .is_some_and(|label| label.text == name)
                .then_some(())
        })
        .len()
}

// 機械にないフォントのあるファイルを開くと、ダイアログが出て、ないフォントの名前を、1回ずつ並べる。機械にあるフォントの名前は出ない。「OK」を押すと、ダイアログは閉じる。
#[test]
fn opened_file_with_missing_fonts_shows_their_names_until_ok_is_pressed() {
    in_each_language(|| {
        let dir = TempDir::new().unwrap();
        let file = file_with_fonts(
            dir.path(),
            &[MISSING, FONT_FAMILIES[0], MISSING, OTHER_MISSING],
        );
        let mut runner = started_with(dir.path(), file);

        assert!(notice(&runner));
        assert_eq!(shown(&runner, MISSING), 1);
        assert_eq!(shown(&runner, OTHER_MISSING), 1);
        assert_eq!(shown(&runner, FONT_FAMILIES[0]), 0);

        let ok = label_area(&runner, |text| text == "OK").expect("missing the OK button");
        click(&mut runner, ok.center());

        assert!(!notice(&runner));
        assert_eq!(shown(&runner, MISSING), 0);
    });
}

// ないフォントのダイアログは、Escapeでも閉じる。
#[test]
fn escape_closes_the_missing_fonts_dialog() {
    let dir = TempDir::new().unwrap();
    let mut runner = started_with(dir.path(), file_with_fonts(dir.path(), &[MISSING]));
    assert!(notice(&runner));

    runner.press_key(Key::Named(NamedKey::Escape));
    runner.sync_and_update();

    assert!(!notice(&runner));
}

// すべてのフォントが機械にあるファイルを開いても、ダイアログは出ない。
#[test]
fn file_whose_fonts_the_machine_has_shows_no_dialog() {
    let dir = TempDir::new().unwrap();
    let file = file_with_fonts(dir.path(), &[FONT_FAMILIES[0], FONT_FAMILIES[2]]);

    let runner = started_with(dir.path(), file);

    assert!(!notice(&runner));
}

// ないフォントのダイアログが出ている間、メニューバーの「新規作成」は捨てられる。閉じたあとは、台紙のサイズを尋ねる。
#[test]
fn new_item_of_the_menu_bar_is_dropped_while_the_missing_fonts_are_told() {
    let dir = TempDir::new().unwrap();
    let menu_bar = MenuBar::new();
    let file = file_with_fonts(dir.path(), &[MISSING]);
    let mut runner = started_with_menu_bar(dir.path(), file, menu_bar.clone());
    assert!(notice(&runner));

    menu_bar.press(MenuCommand::New);
    settle(&mut runner);

    assert!(label_area(&runner, |text| text == SHEET_SIZE).is_none());
    let ok = label_area(&runner, |text| text == "OK").expect("missing the OK button");
    click(&mut runner, ok.center());
    menu_bar.press(MenuCommand::New);
    settle(&mut runner);
    assert!(label_area(&runner, |text| text == SHEET_SIZE).is_some());
}

// ツールバーの「開く」で、機械にないフォントのあるファイルを開いたときも、ダイアログが出る。
#[test]
fn file_opened_from_the_toolbar_tells_its_missing_fonts() {
    let dir = TempDir::new().unwrap();
    let first = named_file_with_fonts(dir.path(), "first.zine", &[FONT_FAMILIES[0]]);
    let second = named_file_with_fonts(dir.path(), "second.zine", &[MISSING]);
    let dialog = FakeDialog::opening(second);
    let mut runner = launched(dir.path(), first, dialog.dialogs(), None);
    assert!(!notice(&runner));

    let open = label_area(&runner, |text| text == "開く").expect("missing the open button");
    click(&mut runner, open.center());
    settle(&mut runner);

    assert!(notice(&runner));
    assert_eq!(shown(&runner, MISSING), 1);
}
