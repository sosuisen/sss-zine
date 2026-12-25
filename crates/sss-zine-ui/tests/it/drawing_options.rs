use std::{
    fs,
    io::{Cursor, Write},
    path::{Path, PathBuf},
};

use drawing_function_api::{Argument, Value};
use freya::prelude::{AccessibilityRole, Layer, Platform};
use freya_testing::{TestingNode, prelude::*};
use sss_zine_document::{MAX_SAVE_FILE_SIZE, read_zine};
use sss_zine_ui::{AppExit, MenuBar, MenuCommand};
use tempfile::TempDir;
use zip::{CompressionMethod, ZipWriter, write::SimpleFileOptions};

use super::color_history::saved_history;
use super::color_panel::{panel_area, slider, type_in_panel};
use super::delete_key::send_key;
use super::drawing_menu::{ENGLISH_PROBE_NAME, PANEL, PROBE, PROBE_NAME, open_menu, press, put};
use super::format_dialog::{close_dialog, drag, is_dialog_shown, press_deselect, press_escape};
use super::format_spacing::dialog_area as format_dialog_area;
use super::format_spacing::{input, replace};
use super::leaving::{label_areas, press_discard, press_open};
use super::saving::{FakeDialog, press_save, show};
use super::selection::{click_item, frame_areas};
use super::sheet_size_dialog::group_area;
use super::sheet_view::{
    Area, area_of, cancelled_dialogs, label_area, painted_color, show_sheet,
    show_sheet_at_display_scale, show_sheet_with_dialogs, show_sheet_with_menu_bar,
};
use super::text::{click, items, labelled_areas, press_add_text};
use super::text_options::{buttons_in, press_top_options, top_options};
use super::waiting::{settle, wait_until};

const DIALOG: &str = "描画オプション";
const DESCRIPTION: &str = "テストが求めることをします。";
const ENGLISH_DESCRIPTION: &str = "Does what the test asks for.";

pub(super) fn with_drawing(dir: &TempDir) -> TestingRunner {
    with_drawing_in(dir, (1024., 768.))
}

fn with_drawing_in(dir: &TempDir, window: (f32, f32)) -> TestingRunner {
    put(dir.path(), "star.wasm", PROBE);
    let mut runner = show_sheet(dir.path(), window, (600, 400));
    open_menu(&mut runner);
    press(&mut runner, PROBE_NAME);
    runner
}

pub(super) fn options_dialog(runner: &TestingRunner) -> Option<Area> {
    runner.find(|node, element| {
        let accessibility = element.accessibility();
        (accessibility.builder.role() == AccessibilityRole::Dialog
            && accessibility.builder.label() == Some(DIALOG))
        .then(|| area_of(&node))
    })
}

fn inside(outer: Area, inner: Area) -> bool {
    outer.left <= inner.left
        && inner.right() <= outer.right()
        && outer.top <= inner.top
        && inner.bottom() <= outer.bottom()
}

// 描画オブジェクトを追加すると、選択され、「描画オプション」のダイアログが、オブジェクトパネルより左に出る。ダイアログには、描画関数の表示名と解説が出る。オブジェクトパネルの中には出ない。
#[test]
fn adding_a_drawing_shows_its_options_dialog_left_of_the_object_panel() {
    let dir = TempDir::new().unwrap();

    let runner = with_drawing(&dir);

    let objects = labelled_areas(&runner, PANEL)[0];
    let dialog = options_dialog(&runner).expect("missing the options dialog");
    assert!(dialog.right() <= objects.left, "{dialog:?} {objects:?}");
    let names = label_areas(&runner, PROBE_NAME);
    let description = label_area(&runner, |text| text == DESCRIPTION).unwrap();
    assert!(
        names.iter().any(|name| inside(dialog, *name)),
        "{dialog:?} {names:?}"
    );
    assert!(inside(dialog, description), "{dialog:?} {description:?}");
    assert!(!inside(objects, description), "{objects:?} {description:?}");
}

// 選択を解除するか、ほかのオブジェクトを選択すると、描画オプションのダイアログは消える。描画オブジェクトを選択し直すと、また出る。
#[test]
fn options_dialog_is_shown_only_while_a_drawing_is_selected() {
    let dir = TempDir::new().unwrap();
    let mut runner = with_drawing(&dir);

    press_deselect(&mut runner);
    assert!(options_dialog(&runner).is_none());
    click_item(&mut runner, 0);
    assert!(options_dialog(&runner).is_some());
    press_add_text(&mut runner);
    assert!(options_dialog(&runner).is_none());
}

// 「×」を押すと、ダイアログは閉じ、描画オブジェクトを選択したままでは出ない。選択を外して選び直しても、出ない。いちばん上の「オプション」を押すと、出る。
#[test]
fn closed_dialog_stays_closed_until_the_top_options_button_is_pressed() {
    let dir = TempDir::new().unwrap();
    let mut runner = with_drawing(&dir);

    close_dialog(&mut runner);
    assert!(options_dialog(&runner).is_none());
    assert!(items(&runner)[0].is_selected);
    press_deselect(&mut runner);
    click_item(&mut runner, 0);
    assert!(options_dialog(&runner).is_none());
    press_top_options(&mut runner);

    assert!(options_dialog(&runner).is_some());
}

// 「描画オプション」のダイアログを「×」で閉じたあとにテキストオブジェクトを足しても、「文字の書式」のダイアログは出ない。描画オブジェクトを選び直しても、「描画オプション」のダイアログは出ない。
#[test]
fn closing_the_drawing_dialog_keeps_the_format_dialog_closed_too() {
    let dir = TempDir::new().unwrap();
    let mut runner = with_drawing(&dir);
    close_dialog(&mut runner);

    press_add_text(&mut runner);
    assert!(!is_dialog_shown(&runner));
    click_item(&mut runner, 1);

    assert!(items(&runner)[1].is_selected);
    assert!(options_dialog(&runner).is_none());
    assert!(top_options(&runner).is_enabled);
}

// 「文字の書式」のダイアログを「×」で閉じたあとに描画オブジェクトを選択しても、足しても、「描画オプション」のダイアログは出ない。上の項目が、後から足したテキストオブジェクトである。
#[test]
fn closing_the_format_dialog_keeps_the_drawing_dialog_closed_too() {
    let dir = TempDir::new().unwrap();
    let mut runner = with_drawing(&dir);
    press_add_text(&mut runner);
    assert!(is_dialog_shown(&runner));
    close_dialog(&mut runner);

    click_item(&mut runner, 1);
    assert!(items(&runner)[1].is_selected);
    assert!(options_dialog(&runner).is_none());
    open_menu(&mut runner);
    press(&mut runner, PROBE_NAME);

    assert_eq!(items(&runner).len(), 3);
    assert!(items(&runner)[0].is_selected);
    assert!(options_dialog(&runner).is_none());
}

// Escを押しても、ダイアログは閉じない。閉じるのは「×」だけである。
#[test]
fn escape_leaves_the_dialog_open() {
    let dir = TempDir::new().unwrap();
    let mut runner = with_drawing(&dir);

    press_escape(&mut runner);

    assert!(options_dialog(&runner).is_some());
}

