use std::{
    fs,
    io::{Cursor, Write},
    path::{Path, PathBuf},
};

use freya::prelude::*;
use freya_testing::prelude::*;
use tempfile::TempDir;
use zip::{CompressionMethod, ZipWriter, write::SimpleFileOptions};

use super::drawing_menu::{
    ENGLISH_PROBE_NAME, PROBE, PROBE_NAME, open_menu, press, put, role_areas,
};
use super::drawing_options::choose_language;
use super::drawing_options::options_dialog;
use super::opening::press_open;
use super::saving::{FakeDialog, show};
use super::selection::click_item;
use super::sheet_view::{Area, area_of, show_sheet};
use super::text::items;

const DELETE: &str = "削除";

struct Line {
    text: String,
    area: Area,
}

fn lines_in(runner: &TestingRunner, areas: &[Area]) -> Vec<Line> {
    let mut lines: Vec<Line> = runner.find_many(|node, element| {
        let label = Label::try_downcast(element)?;
        let area = area_of(&node);
        (area.width > 0. && areas.iter().any(|outer| outer.contains(area.center()))).then(|| Line {
            text: label.text.to_string(),
            area,
        })
    });
    lines.sort_by(|a, b| a.area.top.total_cmp(&b.area.top));
    lines
}

fn menu_names(runner: &TestingRunner) -> Vec<String> {
    lines_in(runner, &role_areas(runner, AccessibilityRole::Menu))
        .into_iter()
        .map(|line| line.text)
        .collect()
}

fn item_lines(runner: &TestingRunner, index: usize) -> Vec<Line> {
    lines_in(runner, &[items(runner)[index].area])
}

fn assert_item_is_named(runner: &TestingRunner, index: usize, name: &str) {
    let lines = item_lines(runner, index);
    let [above, shown] = &lines[..] else {
        panic!("two lines");
    };
    assert_eq!(shown.text, name);
    assert!(
        above.area.bottom() <= shown.area.top + 1.,
        "{:?} {:?}",
        above.area,
        shown.area
    );
    assert_eq!(items(runner)[index].name, name);
}

// 描画オブジェクトの項目の2行目には、その描画関数の表示名が出る。「図形を追加」のメニューの項目と同じ文字である。項目の名前も同じである。
#[test]
fn item_of_a_drawing_shows_the_name_that_the_menu_shows_for_its_function() {
    let dir = TempDir::new().unwrap();
    put(dir.path(), "star.wasm", PROBE);
    let mut runner = show_sheet(dir.path(), (1024., 768.), (600, 400));
    open_menu(&mut runner);
    let in_menu = menu_names(&runner);
    assert_eq!(in_menu, [PROBE_NAME]);

    press(&mut runner, &in_menu[0]);

    assert_item_is_named(&runner, 0, &in_menu[0]);
}

fn file_with_drawings(dir: &Path, plugins: &[&str]) -> PathBuf {
    let objects: Vec<String> = plugins
        .iter()
        .enumerate()
        .map(|(index, plugin)| {
            format!(
                r#"{{"type": "drawing", "x": 10, "y": 20, "width": 40, "height": 30,
                "plugin": "{plugin}", "plugin_version": 1, "arguments": [],
                "file": "drawings/{}.svg"}}"#,
                index + 1
            )
        })
        .collect();
    let manifest = format!(
        r#"{{"version": 1, "sheet": {{"width": 300, "height": 200}}, "objects": [{}]}}"#,
        objects.join(",")
    );
    let mut zip = ZipWriter::new(Cursor::new(Vec::new()));
    let options = SimpleFileOptions::default().compression_method(CompressionMethod::Stored);
    zip.start_file("manifest.json", options).unwrap();
    zip.write_all(manifest.as_bytes()).unwrap();
    for index in 1..=plugins.len() {
        zip.start_file(format!("drawings/{index}.svg"), options)
            .unwrap();
        zip.write_all(br#"<svg xmlns="http://www.w3.org/2000/svg" width="40" height="30"></svg>"#)
            .unwrap();
    }
    let path = dir.join("drawing.zine");
    fs::write(&path, zip.finish().unwrap().into_inner()).unwrap();
    path
}

