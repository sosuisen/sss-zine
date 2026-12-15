use std::{
    fs,
    path::{Path, PathBuf},
};

use drawing_function_api::{Argument, Value};
use freya_testing::prelude::*;
use sss_zine_core::{MAX_SAVE_FILE_SIZE, read_zine};
use tempfile::TempDir;

use super::drawing_menu::{PANEL, PROBE, PROBE_NAME, open_menu, press, put};
use super::format_dialog::press_deselect;
use super::format_spacing::{input, replace};
use super::saving::{FakeDialog, press_save, show};
use super::selection::click_item;
use super::sheet_size_dialog::group_area;
use super::sheet_view::{Area, label_area, show_sheet};
use super::text::{labelled_areas, press_add_text};

const OPTIONS: &str = "描画オプションパネル";
const DESCRIPTION: &str = "Does what the test asks for.";

fn with_drawing(dir: &TempDir) -> TestingRunner {
    put(dir.path(), "star.wasm", PROBE);
    let mut runner = show_sheet(dir.path(), (1024., 768.), (600, 400));
    open_menu(&mut runner);
    press(&mut runner, PROBE_NAME);
    runner
}

fn options_panel(runner: &TestingRunner) -> Option<Area> {
    labelled_areas(runner, OPTIONS).first().copied()
}

fn inside(outer: Area, inner: Area) -> bool {
    outer.left <= inner.left
        && inner.right() <= outer.right()
        && outer.top <= inner.top
        && inner.bottom() <= outer.bottom()
}

// 描画オブジェクトを追加すると、選択され、オブジェクトパネルの下の部分に、描画オプションパネルが出る。パネルには、描画関数の表示名と解説が出る。
#[test]
fn adding_a_drawing_shows_its_option_panel_in_the_object_panel() {
    let dir = TempDir::new().unwrap();

    let runner = with_drawing(&dir);

    let objects = labelled_areas(&runner, PANEL)[0];
    let options = options_panel(&runner).expect("missing the option panel");
    assert!(inside(objects, options), "{objects:?} {options:?}");
    assert!(
        options.top > objects.top + objects.height / 3.,
        "{objects:?} {options:?}"
    );
    let name = label_area(&runner, |text| text == PROBE_NAME).unwrap();
    let description = label_area(&runner, |text| text == DESCRIPTION).unwrap();
    assert!(inside(options, name), "{options:?} {name:?}");
    assert!(inside(options, description), "{options:?} {description:?}");
}

// 選択を解除するか、ほかのオブジェクトを選択すると、描画オプションパネルは消える。描画オブジェクトを選択し直すと、また出る。
#[test]
fn option_panel_is_shown_only_while_a_drawing_is_selected() {
    let dir = TempDir::new().unwrap();
    let mut runner = with_drawing(&dir);

    press_deselect(&mut runner);
    assert!(options_panel(&runner).is_none());
    click_item(&mut runner, 0);
    assert!(options_panel(&runner).is_some());
    press_add_text(&mut runner);
    assert!(options_panel(&runner).is_none());
}

const LABELS: [&str; 5] = ["Mode", "POINTS", "Ratio", "Fill", "Seed"];

// 入力欄は、フィールドの定義の順に、上から下へ縦に並ぶ。表示名、解説、ラベルと入力欄の順で、どれもパネルの幅に収まる。パネルの高さに収まらない欄は、パネルの中で縦に送って見る。
#[test]
fn inputs_are_listed_from_top_to_bottom_in_the_order_of_the_fields() {
    let dir = TempDir::new().unwrap();

    let runner = with_drawing(&dir);

    let options = options_panel(&runner).unwrap();
    let description = label_area(&runner, |text| text == DESCRIPTION).unwrap();
    let groups: Vec<Area> = LABELS
        .iter()
        .map(|name| group_area(&runner, name).unwrap_or_else(|| panic!("missing: {name}")))
        .collect();
    assert!(
        description.bottom() <= groups[0].top,
        "{description:?} {groups:?}"
    );
    for pair in groups.windows(2) {
        assert!(pair[0].bottom() <= pair[1].top, "{groups:?}");
    }
    assert!(
        groups
            .iter()
            .all(|group| options.left <= group.left && group.right() <= options.right()),
        "{options:?} {groups:?}"
    );
    assert!(inside(options, groups[0]), "{options:?} {groups:?}");
}