// 入力欄にフォーカスがあるときにEscを押しても、ダイアログは閉じない。
#[test]
fn escape_in_a_field_leaves_the_dialog_open() {
    let dir = TempDir::new().unwrap();
    let mut runner = with_drawing(&dir);
    reveal(&mut runner, "POINTS");
    let field = input(&runner, "POINTS").area;
    click(&mut runner, field.center());

    press_escape(&mut runner);

    assert!(options_dialog(&runner).is_some());
}

// タイトルバーをドラッグすると、ダイアログは、動かした分だけ動く。動かした場所は、「文字の書式」のダイアログの場所とは別に残り、描画オブジェクトを選び直すと、その場所に出る。
#[test]
fn dragged_dialog_keeps_its_own_place_apart_from_the_format_dialog() {
    let dir = TempDir::new().unwrap();
    put(dir.path(), "star.wasm", PROBE);
    let mut runner = show_sheet(dir.path(), (1024., 768.), (600, 400));
    press_add_text(&mut runner);
    let format = format_dialog_area(&runner);
    open_menu(&mut runner);
    press(&mut runner, PROBE_NAME);
    let before = options_dialog(&runner).unwrap();
    let title = label_area(&runner, |text| text == DIALOG).unwrap();

    drag(&mut runner, title.center(), (-60., 40.), true);

    let moved = options_dialog(&runner).unwrap();
    assert_eq!(
        (moved.left - before.left, moved.top - before.top),
        (-60., 40.)
    );
    click_item(&mut runner, 1);
    assert_eq!(format_dialog_area(&runner), format);
    click_item(&mut runner, 0);
    assert_eq!(options_dialog(&runner).unwrap(), moved);
}

// ウィンドウを小さくすると、はみ出たダイアログは、タイトルバーごとウィンドウの中に戻る。
#[test]
fn shrinking_the_window_brings_the_title_bar_back_inside() {
    let dir = TempDir::new().unwrap();
    let mut runner = with_drawing(&dir);

    runner.run_in(|| {
        let mut root_size = Platform::get().current_window().root_size;
        let mut size = *root_size.peek();
        size.width = 400.;
        size.height = 150.;
        root_size.set(size);
    });
    runner.sync_and_update();

    let title = label_area(&runner, |text| text == DIALOG).unwrap();
    assert!(title.right() <= 400. && title.bottom() <= 150., "{title:?}");
    assert!(title.left >= 0. && title.top >= 0., "{title:?}");
}

// 描画オブジェクトの項目のボタンは、目のボタンと「削除」だけである。「オプション」のボタンは、項目にない。
#[test]
fn drawing_item_has_only_an_eye_button_and_a_delete_button() {
    let dir = TempDir::new().unwrap();
    let runner = with_drawing(&dir);
    let item = items(&runner)[0].area;

    let buttons = buttons_in(&runner, item);

    assert_eq!(buttons, ["非表示にする", "削除"]);
}

// 描画オブジェクトの選択を外すと、いちばん上の「オプション」は、押せない形になる。押しても、描画オブジェクトは選択されず、ダイアログも出ない。
#[test]
fn top_options_button_does_nothing_while_the_drawing_is_not_selected() {
    let dir = TempDir::new().unwrap();
    let mut runner = with_drawing(&dir);
    close_dialog(&mut runner);
    press_deselect(&mut runner);
    assert!(!top_options(&runner).is_enabled);

    press_top_options(&mut runner);

    assert!(!items(&runner)[0].is_selected);
    assert!(options_dialog(&runner).is_none());
}

// 「描画オプション」のダイアログが出ている間に、いちばん上の「オプション」を押すと、ダイアログは閉じる。もう一度押すと、また出る。その間、「オプション」は押せる形のままで、選択は、そのままである。
#[test]
fn top_options_button_closes_and_shows_the_drawing_dialog_at_each_press() {
    let dir = TempDir::new().unwrap();
    let mut runner = with_drawing(&dir);
    assert!(top_options(&runner).is_enabled);

    press_top_options(&mut runner);
    assert!(options_dialog(&runner).is_none());
    assert!(top_options(&runner).is_enabled);
    press_top_options(&mut runner);

    assert!(items(&runner)[0].is_selected);
    assert!(options_dialog(&runner).is_some());
    assert!(top_options(&runner).is_enabled);
}

// いちばん上の「オプション」で閉じたダイアログは、「×」で閉じたときと同じく、ほかのオブジェクトを選択しても、出ない。テキストオブジェクトを足して「文字の書式」のダイアログを閉じてから、描画オブジェクトを選択する。上の項目が、後から足したテキストオブジェクトである。
#[test]
fn dialog_closed_by_the_top_options_button_stays_closed_when_another_object_is_selected() {
    let dir = TempDir::new().unwrap();
    let mut runner = with_drawing(&dir);
    press_add_text(&mut runner);
    assert!(is_dialog_shown(&runner));
    press_top_options(&mut runner);
    assert!(!is_dialog_shown(&runner));

    click_item(&mut runner, 1);

    assert!(items(&runner)[1].is_selected);
    assert!(options_dialog(&runner).is_none());
}

// タイトルバーをドラッグして動かした「描画オプション」のダイアログを「×」で閉じ、いちばん上の「オプション」で出し直すと、動かした場所に出る。
#[test]
fn top_options_button_shows_the_drawing_dialog_at_the_place_where_it_was_closed() {
    let dir = TempDir::new().unwrap();
    let mut runner = with_drawing(&dir);
    let first = options_dialog(&runner).unwrap();
    let title = label_area(&runner, |text| text == DIALOG).unwrap();
    drag(&mut runner, title.center(), (-60., 40.), true);
    let moved = options_dialog(&runner).unwrap();
    assert_ne!(moved, first);
    close_dialog(&mut runner);

    press_top_options(&mut runner);

    assert_eq!(options_dialog(&runner).unwrap(), moved);
}

const TALL: (f32, f32) = (1024., 1200.);
const SHORT: (f32, f32) = (1024., 300.);
const SCROLLBAR_WIDTH: f32 = 20.;
pub(super) const RANDOM: &str = "ランダム";
const COULD_NOT_DRAW: &str = "描けませんでした";
const MISSING: &str = "プラグインが見つかりません";
const UNUSABLE: &str = "使えないプラグインです";
const INCOMPATIBLE: &str = "互換性がありません";
const LABELS: [&str; 5] = ["モード", "POINTS", "Ratio", "Fill", "Seed"];
const UNNAMED_INVALID: &str = "名前のないエラー";
const MORE_ROOM: &str = "星を描く場所が足りません";