fn opened_with_drawings(dir: &TempDir, plugins: &[&str]) -> TestingRunner {
    let dialog = FakeDialog::opening(file_with_drawings(dir.path(), plugins));
    let mut runner = show(dir, &dialog);
    press_open(&mut runner);
    assert_eq!(items(&runner).len(), plugins.len());
    runner
}

fn probe_named(name: &str) -> Vec<u8> {
    assert_eq!(name.len(), PROBE_NAME.len());
    let from = format!(r#""text":"{PROBE_NAME}""#).into_bytes();
    let to = format!(r#""text":"{name}""#).into_bytes();
    let mut bytes = PROBE.to_vec();
    let mut count = 0;
    for start in 0..=bytes.len() - from.len() {
        if bytes[start..start + from.len()] == from[..] {
            bytes[start..start + to.len()].copy_from_slice(&to);
            count += 1;
        }
    }
    assert!(count > 0, "the name of the probe is not in its bytes");
    bytes
}

// 表示名を読めない描画関数の描画オブジェクトの項目には、メニューと同じ、拡張子`.wasm`を外したファイルの名前が出る。サブフォルダーの中にあっても、フォルダーの名前は付かない。
#[test]
fn item_of_a_function_without_a_readable_name_shows_the_file_name_without_the_extension_as_the_menu_does()
 {
    let dir = TempDir::new().unwrap();
    put(dir.path(), "shapes/broken.wasm", b"sample");
    let mut runner = opened_with_drawings(&dir, &["shapes/broken.wasm"]);
    open_menu(&mut runner);
    press(&mut runner, "shapes");

    let in_menu: Vec<String> = menu_names(&runner)
        .into_iter()
        .filter(|name| name != "shapes")
        .collect();

    assert_eq!(in_menu, ["broken"]);
    assert_item_is_named(&runner, 0, &in_menu[0]);
}

fn dialog_texts(runner: &TestingRunner) -> Vec<String> {
    let dialog = options_dialog(runner).expect("missing the options dialog");
    lines_in(runner, &[dialog])
        .into_iter()
        .map(|line| line.text)
        .collect()
}

// 表示名を読めない描画関数の描画オブジェクトを選ぶと、「描画オプション」のダイアログにも、項目と同じ、拡張子`.wasm`を外したファイルの名前が出る。
#[test]
fn dialog_of_a_function_without_a_readable_name_shows_the_name_that_the_item_shows() {
    let dir = TempDir::new().unwrap();
    put(dir.path(), "shapes/broken.wasm", b"sample");
    let mut runner = opened_with_drawings(&dir, &["shapes/broken.wasm"]);

    click_item(&mut runner, 0);

    assert_item_is_named(&runner, 0, "broken");
    let texts = dialog_texts(&runner);
    assert!(texts.iter().any(|text| text == "broken"), "{texts:?}");
    assert!(
        texts.iter().all(|text| !text.contains(".wasm")),
        "{texts:?}"
    );
}

// ファイルに書かれたフォルダーと違うフォルダーにあるプラグインでも、ファイルの名前が同じなら、描画オブジェクトの項目には、その描画関数の表示名が出る。「描画オプション」のダイアログにも、同じ名前が出る。
#[test]
fn item_of_a_drawing_shows_the_name_of_the_function_with_the_same_file_name_in_another_folder() {
    let dir = TempDir::new().unwrap();
    put(dir.path(), "new/star.wasm", PROBE);
    let mut runner = opened_with_drawings(&dir, &["shapes/star.wasm"]);

    click_item(&mut runner, 0);

    assert_item_is_named(&runner, 0, PROBE_NAME);
    let texts = dialog_texts(&runner);
    assert!(texts.iter().any(|text| text == PROBE_NAME), "{texts:?}");
}

// 描画関数のフォルダーに同じファイルの名前のプラグインがない描画オブジェクトの項目には、拡張子`.wasm`を外したファイルの名前が出る。ファイルに書かれたフォルダーの名前は付かない。「描画オプション」のダイアログにも、同じ名前が出る。
#[test]
fn item_of_a_drawing_whose_plugin_is_not_in_the_folder_shows_its_file_name_without_the_extension() {
    let dir = TempDir::new().unwrap();
    put(dir.path(), "star.wasm", PROBE);
    let mut runner = opened_with_drawings(&dir, &["shapes/gone.wasm"]);

    click_item(&mut runner, 0);

    assert_item_is_named(&runner, 0, "gone");
    let texts = dialog_texts(&runner);
    assert!(texts.iter().any(|text| text == "gone"), "{texts:?}");
    assert!(texts.iter().all(|text| text != PROBE_NAME), "{texts:?}");
}

// 別々の描画関数の2つの描画オブジェクトの項目は、それぞれの描画関数の表示名を出す。どちらも、メニューの項目と同じ文字である。
#[test]
fn items_of_two_functions_show_the_names_of_their_own_functions() {
    let dir = TempDir::new().unwrap();
    put(dir.path(), "other.wasm", &probe_named("別の関数"));
    put(dir.path(), "star.wasm", PROBE);
    let mut runner = opened_with_drawings(&dir, &["star.wasm", "other.wasm"]);
    open_menu(&mut runner);

    let in_menu = menu_names(&runner);

    let [other, star] = &in_menu[..] else {
        panic!("two entries: {in_menu:?}");
    };
    assert_eq!(other, "別の関数");
    assert_eq!(star, PROBE_NAME);
    assert_item_is_named(&runner, 0, other);
    assert_item_is_named(&runner, 1, star);
}

fn delete_button_in(runner: &TestingRunner, item: Area) -> Area {
    runner
        .find_many(|node, element| {
            let accessibility = element.accessibility();
            (accessibility.builder.role() == AccessibilityRole::Button
                && accessibility.builder.label() == Some(DELETE))
            .then(|| area_of(&node))
        })
        .into_iter()
        .find(|button: &Area| item.contains(button.center()))
        .expect("missing the delete button")
}

// 長い名前は、項目の2行目で1行のまま切られ、項目からはみ出さない。1行目の「削除」のボタンとは重ならない。行の高さは、短い名前の行と同じである。
#[test]
fn long_name_stays_on_one_line_below_the_delete_button() {
    let long = "sample-".repeat(20);
    let file = format!("{long}.wasm");
    let dir = TempDir::new().unwrap();
    put(dir.path(), &file, b"sample");
    put(dir.path(), "short.wasm", b"sample");
    let runner = opened_with_drawings(&dir, &["short.wasm", &file]);

    assert_item_is_named(&runner, 0, &long);
    assert_item_is_named(&runner, 1, "short");
    let item = items(&runner)[0].area;
    let name = item_lines(&runner, 0).pop().unwrap().area;
    let short = item_lines(&runner, 1).pop().unwrap().area;
    let delete = delete_button_in(&runner, item);
    assert!(
        (name.height - short.height).abs() < 0.5,
        "{name:?} {short:?}"
    );
    assert!(item.left <= name.left, "{name:?} {item:?}");
    assert!(name.right() <= item.right(), "{name:?} {item:?}");
    assert!(delete.bottom() <= name.top, "{delete:?} {name:?}");
}

// アプリの設定で言語を英語に変えると、その場で、描画オブジェクトの項目の2行目と項目の名前が英語の表示名になる。
#[test]
fn changing_the_language_changes_the_name_of_the_item_of_a_drawing_at_once() {
    let dir = TempDir::new().unwrap();
    put(dir.path(), "star.wasm", PROBE);
    let mut runner = show_sheet(dir.path(), (1024., 768.), (600, 400));
    open_menu(&mut runner);
    press(&mut runner, PROBE_NAME);
    assert_item_is_named(&runner, 0, PROBE_NAME);

    choose_language(
        &mut runner,
        ["ファイル", "アプリの設定..."],
        "English",
        "Close",
    );

    assert_item_is_named(&runner, 0, ENGLISH_PROBE_NAME);
}