fn saved_drawing(runner: &mut TestingRunner, path: &Path) -> (Vec<Argument>, String) {
    press_save(runner);
    let sheet = read_zine(&fs::read(path).unwrap(), MAX_SAVE_FILE_SIZE).unwrap();
    let drawing = sheet.objects()[0].as_drawing().unwrap();
    (
        drawing.arguments().to_vec(),
        drawing.svg().unwrap_or_default().to_owned(),
    )
}

fn value_of(arguments: &[Argument], name: &str) -> Value {
    arguments
        .iter()
        .find(|argument| argument.name == name)
        .unwrap_or_else(|| panic!("missing: {name}"))
        .value
        .clone()
}

fn corners(svg: &str) -> usize {
    svg.matches(['M', 'L']).count()
}

fn with_saved_drawing(dir: &TempDir) -> (TestingRunner, PathBuf) {
    let path = dir.path().join("sample.zine");
    let dialog = FakeDialog::answering(path.clone());
    put(dir.path(), "star.wasm", PROBE);
    let mut runner = show(dir, &dialog);
    open_menu(&mut runner);
    press(&mut runner, PROBE_NAME);
    (runner, path)
}

// integerの欄に範囲の中の値を打つと、その場で、描画オブジェクトの引数とSVGが変わる。
#[test]
fn integer_in_range_changes_the_argument_and_the_svg() {
    let dir = TempDir::new().unwrap();
    let (mut runner, path) = with_saved_drawing(&dir);

    replace(&mut runner, "POINTS", "7");

    let (arguments, svg) = saved_drawing(&mut runner, &path);
    assert_eq!(value_of(&arguments, "points"), Value::Integer(7));
    assert_eq!(corners(&svg), 14, "{svg}");
    assert_eq!(input(&runner, "POINTS").text, "7");
}

// integerの欄は、範囲の外の値と、数でないものを受け付けない。描画オブジェクトの引数は変わらない。
#[test]
fn integer_out_of_range_or_not_a_number_changes_nothing() {
    let dir = TempDir::new().unwrap();
    let (mut runner, path) = with_saved_drawing(&dir);

    for text in ["99", "2", "x", "5.5"] {
        replace(&mut runner, "POINTS", text);
    }

    let (arguments, _) = saved_drawing(&mut runner, &path);
    assert_eq!(value_of(&arguments, "points"), Value::Integer(5));
}

// floatの欄に範囲の中の値を打つと、引数が変わる。範囲の外の値は受け付けない。
#[test]
fn float_in_range_changes_the_argument_and_out_of_range_does_not() {
    let dir = TempDir::new().unwrap();
    let (mut runner, path) = with_saved_drawing(&dir);

    replace(&mut runner, "Ratio", "0.25");
    replace(&mut runner, "Ratio", "1.5");

    let (arguments, _) = saved_drawing(&mut runner, &path);
    assert_eq!(value_of(&arguments, "ratio"), Value::Float(0.25));
}

// choiceの欄は、今の項目のラベルを示す。押すと項目がラベルで並び、項目を選ぶと、引数が変わる。
#[test]
fn choosing_an_item_of_a_choice_changes_the_argument() {
    let dir = TempDir::new().unwrap();
    let (mut runner, path) = with_saved_drawing(&dir);

    press(&mut runner, "STAR");
    press(&mut runner, "FLOATS");

    let (arguments, svg) = saved_drawing(&mut runner, &path);
    assert_eq!(
        value_of(&arguments, "mode"),
        Value::Choice("floats".to_owned())
    );
    assert!(svg.contains("<!--"), "{svg}");
    assert!(label_area(&runner, |text| text == "FLOATS").is_some());
    assert!(label_area(&runner, |text| text == "STAR").is_none());
}