// 入力欄は、フィールドの定義の順に、上から下へ縦に並ぶ。表示名、解説、ラベルと入力欄の順で、どれもダイアログの幅に収まる。
#[test]
fn inputs_are_listed_from_top_to_bottom_in_the_order_of_the_fields() {
    let dir = TempDir::new().unwrap();

    let runner = with_drawing(&dir);

    let options = options_dialog(&runner).unwrap();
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

fn with_saved_drawing_in_a_tall_window(dir: &TempDir) -> (TestingRunner, PathBuf) {
    let path = dir.path().join("sample.zine");
    let dialog = FakeDialog::answering(path.clone());
    put(dir.path(), "star.wasm", PROBE);
    let mut runner = show_sheet_with_dialogs(dir.path(), TALL, (600, 400), 1., dialog.dialogs());
    open_menu(&mut runner);
    press(&mut runner, PROBE_NAME);
    (runner, path)
}

// integerの欄に範囲の中の値を打つと、その場で、描画オブジェクトの引数とSVGが変わる。
#[test]
fn integer_in_range_changes_the_argument_and_the_svg() {
    let dir = TempDir::new().unwrap();
    let (mut runner, path) = with_saved_drawing(&dir);

    reveal(&mut runner, "POINTS");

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
        reveal(&mut runner, "POINTS");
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

    reveal(&mut runner, "Ratio");

    replace(&mut runner, "Ratio", "0.25");
    reveal(&mut runner, "Ratio");
    replace(&mut runner, "Ratio", "1.5");

    let (arguments, _) = saved_drawing(&mut runner, &path);
    assert_eq!(value_of(&arguments, "ratio"), Value::Float(0.25));
}

// choiceの欄は、今の項目のラベルを示す。押すと項目がラベルで並び、項目を選ぶと、引数が変わる。
#[test]
fn choosing_an_item_of_a_choice_changes_the_argument() {
    let dir = TempDir::new().unwrap();
    let (mut runner, path) = with_saved_drawing(&dir);

    choose(&mut runner, "FLOATS");

    let (arguments, svg) = saved_drawing(&mut runner, &path);
    assert_eq!(
        value_of(&arguments, "mode"),
        Value::Choice("floats".to_owned())
    );
    assert!(svg.contains("<!--"), "{svg}");
    assert_eq!(selected_rows(&runner), ["FLOATS"]);
}

fn file_with_drawing(dir: &Path, fill: &str) -> PathBuf {
    file_with_plugin(dir, "star.wasm", 1, fill)
}

fn file_with_plugin(dir: &Path, plugin: &str, version: u32, fill: &str) -> PathBuf {
    let manifest = format!(
        r#"{{"version": 1, "sheet": {{"width": 600, "height": 400}}, "objects": [
            {{"type": "drawing", "x": 0, "y": 0, "width": 200, "height": 200, "file": "drawings/1.svg",
              "plugin": "{plugin}", "plugin_version": {version}, "arguments": [
                {{"name": "mode", "type": "choice", "value": "star"}},
                {{"name": "points", "type": "integer", "value": 5}},
                {{"name": "ratio", "type": "float", "value": 0.4}},
                {{"name": "fill", "type": "color", "value": "{fill}"}},
                {{"name": "seed", "type": "seed", "value": 7}}
            ]}}
        ]}}"#
    );
    let mut zip = ZipWriter::new(Cursor::new(Vec::new()));
    let options = SimpleFileOptions::default().compression_method(CompressionMethod::Stored);
    zip.start_file("manifest.json", options).unwrap();
    zip.write_all(manifest.as_bytes()).unwrap();
    zip.start_file("drawings/1.svg", options).unwrap();
    zip.write_all(br#"<svg xmlns="http://www.w3.org/2000/svg" width="200" height="200"/>"#)
        .unwrap();
    let path = dir.join("drawing.zine");
    fs::write(&path, zip.finish().unwrap().into_inner()).unwrap();
    path
}

fn swatch(runner: &TestingRunner, name: &str) -> Area {
    runner
        .find(|node, element| {
            let accessibility = element.accessibility();
            (accessibility.builder.role() == AccessibilityRole::Button
                && accessibility.builder.label() == Some(name))
            .then(|| area_of(&node))
        })
        .unwrap_or_else(|| panic!("missing the swatch: {name}"))
}

trait Point {
    fn at(&self, x: f32, y: f32) -> (f32, f32);
}

impl Point for Area {
    fn at(&self, x: f32, y: f32) -> (f32, f32) {
        (self.left + self.width * x, self.top + self.height * y)
    }
}

fn color_area(runner: &TestingRunner) -> Area {
    panel_area(runner).expect("the color picker is not open");
    group_area(runner, "彩度と明度").expect("missing the area of colors")
}

// colorの欄は、色を選ぶ部品である。色を選ぶと、引数は、選んだ色の赤、緑、青の6桁になる。
#[test]
fn picked_color_becomes_six_digits_of_red_green_and_blue() {
    let dir = TempDir::new().unwrap();
    put(dir.path(), "star.wasm", PROBE);
    let saved = file_with_drawing(dir.path(), "112233");
    let dialog = FakeDialog::answering(saved.clone());
    dialog.open(Some(saved.clone()));
    let mut runner = show_sheet_with_dialogs(dir.path(), TALL, (600, 400), 1., dialog.dialogs());
    press_open(&mut runner);
    press_discard(&mut runner);
    click_item(&mut runner, 0);
    let swatch = swatch(&runner, "Fill");

    click(&mut runner, swatch.center());
    let colors = color_area(&runner);
    click(&mut runner, colors.at(0.95, 0.05));
    click(&mut runner, (5., 5.));

    let (arguments, svg) = saved_drawing(&mut runner, &saved);
    let Value::Color(fill) = value_of(&arguments, "fill") else {
        panic!("{arguments:?}");
    };
    assert_eq!(fill.len(), 6, "{fill}");
    let channel = |at: usize| u8::from_str_radix(&fill[at..at + 2], 16).unwrap();
    assert!(channel(0) < 60 && channel(4) > 200, "{fill}");
    assert!(svg.contains(&fill), "{svg}");
}

// seedの欄に数を打つと、引数が変わる。ランダムのボタンを押すと、別の数になり、欄にもその数が出る。
#[test]
fn seed_is_typed_or_made_at_random() {
    let dir = TempDir::new().unwrap();
    let (mut runner, path) = with_saved_drawing_in_a_tall_window(&dir);

    reveal(&mut runner, "Seed");

    replace(&mut runner, "Seed", "12345");
    let (typed, _) = saved_drawing(&mut runner, &path);
    reveal(&mut runner, "Seed");
    press(&mut runner, RANDOM);
    let (made, _) = saved_drawing(&mut runner, &path);

    assert_eq!(value_of(&typed, "seed"), Value::Seed(12345));
    let Value::Seed(seed) = value_of(&made, "seed") else {
        panic!("{made:?}");
    };
    assert_ne!(seed, 12345);
    assert_eq!(input(&runner, "Seed").text, seed.to_string());
}

// drawが値を受け付けないと、エラーは名前の合う入力欄の中に出る。描画オブジェクトの引数は変わらず、失敗した値は入力欄に残る。
#[test]
fn validation_error_is_shown_in_its_field_and_the_arguments_stay() {
    let dir = TempDir::new().unwrap();
    let (mut runner, path) = with_saved_drawing_in_a_tall_window(&dir);

    choose(&mut runner, "INVALID");

    let message = label_area(&runner, |text| {
        text == "round corners need 12 points or fewer"
    })
    .expect("missing the error");
    let points = group_area(&runner, "POINTS").unwrap();
    assert!(inside(points, message), "{points:?} {message:?}");
    assert_eq!(selected_rows(&runner), ["INVALID"]);
    let (arguments, _) = saved_drawing(&mut runner, &path);
    assert_eq!(
        value_of(&arguments, "mode"),
        Value::Choice("star".to_owned())
    );
}

// 名前の空のエラーは、ダイアログの決まった場所、表示名と解説の下で、最初の入力欄の上に出る。
#[test]
fn error_for_no_field_is_shown_above_the_fields() {
    let dir = TempDir::new().unwrap();
    let (mut runner, _) = with_saved_drawing_in_a_tall_window(&dir);

    choose(&mut runner, UNNAMED_INVALID);

    let message = label_area(&runner, |text| text == MORE_ROOM).expect("missing the error");
    let description = label_area(&runner, |text| text == DESCRIPTION).unwrap();
    let first = group_area(&runner, LABELS[0]).unwrap();
    let options = options_dialog(&runner).unwrap();
    assert!(inside(options, message), "{options:?} {message:?}");
    assert!(
        description.bottom() <= message.top,
        "{description:?} {message:?}"
    );
    assert!(message.bottom() <= first.top, "{message:?} {first:?}");
}

// drawが値の誤りのほかの理由で失敗すると、ダイアログの決まった場所に「描けませんでした」と出る。次に描けると、消える。
#[test]
fn other_failure_says_it_could_not_draw_until_the_next_success() {
    let dir = TempDir::new().unwrap();
    let (mut runner, path) = with_saved_drawing_in_a_tall_window(&dir);

    choose(&mut runner, "NO-SIZE");
    let message = label_area(&runner, |text| text == COULD_NOT_DRAW).expect("missing the error");
    let first = group_area(&runner, LABELS[0]).unwrap();
    assert!(message.bottom() <= first.top, "{message:?} {first:?}");
    let (failed, _) = saved_drawing(&mut runner, &path);

    choose(&mut runner, "FLOATS");

    assert_eq!(value_of(&failed, "mode"), Value::Choice("star".to_owned()));
    assert!(label_area(&runner, |text| text == COULD_NOT_DRAW).is_none());
}

// プラグインがない、使えない、互換性がないときは、ダイアログに入力欄を出さず、どれに当たるかだけを出す。
#[test]
fn dialog_says_only_why_the_arguments_cannot_be_changed() {
    for (plugin, version, message) in [
        ("absent.wasm", 1, MISSING),
        ("broken.wasm", 1, UNUSABLE),
        ("star.wasm", 5, INCOMPATIBLE),
    ] {
        let dir = TempDir::new().unwrap();
        put(dir.path(), "star.wasm", PROBE);
        put(dir.path(), "broken.wasm", b"sample");
        let file = file_with_plugin(dir.path(), plugin, version, "FFD700");
        let dialog = FakeDialog::answering(file.clone());
        dialog.open(Some(file));
        let mut runner = show(&dir, &dialog);
        press_open(&mut runner);
        press_discard(&mut runner);

        click_item(&mut runner, 0);

        let options = options_dialog(&runner).expect("missing the options dialog");
        let shown = label_area(&runner, |text| text == message)
            .unwrap_or_else(|| panic!("missing: {message}"));
        assert!(inside(options, shown), "{options:?} {shown:?}");
        assert!(
            LABELS
                .iter()
                .all(|name| group_area(&runner, name).is_none()),
            "{plugin}"
        );
    }
}

// 高さ300pxの低い窓でも、ダイアログは、窓の下端より下に出ない。窓の高さに収まらない入力欄は、ダイアログの上でホイールを回すと、ダイアログの中に出てくる。
#[test]
fn fields_below_the_window_come_into_the_dialog_with_the_wheel() {
    let dir = TempDir::new().unwrap();
    let mut runner = with_drawing_in(&dir, SHORT);
    let options = options_dialog(&runner).unwrap();
    assert!(options.bottom() <= SHORT.1, "{options:?}");
    let last = LABELS[LABELS.len() - 1];
    assert!(!inside(options, group_area(&runner, last).unwrap()));

    turn_wheel_over_the_dialog(&mut runner, -400.);

    let seed = group_area(&runner, last).unwrap();
    assert!(
        inside(options_dialog(&runner).unwrap(), seed),
        "{options:?} {seed:?}"
    );
}

// ダイアログがスクロールするときは、右の端にスクロールバーの幅の余白が空き、入力欄はスクロールバーの下に入らない。右の端を押すと、その入力欄に文字を打てる。
#[test]
fn fields_stay_left_of_the_scrollbar_in_a_scrolling_dialog() {
    let dir = TempDir::new().unwrap();
    let mut runner = with_drawing_in(&dir, SHORT);
    reveal(&mut runner, "POINTS");
    let field = input(&runner, "POINTS");
    let dialog = options_dialog(&runner).unwrap();
    assert!(
        field.area.right() + SCROLLBAR_WIDTH <= dialog.right(),
        "{dialog:?} {field:?}",
        field = field.area
    );

    click(
        &mut runner,
        (field.area.right() - 3., field.area.center().1),
    );
    runner.press_key(Key::Named(NamedKey::End));
    runner.write_text("1");
    runner.sync_and_update();

    assert_eq!(input(&runner, "POINTS").text, format!("{}1", field.text));
}

// ダイアログがスクロールするときは、右の端のスクロールバーのつまみを下へドラッグすると、中身が送られ、ウィンドウの外にあった最後の欄がダイアログの中に出る。
#[test]
fn dragging_the_scrollbar_thumb_brings_the_last_field_into_the_dialog() {
    let dir = TempDir::new().unwrap();
    let mut runner = with_drawing_in(&dir, SHORT);
    let dialog = options_dialog(&runner).unwrap();
    let last = LABELS[LABELS.len() - 1];
    assert!(!inside(dialog, group_area(&runner, last).unwrap()));

    drag_the_thumb_of_the_dialog_down(&mut runner);

    let field = group_area(&runner, last).unwrap();
    assert!(
        inside(options_dialog(&runner).unwrap(), field),
        "{dialog:?} {field:?}"
    );
}

fn drag_the_thumb_of_the_dialog_down(runner: &mut TestingRunner) {
    let dialog = options_dialog(runner).unwrap();
    let thumb = (
        f64::from(dialog.right() - SCROLLBAR_WIDTH / 2.),
        f64::from(dialog.top + 22. + 10.),
    );
    runner.move_cursor(thumb);
    runner.sync_and_update();
    runner.press_cursor(thumb);
    runner.sync_and_update();
    runner.move_cursor((thumb.0, thumb.1 + 400.));
    runner.sync_and_update();
    runner.release_cursor((thumb.0, thumb.1 + 400.));
    settle(runner);
}

// ダイアログのスクロールバーのつまみをドラッグして離したあとに上矢印キーを押しても、ダイアログの中身はスクロールしない。選択されている描画オブジェクトは上に動く。
#[test]
fn arrow_key_does_not_scroll_the_dialog() {
    let dir = TempDir::new().unwrap();
    let mut runner = with_drawing_in(&dir, SHORT);
    let last = LABELS[LABELS.len() - 1];
    let start = group_area(&runner, last).unwrap();
    drag_the_thumb_of_the_dialog_down(&mut runner);
    let field = group_area(&runner, last).unwrap();
    assert!(field.top < start.top, "{field:?} {start:?}");
    let frame = frame_areas(&runner)[0];

    send_key(&mut runner, NamedKey::ArrowUp, Modifiers::empty());

    assert_eq!(group_area(&runner, last).unwrap().top, field.top);
    let moved = frame_areas(&runner)[0];
    assert_eq!(moved.left, frame.left);
    assert!(moved.top < frame.top, "{moved:?} {frame:?}");
}

// 色を選んでも、色を選ぶ部品は開いたままで、続けて別の色を選べる。
#[test]
fn color_picker_stays_open_while_colors_are_picked() {
    let dir = TempDir::new().unwrap();
    put(dir.path(), "star.wasm", PROBE);
    let saved = file_with_drawing(dir.path(), "112233");
    let dialog = FakeDialog::answering(saved.clone());
    dialog.open(Some(saved.clone()));
    let mut runner = show_sheet_with_dialogs(dir.path(), TALL, (600, 400), 1., dialog.dialogs());
    press_open(&mut runner);
    press_discard(&mut runner);
    click_item(&mut runner, 0);
    let swatch = swatch(&runner, "Fill");

    click(&mut runner, swatch.center());
    let colors = color_area(&runner);
    click(&mut runner, colors.at(0.95, 0.05));
    click(&mut runner, colors.at(0.05, 0.95));
    click(&mut runner, (5., 5.));

    let (arguments, _) = saved_drawing(&mut runner, &saved);
    let Value::Color(fill) = value_of(&arguments, "fill") else {
        panic!("{arguments:?}");
    };
    let channel = |at: usize| u8::from_str_radix(&fill[at..at + 2], 16).unwrap();
    assert_eq!(fill.len(), 6, "{fill}");
    assert!((0..3).all(|index| channel(index * 2) < 60), "{fill}");
}

// どの入力欄とも名前の合わないエラーも、名前の空のエラーと同じく、最初の入力欄の上に出る。
#[test]
fn error_for_an_unknown_field_is_shown_above_the_fields() {
    let dir = TempDir::new().unwrap();
    let (mut runner, _) = with_saved_drawing_in_a_tall_window(&dir);

    choose(&mut runner, "UNKNOWN-INVALID");

    let message =
        label_area(&runner, |text| text == "no field has this name").expect("missing the error");
    let first = group_area(&runner, LABELS[0]).unwrap();
    assert!(message.bottom() <= first.top, "{message:?} {first:?}");
}

const ROW_HEIGHT: f32 = 20.;
const SHOWN_ROWS: usize = 6;
const MODES: usize = 17;

struct Row {
    label: String,
    area: Area,
    is_selected: bool,
}

fn row_of(node: &TestingNode) -> Option<Row> {
    let element = node.element();
    let accessibility = element.accessibility();
    (accessibility.builder.role() == AccessibilityRole::ListBoxOption).then(|| Row {
        label: accessibility.builder.label().unwrap_or_default().to_owned(),
        area: area_of(node),
        is_selected: accessibility.builder.is_selected() == Some(true),
    })
}

fn rows(runner: &TestingRunner) -> Vec<Row> {
    runner.find_many(|node, _| row_of(&node))
}

fn turn_wheel_over_the_dialog(runner: &mut TestingRunner, delta: f64) {
    let options = options_dialog(runner).unwrap();
    let at = (f64::from(options.left + 4.), f64::from(options.center().1));
    runner.scroll(at, (0., delta));
    runner.sync_and_update();
}

pub(super) fn reveal(runner: &mut TestingRunner, name: &str) {
    for _ in 0..20 {
        let options = options_dialog(runner).unwrap();
        let field = group_area(runner, name).unwrap();
        if inside(options, field) {
            settle(runner);
            return;
        }
        let delta = if field.top < options.top { 40. } else { -40. };
        turn_wheel_over_the_dialog(runner, delta);
    }
    panic!("the field never came into the dialog: {name}");
}

pub(super) fn selected_rows(runner: &TestingRunner) -> Vec<String> {
    rows(runner)
        .into_iter()
        .filter(|row| row.is_selected)
        .map(|row| row.label)
        .collect()
}

fn descendants(node: &TestingNode) -> Vec<TestingNode> {
    node.children()
        .into_iter()
        .flat_map(|child| {
            let below = descendants(&child);
            std::iter::once(child).chain(below)
        })
        .collect()
}

fn parts_of(runner: &TestingRunner, field: &str) -> Vec<TestingNode> {
    runner
        .find(|node, element| {
            let accessibility = element.accessibility();
            (accessibility.builder.role() == AccessibilityRole::Group
                && accessibility.builder.label() == Some(field))
            .then(|| descendants(&node))
        })
        .unwrap_or_else(|| panic!("missing the field: {field}"))
}

fn rows_of(runner: &TestingRunner, field: &str) -> Vec<Row> {
    parts_of(runner, field).iter().filter_map(row_of).collect()
}

fn send_list_to(runner: &mut TestingRunner, field: &str, label: &str) -> Option<Area> {
    let list = group_area(runner, field).unwrap();
    for _ in 0..MODES {
        let row = rows_of(runner, field)
            .into_iter()
            .find(|row| row.label == label)
            .unwrap_or_else(|| panic!("missing the row: {label}"));
        if inside(list, row.area) {
            return Some(row.area);
        }
        turn_wheel_over(runner, list, -ROW_HEIGHT);
    }
    None
}

pub(super) fn choose(runner: &mut TestingRunner, label: &str) {
    let row = send_list_to(runner, LABELS[0], label)
        .unwrap_or_else(|| panic!("the row never came into the list: {label}"));
    click(runner, row.center());
}

// choiceの欄は、項目のラベルを1行ずつ縦に並べた一覧である。行の高さは20pxである。今の値の行だけが選ばれた印を持つ。一覧は、6行の高さで、ダイアログの幅と窓の中に収まる。
#[test]
fn choice_lists_its_items_in_rows_and_marks_only_the_current_one() {
    let dir = TempDir::new().unwrap();
    let runner = with_drawing(&dir);

    let rows = rows(&runner);
    assert_eq!(rows.len(), MODES);
    assert_eq!(rows[0].label, "STAR");
    assert_eq!(selected_rows(&runner), ["STAR"]);
    assert!(
        rows.iter()
            .all(|row| (row.area.height - ROW_HEIGHT).abs() < 0.5)
    );
    for pair in rows.windows(2) {
        assert!(
            pair[0].area.bottom() <= pair[1].area.top + 0.5,
            "{:?}",
            pair[0].area
        );
    }
    let options = options_dialog(&runner).unwrap();
    let list = group_area(&runner, LABELS[0]).unwrap();
    let shown: Vec<&Row> = rows.iter().filter(|row| inside(list, row.area)).collect();
    assert_eq!(shown.len(), SHOWN_ROWS);
    assert!(
        options.left <= list.left && list.right() <= options.right(),
        "{options:?} {list:?}"
    );
    assert!(list.bottom() <= 768., "{list:?}");
}

// 項目の多いchoiceでも、一覧の中を送れば、いちばん下の項目まで選べる。選んだ行だけが選ばれた印を持つ。
#[test]
fn bottom_item_of_a_long_choice_is_chosen_after_scrolling_the_list() {
    let dir = TempDir::new().unwrap();
    let mut runner = with_drawing(&dir);

    choose(&mut runner, "UNKNOWN-INVALID");

    assert!(label_area(&runner, |text| text == "no field has this name").is_some());
    assert_eq!(selected_rows(&runner), ["UNKNOWN-INVALID"]);
}

// 6行より長いchoiceの一覧のスクロールバーのつまみをドラッグして離したあとに上矢印キーを押しても、一覧はスクロールしない。選択されている描画オブジェクトは1px上に動く。
#[test]
fn arrow_key_does_not_scroll_a_long_choice() {
    let dir = TempDir::new().unwrap();
    let mut runner = with_drawing(&dir);
    let list = group_area(&runner, LABELS[0]).unwrap();
    let first = rows(&runner)[0].area;
    let thumb = (
        f64::from(list.right() - SCROLLBAR_WIDTH / 2.),
        f64::from(first.top + 6.),
    );
    runner.move_cursor(thumb);
    runner.sync_and_update();
    runner.press_cursor(thumb);
    runner.sync_and_update();
    runner.move_cursor((thumb.0, thumb.1 + 40.));
    runner.sync_and_update();
    runner.release_cursor((thumb.0, thumb.1 + 40.));
    settle(&mut runner);
    let tops = row_tops(&runner, LABELS[0]);
    assert!(tops[0] < first.top, "{tops:?} {first:?}");
    let frame = frame_areas(&runner)[0];

    send_key(&mut runner, NamedKey::ArrowUp, Modifiers::empty());

    assert_eq!(row_tops(&runner, LABELS[0]), tops);
    let moved = frame_areas(&runner)[0];
    assert_eq!((moved.left, moved.top), (frame.left, frame.top - 1.));
}

const SHORT_CHOICES: &[u8] =
    include_bytes!("../../../../drawing-function/drawing-function-host/tests/plugins/short.wasm");
const COMMON_AND_ODD_DISPLAY_SCALES: [f32; 11] =
    [1., 1.25, 1.5, 1.75, 2., 1.03, 1.04, 1.05, 1.12, 1.29, 1.78];
const NEAR: f32 = 0.5;
const SCROLL_BAR_LAYER: i16 = 999;

fn nearly_inside(outer: Area, inner: Area) -> bool {
    outer.left <= inner.left + NEAR
        && inner.right() <= outer.right() + NEAR
        && outer.top <= inner.top + NEAR
        && inner.bottom() <= outer.bottom() + NEAR
}

fn turn_wheel_over(runner: &mut TestingRunner, area: Area, delta: f32) {
    let (x, y) = area.center();
    runner.scroll((f64::from(x), f64::from(y)), (0., f64::from(delta)));
    runner.sync_and_update();
}

fn row_tops(runner: &TestingRunner, field: &str) -> Vec<f32> {
    rows_of(runner, field)
        .iter()
        .map(|row| row.area.top)
        .collect()
}

fn with_plugin_at_display_scale(dir: &TempDir, plugin: &[u8], display_scale: f32) -> TestingRunner {
    put(dir.path(), "star.wasm", plugin);
    let window = (TALL.0 * display_scale, TALL.1 * display_scale);
    let mut runner =
        show_sheet_at_display_scale(dir.path(), window, (600, 400), f64::from(display_scale));
    open_menu(&mut runner);
    press(&mut runner, PROBE_NAME);
    runner
}

fn scroll_bars_of(runner: &TestingRunner, field: &str) -> usize {
    parts_of(runner, field)
        .iter()
        .filter(|node| node.element().layer() == Layer::Relative(SCROLL_BAR_LAYER))
        .count()
}

// 項目が6つ以下のchoiceの一覧は、よくある表示倍率でも半端な表示倍率でも、すべての行がその欄の中に見え、スクロールバーを持たない。ホイールを回しても、行は動かない。
#[test]
fn choice_of_up_to_six_items_shows_every_row_without_scrolling_at_common_and_odd_display_scales() {
    let mut with_scroll_bar = Vec::new();
    for display_scale in COMMON_AND_ODD_DISPLAY_SCALES {
        let dir = TempDir::new().unwrap();
        let mut runner = with_plugin_at_display_scale(&dir, SHORT_CHOICES, display_scale);
        for (field, count) in [("THREE", 3), ("SIX", 6)] {
            let group = group_area(&runner, field).unwrap();
            let rows = rows_of(&runner, field);
            assert_eq!(rows.len(), count, "{display_scale} {field}");
            assert!(
                rows.iter().all(|row| nearly_inside(group, row.area)),
                "{display_scale} {field} {group:?}"
            );
            if scroll_bars_of(&runner, field) > 0 {
                with_scroll_bar.push((display_scale, field));
            }
            let tops = row_tops(&runner, field);

            turn_wheel_over(&mut runner, group, -ROW_HEIGHT);

            assert_eq!(row_tops(&runner, field), tops, "{display_scale} {field}");
        }
    }
    assert_eq!(with_scroll_bar, []);
}

// 項目が6つを超えるchoiceの一覧は、よくある表示倍率でも半端な表示倍率でも、6行だけを見せ、スクロールバーを1つ持つ。一覧の中をホイールで送りきると、いちばん下の行の下の端が、欄の下の端に来る。一覧は欄のいちばん下にある。
#[test]
fn choice_of_over_six_items_scrolls_to_the_end_of_its_last_row_at_common_and_odd_display_scales() {
    let mut off_the_bottom = Vec::new();
    for display_scale in COMMON_AND_ODD_DISPLAY_SCALES {
        for (plugin, field) in [(SHORT_CHOICES, "SEVEN"), (PROBE, LABELS[0])] {
            let dir = TempDir::new().unwrap();
            let mut runner = with_plugin_at_display_scale(&dir, plugin, display_scale);
            let group = group_area(&runner, field).unwrap();
            let shown = rows_of(&runner, field)
                .iter()
                .filter(|row| nearly_inside(group, row.area))
                .count();
            assert_eq!(shown, SHOWN_ROWS, "{display_scale} {field}");
            assert_eq!(scroll_bars_of(&runner, field), 1, "{display_scale} {field}");

            turn_wheel_over(&mut runner, group, -ROW_HEIGHT * MODES as f32);

            let last = rows_of(&runner, field).last().unwrap().area;
            let gap = last.bottom() - group.bottom();
            if gap.abs() >= NEAR {
                off_the_bottom.push((display_scale, field, gap));
            }
        }
    }
    assert_eq!(off_the_bottom, []);
}

const WIDE: &[u8] =
    include_bytes!("../../../../drawing-function/drawing-function-host/tests/plugins/wide.wasm");
const WIDE_LABEL: &str = "NUMBER OF THE CORNERS AROUND THE MIDDLE OF THE STAR";
const WIDEST_RANGE: &str = "-2147483648 – 2147483647";

pub(super) fn with_plugin_in_a_tall_window(dir: &TempDir, plugin: &[u8]) -> TestingRunner {
    with_plugin_at_display_scale(dir, plugin, 1.)
}

fn named_ranges(runner: &TestingRunner) -> Vec<(String, Area)> {
    runner.find_many(|node, element| {
        Paragraph::try_downcast(element)
            .map(|paragraph| {
                paragraph
                    .spans
                    .iter()
                    .map(|span| span.text.to_string())
                    .collect::<String>()
            })
            .filter(|text| text.contains(" – "))
            .map(|text| (text, area_of(&node)))
    })
}

fn named_range(runner: &TestingRunner, name: &str, range: &str) -> Area {
    let text = format!("{name}   {range}");
    named_ranges(runner)
        .into_iter()
        .find(|(shown, _)| *shown == text)
        .unwrap_or_else(|| panic!("missing the text: {text}"))
        .1
}

fn shown_label(runner: &TestingRunner, text: &str) -> Area {
    label_area(runner, |shown| shown == text).unwrap_or_else(|| panic!("missing the label: {text}"))
}

fn overlaps_vertically(one: Area, other: Area) -> bool {
    one.top < other.bottom() && other.top < one.bottom()
}

// 整数と小数のフィールドは、1行である。ラベルのすぐ後ろに最小値と最大値の範囲が続き、入力欄がその右の同じ行に、ダイアログの幅に収まって出る。入力欄の右の端は、どのフィールドでも同じである。
#[test]
fn number_field_is_one_row_of_its_label_with_its_range_and_its_input_inside_the_dialog() {
    let dir = TempDir::new().unwrap();
    let runner = with_plugin_in_a_tall_window(&dir, PROBE);

    let options = options_dialog(&runner).unwrap();
    let rights = [("POINTS", "3 – 20"), ("Ratio", "0.1 – 1")].map(|(name, range)| {
        let shown = named_range(&runner, name, range);
        let entry = input(&runner, name).area;
        assert!(options.left <= shown.left, "{options:?} {shown:?}");
        assert!(shown.right() <= entry.left, "{shown:?} {entry:?}");
        assert!(shown.height <= entry.height, "{shown:?} {entry:?}");
        assert!(overlaps_vertically(shown, entry), "{shown:?} {entry:?}");
        assert!(entry.right() <= options.right(), "{options:?} {entry:?}");
        entry.right()
    });
    assert_eq!(rights[0], rights[1]);
}

// seedのフィールドも、1行である。ラベル、入力欄、「ランダム」のボタンが、この順に左から、同じ行に、ダイアログの幅に収まって出る。
#[test]
fn seed_field_is_one_row_of_its_label_its_input_and_the_random_button_inside_the_dialog() {
    let dir = TempDir::new().unwrap();
    let runner = with_plugin_in_a_tall_window(&dir, PROBE);

    let options = options_dialog(&runner).unwrap();
    let label = shown_label(&runner, "Seed");
    let entry = input(&runner, "Seed").area;
    let random = shown_label(&runner, RANDOM);
    assert!(options.left <= label.left, "{options:?} {label:?}");
    assert!(label.right() <= entry.left, "{label:?} {entry:?}");
    assert!(entry.right() <= random.left, "{entry:?} {random:?}");
    assert!(overlaps_vertically(label, entry), "{label:?} {entry:?}");
    assert!(overlaps_vertically(entry, random), "{entry:?} {random:?}");
    assert!(random.right() <= options.right(), "{options:?} {random:?}");
}

// 選択、色、シードのフィールドには、範囲が出ない。範囲が出るのは、整数と小数のフィールドだけである。
#[test]
fn only_number_fields_show_a_range() {
    let dir = TempDir::new().unwrap();

    let runner = with_plugin_in_a_tall_window(&dir, PROBE);

    let mut shown: Vec<String> = named_ranges(&runner)
        .into_iter()
        .map(|(text, _)| text)
        .collect();
    shown.sort();
    assert_eq!(shown, ["POINTS   3 – 20", "Ratio   0.1 – 1"]);
}

// colorのフィールドでは、色の見本のボタンが、ラベルの右の同じ行に、ダイアログの幅に収まって出る。
#[test]
fn swatch_of_a_color_field_is_right_of_its_label_in_the_same_row() {
    let dir = TempDir::new().unwrap();
    let runner = with_plugin_in_a_tall_window(&dir, PROBE);

    let options = options_dialog(&runner).unwrap();
    let label = shown_label(&runner, "Fill");
    let swatch = swatch(&runner, "Fill");
    assert!(label.right() <= swatch.left, "{label:?} {swatch:?}");
    assert!(overlaps_vertically(label, swatch), "{label:?} {swatch:?}");
    assert!(swatch.right() <= options.right(), "{options:?} {swatch:?}");
}

// 長いラベルは、いちばん広い整数の範囲と一緒に折り返す。入力欄は、その右の同じ行にあり、ダイアログの幅に収まる。
#[test]
fn long_label_wraps_with_the_widest_range_and_leaves_the_input_inside_the_dialog() {
    let dir = TempDir::new().unwrap();

    let runner = with_plugin_in_a_tall_window(&dir, WIDE);

    let options = options_dialog(&runner).unwrap();
    let shown = named_range(&runner, WIDE_LABEL, WIDEST_RANGE);
    let entry = input(&runner, WIDE_LABEL).area;
    assert!(options.left <= shown.left, "{options:?} {shown:?}");
    assert!(shown.height > entry.height * 2., "{shown:?} {entry:?}");
    assert!(shown.height < entry.height * 5., "{shown:?} {entry:?}");
    assert!(shown.right() <= entry.left, "{shown:?} {entry:?}");
    assert!(overlaps_vertically(shown, entry), "{shown:?} {entry:?}");
    assert!(
        options.left <= entry.left && entry.right() <= options.right(),
        "{entry:?}"
    );
}

// 描画オプションで色を選ぶパネルを開いたまま、アプリの設定のモーダルが開くと、パネルは閉じる。
#[test]
fn open_color_panel_closes_when_a_modal_dialog_is_shown() {
    let dir = TempDir::new().unwrap();
    put(dir.path(), "star.wasm", PROBE);
    let menu_bar = MenuBar::new();
    let mut runner = show_sheet_with_menu_bar(
        dir.path(),
        cancelled_dialogs(),
        AppExit::new(|| ()),
        menu_bar.clone(),
    );
    open_menu(&mut runner);
    press(&mut runner, PROBE_NAME);
    let swatch = swatch(&runner, "Fill");
    click(&mut runner, swatch.center());
    assert!(panel_area(&runner).is_some());

    menu_bar.press(MenuCommand::AppSettings);
    wait_until(&mut runner, "the app settings", |runner| {
        label_area(runner, |text| text == "アプリの設定").is_some()
    });

    assert!(panel_area(&runner).is_none());
}

// 描画オプションの色のパネルで選んだ色も、パネルの外を押して閉じると、履歴に入る。
#[test]
fn picked_drawing_color_enters_the_history_when_the_panel_is_closed() {
    let dir = TempDir::new().unwrap();
    let mut runner = with_drawing(&dir);
    let swatch = swatch(&runner, "Fill");
    click(&mut runner, swatch.center());
    type_in_panel(&mut runner, "HEX", "804020");
    assert!(saved_history(dir.path()).is_empty());

    click(&mut runner, (5., 5.));

    assert!(panel_area(&runner).is_none());
    assert_eq!(saved_history(dir.path()), ["#804020"]);
}

// 描画の色のパネルは、不透明度を扱わない。Aの欄もAのスライダーもなく、HEXの欄は、「#」と6桁である。
#[test]
fn color_panel_of_a_drawing_has_no_opacity_and_shows_six_hex_digits() {
    let dir = TempDir::new().unwrap();
    put(dir.path(), "star.wasm", PROBE);
    let saved = file_with_drawing(dir.path(), "112233");
    let dialog = FakeDialog::answering(saved.clone());
    dialog.open(Some(saved.clone()));
    let mut runner = show_sheet_with_dialogs(dir.path(), TALL, (600, 400), 1., dialog.dialogs());
    press_open(&mut runner);
    press_discard(&mut runner);
    click_item(&mut runner, 0);
    let swatch = swatch(&runner, "Fill");

    click(&mut runner, swatch.center());

    assert!(panel_area(&runner).is_some());
    assert!(group_area(&runner, "A").is_none());
    assert!(slider(&runner, "Aのスライダー").is_none());
    assert!(slider(&runner, "Rのスライダー").is_some());
    assert_eq!(input(&runner, "HEX").text, "#112233");
}

// 描画の色の見本は、どこも、その色で塗られる。
#[test]
fn swatch_of_a_drawing_color_is_painted_with_the_plain_color() {
    let dir = TempDir::new().unwrap();
    put(dir.path(), "star.wasm", PROBE);
    let saved = file_with_drawing(dir.path(), "FF0000");
    let dialog = FakeDialog::answering(saved.clone());
    dialog.open(Some(saved.clone()));
    let mut runner = show_sheet_with_dialogs(dir.path(), TALL, (600, 400), 1., dialog.dialogs());
    press_open(&mut runner);
    press_discard(&mut runner);
    click_item(&mut runner, 0);
    let swatch = swatch(&runner, "Fill");
    let cell = swatch.height / 2.;
    let first = (swatch.left + cell / 2., swatch.top + cell / 2.);
    let second = (swatch.left + cell * 1.5, swatch.top + cell / 2.);

    let painted = [first, second].map(|at| painted_color(&mut runner, at));

    assert_eq!(painted, [[255, 0, 0]; 2]);
}

// 描画の色のパネルのHEXの欄に、赤、緑、青の6桁を打つと、保存した描画の色は、その6桁の大文字になる。
#[test]
fn typed_six_hex_digits_become_the_drawing_color() {
    let dir = TempDir::new().unwrap();
    put(dir.path(), "star.wasm", PROBE);
    let saved = file_with_drawing(dir.path(), "112233");
    let dialog = FakeDialog::answering(saved.clone());
    dialog.open(Some(saved.clone()));
    let mut runner = show_sheet_with_dialogs(dir.path(), TALL, (600, 400), 1., dialog.dialogs());
    press_open(&mut runner);
    press_discard(&mut runner);
    click_item(&mut runner, 0);
    let swatch = swatch(&runner, "Fill");
    click(&mut runner, swatch.center());

    type_in_panel(&mut runner, "HEX", "4455aa");

    assert_eq!(input(&runner, "R").text, "68");
    click(&mut runner, (5., 5.));
    let (arguments, _) = saved_drawing(&mut runner, &saved);
    assert_eq!(
        value_of(&arguments, "fill"),
        Value::Color("4455AA".to_owned())
    );
}

// 描画の色のパネルのHEXの欄に、不透明度を足した8桁を一度に入れても、描画の色は変わらない。
#[test]
fn eight_hex_digits_entered_at_once_leave_the_drawing_color() {
    let dir = TempDir::new().unwrap();
    put(dir.path(), "star.wasm", PROBE);
    let saved = file_with_drawing(dir.path(), "112233");
    let dialog = FakeDialog::answering(saved.clone());
    dialog.open(Some(saved.clone()));
    let mut runner = show_sheet_with_dialogs(dir.path(), TALL, (600, 400), 1., dialog.dialogs());
    press_open(&mut runner);
    press_discard(&mut runner);
    click_item(&mut runner, 0);
    let swatch = swatch(&runner, "Fill");
    click(&mut runner, swatch.center());

    type_in_panel(&mut runner, "HEX", "44556677");

    assert_eq!(input(&runner, "R").text, "17");
    click(&mut runner, (5., 5.));
    let (arguments, _) = saved_drawing(&mut runner, &saved);
    assert_eq!(
        value_of(&arguments, "fill"),
        Value::Color("112233".to_owned())
    );
}

pub(super) fn choose_language(
    runner: &mut TestingRunner,
    menus: [&str; 2],
    language: &str,
    close: &str,
) {
    for text in menus {
        press(runner, text);
    }
    press(runner, language);
    press(runner, close);
}

fn shows_mode_texts(runner: &TestingRunner, (mode, item, message): (&str, &str, &str)) -> bool {
    group_area(runner, mode).is_some()
        && rows(runner).iter().any(|row| row.label == item)
        && label_area(runner, |text| text == message).is_some()
}

const JAPANESE_TEXTS: (&str, &str, &str) = ("モード", UNNAMED_INVALID, MORE_ROOM);
const ENGLISH_TEXTS: (&str, &str, &str) = ("Mode", "UNNAMED-INVALID", "the star needs more room");

// 日本語の画面では、描画オプションの欄の名前、選択肢、確かめのメッセージは、プラグインが返した日本語の文字である。日本語の文字のない欄と選択肢は、英語の文字である。
#[test]
fn drawing_options_show_the_japanese_texts_of_the_plugin_in_japanese() {
    let dir = TempDir::new().unwrap();
    let (mut runner, _) = with_saved_drawing_in_a_tall_window(&dir);

    choose(&mut runner, UNNAMED_INVALID);

    assert!(shows_mode_texts(&runner, JAPANESE_TEXTS));
    assert!(!shows_mode_texts(&runner, ENGLISH_TEXTS));
    assert!(group_area(&runner, "POINTS").is_some());
    assert_eq!(rows(&runner)[0].label, "STAR");
}

// アプリの設定で言語を英語に変えると、その場で、描画オプションの欄の名前、選択肢、確かめのメッセージが英語の文字になる。日本語に戻すと、日本語の文字に戻る。描画オブジェクトの引数とSVGは変わらない。
#[test]
fn changing_the_language_changes_the_texts_of_the_plugin_at_once() {
    let dir = TempDir::new().unwrap();
    let (mut runner, path) = with_saved_drawing_in_a_tall_window(&dir);
    choose(&mut runner, UNNAMED_INVALID);
    let before = saved_drawing(&mut runner, &path);

    choose_language(
        &mut runner,
        ["ファイル", "アプリの設定..."],
        "English",
        "Close",
    );

    assert!(shows_mode_texts(&runner, ENGLISH_TEXTS));
    assert!(!shows_mode_texts(&runner, JAPANESE_TEXTS));
    assert_eq!(selected_rows(&runner), ["UNNAMED-INVALID"]);

    choose_language(&mut runner, ["File", "App settings..."], "日本語", "閉じる");

    assert!(shows_mode_texts(&runner, JAPANESE_TEXTS));
    assert_eq!(saved_drawing(&mut runner, &path), before);
}

fn shows_title(runner: &TestingRunner, (name, description): (&str, &str)) -> bool {
    label_area(runner, |text| text == name).is_some()
        && label_area(runner, |text| text == description).is_some()
}

// アプリの設定で言語を英語に変えると、その場で、描画オプションの表示名と解説が英語の文字になる。日本語に戻すと、日本語の文字に戻る。
#[test]
fn changing_the_language_changes_the_name_and_the_description_in_the_options_at_once() {
    let dir = TempDir::new().unwrap();
    let mut runner = with_drawing(&dir);
    assert!(shows_title(&runner, (PROBE_NAME, DESCRIPTION)));

    choose_language(
        &mut runner,
        ["ファイル", "アプリの設定..."],
        "English",
        "Close",
    );

    assert!(shows_title(
        &runner,
        (ENGLISH_PROBE_NAME, ENGLISH_DESCRIPTION)
    ));
    assert!(label_area(&runner, |text| text == PROBE_NAME).is_none());
    assert!(label_area(&runner, |text| text == DESCRIPTION).is_none());

    choose_language(&mut runner, ["File", "App settings..."], "日本語", "閉じる");

    assert!(shows_title(&runner, (PROBE_NAME, DESCRIPTION)));
    assert!(label_area(&runner, |text| text == ENGLISH_DESCRIPTION).is_none());
}
