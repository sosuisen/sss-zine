use std::{fs, path::Path};

use freya::prelude::{AccessibilityRole, Key, NamedKey};
use freya_testing::prelude::*;
use tempfile::TempDir;

use super::drawing_options::choose_language;
use super::format_spacing::dialog_area;
use super::leaving::{has_question, launch};
use super::saving::FakeDialog;
use super::sheet_view::{
    Area, area_of, label_area, named_areas, painted_color, sheet_area, show_sheet,
};
use super::text::{add_sample_text, click, items, labelled_areas, text_areas};
use super::waiting::{settle, wait_until};

const ADD_SHAPE: &str = "図形を追加";
const ADD_TEXT: &str = "テキストを追加";
pub(super) const PANEL: &str = "オブジェクトパネル";

fn add_shape_button(runner: &TestingRunner) -> Area {
    add_shape_button_named(runner, ADD_SHAPE)
}

fn add_shape_button_named(runner: &TestingRunner, name: &str) -> Area {
    label_area(runner, |text| text == name).expect("missing the add shape button")
}

const TOOLBAR: &str = "ツールバー";
const WIDE_FOLDER: &str = "a-folder-with-a-name-long-enough-to-reach-the-text-options";
const DIVIDER: &str = "仕切り";
const EXPORT: &str = "書き出す";

fn is_inside(outer: Area, inner: Area) -> bool {
    outer.left <= inner.left
        && inner.right() <= outer.right()
        && outer.top <= inner.top
        && inner.bottom() <= outer.bottom()
}

// ツールバーでは、「書き出す」の右に仕切りがあり、その右に「テキストを追加」と「図形を追加」が、この順に並ぶ。2つのボタンは、オブジェクトパネルにはない。
#[test]
fn add_buttons_follow_a_divider_after_the_export_button_in_the_toolbar() {
    let dir = TempDir::new().unwrap();
    let runner = show_sheet(dir.path(), (1024., 768.), (600, 400));

    let toolbar = labelled_areas(&runner, TOOLBAR)[0];
    let panel = labelled_areas(&runner, PANEL)[0];
    let export = label_area(&runner, |text| text == EXPORT).unwrap();
    let divider = labelled_areas(&runner, DIVIDER)[0];
    let add_text = label_area(&runner, |text| text == ADD_TEXT).unwrap();
    let add_shape = add_shape_button(&runner);
    assert!(export.right() <= divider.left, "{export:?} {divider:?}");
    assert!(divider.right() <= add_text.left, "{divider:?} {add_text:?}");
    assert!(
        add_text.right() <= add_shape.left,
        "{add_text:?} {add_shape:?}"
    );
    for area in [divider, add_text, add_shape] {
        assert!(is_inside(toolbar, area), "{toolbar:?} {area:?}");
    }
    for name in [ADD_TEXT, ADD_SHAPE] {
        let areas = named_areas(&runner, name);
        assert_eq!(areas.len(), 1, "{name} {areas:?}");
        assert!(areas[0].right() <= panel.left, "{name} {panel:?} {areas:?}");
    }
}

// 最小の大きさのウィンドウでも、ツールバーの6つのボタンと仕切りは、すべてツールバーの中にある。「テキストを追加」と「図形を追加」は、押せる。
#[test]
fn toolbar_buttons_fit_and_work_in_the_smallest_window() {
    let dir = TempDir::new().unwrap();
    put(dir.path(), "star.wasm", PROBE);
    let mut runner = show_sheet(dir.path(), sss_zine_ui::MIN_WINDOW_SIZE, (600, 400));

    let toolbar = labelled_areas(&runner, TOOLBAR)[0];
    let buttons = ["新規作成", "開く", "保存", EXPORT, ADD_TEXT, ADD_SHAPE]
        .map(|name| label_area(&runner, |text| text == name).expect(name));
    for area in buttons
        .into_iter()
        .chain([labelled_areas(&runner, DIVIDER)[0]])
    {
        assert!(is_inside(toolbar, area), "{toolbar:?} {area:?}");
    }
    add_sample_text(&mut runner);
    assert_eq!(text_areas(&runner).len(), 1);
    open_menu(&mut runner);
    assert!(shown(&runner, PROBE_NAME).is_some());
}

fn painted_divider(runner: &TestingRunner) -> Area {
    runner
        .find(|node, element| {
            (element.accessibility().builder.label() == Some(DIVIDER)).then(|| {
                let area = node.layout().visible_area();
                Area {
                    left: area.min_x(),
                    top: area.min_y(),
                    width: area.width(),
                    height: area.height(),
                }
            })
        })
        .expect("missing the divider")
}

// 仕切りは、ツールバーの背景と違う色の、縦に長い線として描かれる。
#[test]
fn divider_is_painted_as_a_vertical_line_in_another_color_than_the_toolbar() {
    let dir = TempDir::new().unwrap();
    let mut runner = show_sheet(dir.path(), (1024., 768.), (600, 400));

    let export = label_area(&runner, |text| text == EXPORT).unwrap();
    let divider = painted_divider(&runner);
    assert!(divider.height > divider.width * 4., "{divider:?}");
    let (x, y) = divider.center();
    let gap = ((export.right() + divider.left) / 2., y);
    assert_ne!(
        painted_color(&mut runner, (x, y)),
        painted_color(&mut runner, gap)
    );
}

// 最小の大きさのウィンドウで、長い名前のサブメニューが右に収まらないときも、サブメニューは左へずれて、ウィンドウの中に収まる。
#[test]
fn long_submenu_shifts_left_to_stay_inside_the_smallest_window() {
    let dir = TempDir::new().unwrap();
    put(dir.path(), &format!("shapes/{LONG_FILE}"), b"sample");
    let (width, height) = sss_zine_ui::MIN_WINDOW_SIZE;
    let mut runner = show_sheet(dir.path(), (width, height), (600, 400));
    open_menu(&mut runner);
    press(&mut runner, "shapes");

    let window = Area {
        left: 0.,
        top: 0.,
        width,
        height,
    };
    let menus = role_areas(&runner, AccessibilityRole::Menu);
    assert_eq!(menus.len(), 2, "{menus:?}");
    for menu in menus {
        assert!(is_inside(window, menu), "{menu:?}");
    }
    let item = shown(&runner, LONG_NAME).expect("missing the long item");
    assert!(is_inside(window, item), "{item:?}");
}

// 「図形を追加」のメニューとサブメニューは、ツールバーの「図形を追加」のボタンより下に、窓の中に収まって出る。
#[test]
fn menu_and_submenu_open_below_the_add_shape_button_inside_the_window() {
    let dir = TempDir::new().unwrap();
    put(dir.path(), "shapes/round/circle.wasm", b"sample");
    let mut runner = show_sheet(dir.path(), (1024., 768.), (600, 400));
    open_menu(&mut runner);
    press(&mut runner, "shapes");
    press(&mut runner, "round");

    let button = add_shape_button(&runner);
    let window = Area {
        left: 0.,
        top: 0.,
        width: 1024.,
        height: 768.,
    };
    let menus = role_areas(&runner, AccessibilityRole::Menu);
    assert_eq!(menus.len(), 3, "{menus:?}");
    for menu in menus {
        assert!(menu.top >= button.bottom() - 1., "{menu:?} {button:?}");
        assert!(is_inside(window, menu), "{menu:?}");
    }
    assert!(shown(&runner, "circle").is_some());
}

pub(super) const PROBE: &[u8] =
    include_bytes!("../../../../drawing-function/drawing-function-host/tests/plugins/probe.wasm");
pub(super) const PROBE_NAME: &str = "プローブ";
pub(super) const ENGLISH_PROBE_NAME: &str = "Probe";

pub(super) fn put(settings_dir: &Path, location: &str, bytes: &[u8]) {
    let path = settings_dir.join("drawing-functions").join(location);
    fs::create_dir_all(path.parent().unwrap()).unwrap();
    fs::write(path, bytes).unwrap();
}

pub(super) fn open_menu(runner: &mut TestingRunner) {
    let button = add_shape_button(runner);
    click(runner, button.center());
}

pub(super) fn shown(runner: &TestingRunner, text: &str) -> Option<Area> {
    label_area(runner, |label| label == text)
}

// 「図形を追加」を押すと、メニューに、描画関数が場所の順に並ぶ。名前は、メタデータの表示名である。メタデータを読めないものは、拡張子`.wasm`を外したファイルの名前である。
#[test]
fn menu_lists_the_drawing_functions_by_their_names() {
    let dir = TempDir::new().unwrap();
    put(dir.path(), "star.wasm", PROBE);
    put(dir.path(), "broken.wasm", b"sample");
    let mut runner = show_sheet(dir.path(), (1024., 768.), (600, 400));

    open_menu(&mut runner);

    let broken = shown(&runner, "broken").expect("missing the file name");
    let probe = shown(&runner, PROBE_NAME).expect("missing the name in the metadata");
    assert!(broken.bottom() <= probe.top);
}

// アプリの設定で言語を英語に変えると、その場で、メニューの描画関数の名前が英語の表示名になる。並びは場所の順のままである。日本語に戻すと、日本語の表示名に戻る。
#[test]
fn changing_the_language_changes_the_names_in_the_menu_at_once() {
    let dir = TempDir::new().unwrap();
    put(dir.path(), "a.wasm", PROBE);
    put(dir.path(), "broken.wasm", b"sample");
    let mut runner = show_sheet(dir.path(), (1024., 768.), (600, 400));

    choose_language(
        &mut runner,
        ["ファイル", "アプリの設定..."],
        "English",
        "Close",
    );
    let button = add_shape_button_named(&runner, "Add a shape");
    click(&mut runner, button.center());

    let probe = shown(&runner, ENGLISH_PROBE_NAME).expect("missing the English name");
    let broken = shown(&runner, "broken").expect("missing the file name");
    assert!(probe.bottom() <= broken.top);
    assert!(shown(&runner, PROBE_NAME).is_none());

    press_escape(&mut runner);
    choose_language(&mut runner, ["File", "App settings..."], "日本語", "閉じる");
    open_menu(&mut runner);

    assert!(shown(&runner, PROBE_NAME).is_some());
    assert!(shown(&runner, ENGLISH_PROBE_NAME).is_none());
}

pub(super) fn press(runner: &mut TestingRunner, text: &str) {
    let area = shown(runner, text).unwrap_or_else(|| panic!("missing: {text}"));
    click(runner, area.center());
}

// サブフォルダーは、フォルダーの名前のサブメニューになる。サブメニューを開くと、中の描画関数とサブフォルダーが並ぶ。
#[test]
fn subfolders_are_submenus_with_the_folder_names() {
    let dir = TempDir::new().unwrap();
    put(dir.path(), "star.wasm", PROBE);
    put(dir.path(), "shapes/round/circle.wasm", b"sample");
    let mut runner = show_sheet(dir.path(), (1024., 768.), (600, 400));
    open_menu(&mut runner);
    assert!(shown(&runner, "round").is_none());

    press(&mut runner, "shapes");
    assert!(shown(&runner, "circle").is_none());
    press(&mut runner, "round");

    assert!(shown(&runner, "circle").is_some());
    assert!(shown(&runner, PROBE_NAME).is_some());
}

pub(super) const DRAWING_OBJECT: &str = "描画オブジェクト";

const OPENS_A_SUBMENU: &str = "サブメニューを開く";

fn row_of(runner: &TestingRunner, text: &str) -> Area {
    let name = shown(runner, text).unwrap_or_else(|| panic!("missing: {text}"));
    role_areas(runner, AccessibilityRole::MenuItem)
        .into_iter()
        .filter(|item| item.contains(name.center()))
        .max_by(|a, b| a.left.total_cmp(&b.left))
        .unwrap_or_else(|| panic!("missing the row of {text}"))
}

fn assert_mark_at_the_right_end(mark: &Area, runner: &TestingRunner, text: &str) {
    let name = shown(runner, text).unwrap();
    let row = row_of(runner, text);
    assert!(mark.width > 0. && mark.height > 0., "{mark:?}");
    assert!(name.right() <= mark.left, "{name:?} {mark:?}");
    assert!(mark.right() <= row.right(), "{mark:?} {row:?}");
    assert!(
        row.right() - mark.right() < mark.width * 1.5,
        "{mark:?} {row:?}"
    );
    assert!(
        row.top <= mark.top && mark.bottom() <= row.bottom(),
        "{mark:?} {row:?}"
    );
    assert!(
        (mark.center().1 - row.center().1).abs() <= 1.,
        "{mark:?} {row:?}"
    );
}

// フォルダーの項目には、行の右端に、サブメニューが開くことを示すアイコンがある。描画関数の項目には、ない。サブメニューの中のフォルダーにも、同じようにある。
#[test]
fn folders_have_a_mark_at_the_right_end_of_their_rows() {
    let dir = TempDir::new().unwrap();
    put(dir.path(), "star.wasm", PROBE);
    put(dir.path(), "shapes/round/circle.wasm", b"sample");
    let mut runner = show_sheet(dir.path(), (1024., 768.), (600, 400));

    open_menu(&mut runner);
    let marks = labelled_areas(&runner, OPENS_A_SUBMENU);
    assert_eq!(marks.len(), 1, "{marks:?}");
    let outer = marks[0];
    assert_mark_at_the_right_end(&outer, &runner, "shapes");
    assert!(!row_of(&runner, PROBE_NAME).contains(outer.center()));

    press(&mut runner, "shapes");
    let marks = labelled_areas(&runner, OPENS_A_SUBMENU);
    assert_eq!(marks.len(), 2, "{marks:?}");
    let inner = marks
        .iter()
        .find(|mark| **mark != outer)
        .expect("missing the mark of the inner folder");
    assert_mark_at_the_right_end(inner, &runner, "round");
}

fn wait_for_a_light_color(runner: &mut TestingRunner, at: (f32, f32)) -> [u8; 3] {
    let is_light = |color: [u8; 3]| color.iter().all(|&value| value > 128);
    wait_until(runner, &format!("a light color at {at:?}"), |runner| {
        is_light(painted_color(runner, at))
    });
    painted_color(runner, at)
}

// フォルダーのアイコンは、メニューの文字と同じ明るい色で描かれ、メニューの暗い背景の上で見える。
#[test]
fn mark_of_a_folder_is_painted_in_a_light_color_on_the_dark_menu() {
    let dir = TempDir::new().unwrap();
    put(dir.path(), "shapes/circle.wasm", b"sample");
    let mut runner = show_sheet(dir.path(), (1024., 768.), (600, 400));
    open_menu(&mut runner);
    let mark = labelled_areas(&runner, OPENS_A_SUBMENU)[0];
    let row = row_of(&runner, "shapes");

    let painted = wait_for_a_light_color(&mut runner, mark.center());

    let background = painted_color(&mut runner, (row.left + 3., row.center().1));
    assert!(painted.iter().all(|&value| value > 128), "{painted:?}");
    assert!(
        background.iter().all(|&value| value < 100),
        "{background:?}"
    );
}

// 日本語の名前のフォルダーでも、アイコンは、行の右端で、名前と同じ高さにある。
#[test]
fn mark_of_a_folder_with_a_japanese_name_is_level_with_the_name() {
    let dir = TempDir::new().unwrap();
    put(dir.path(), "サンプル/circle.wasm", b"sample");
    let mut runner = show_sheet(dir.path(), (1024., 768.), (600, 400));

    open_menu(&mut runner);

    let mark = labelled_areas(&runner, OPENS_A_SUBMENU)[0];
    let name = shown(&runner, "サンプル").unwrap();
    assert_mark_at_the_right_end(&mark, &runner, "サンプル");
    assert!(
        (mark.center().1 - name.center().1).abs() <= 1.,
        "{mark:?} {name:?}"
    );
}

fn colors_right_of_the_mark(runner: &mut TestingRunner, name: &str) -> Vec<[u8; 3]> {
    let picture = image::load_from_memory(runner.render().as_bytes())
        .unwrap()
        .to_rgb8();
    let row = row_of(runner, name);
    let mark = labelled_areas(runner, OPENS_A_SUBMENU)
        .into_iter()
        .find(|mark| row.contains(mark.center()))
        .unwrap_or_else(|| panic!("missing the mark of {name}"));
    let columns = mark.right().ceil() as u32 + 1..row.right().floor() as u32 - 1;
    assert!(!columns.is_empty(), "no room right of the mark of {name}");
    (mark.top.ceil() as u32..mark.bottom().floor() as u32)
        .flat_map(|y| columns.clone().map(move |x| (x, y)))
        .map(|(x, y)| picture.get_pixel(x, y).0)
        .collect()
}

fn assert_nothing_is_painted_right_of_the_marks(names: [&str; 2]) {
    let dir = TempDir::new().unwrap();
    for name in names {
        put(dir.path(), &format!("{name}/circle.wasm"), b"sample");
    }
    let mut runner = show_sheet(dir.path(), (1024., 768.), (600, 400));
    open_menu(&mut runner);
    let mark = labelled_areas(&runner, OPENS_A_SUBMENU)[0];
    wait_for_a_light_color(&mut runner, mark.center());

    for name in names {
        let colors = colors_right_of_the_mark(&mut runner, name);
        let different = colors.iter().filter(|color| *color != &colors[0]).count();
        assert_eq!(different, 0, "of {} pixels right of {name}", colors.len());
    }
}

// フォルダーの名前は、アイコンの上にも右にも、もう1度は描かれない。アイコンの右の余白は、長い名前のフォルダーでも、1つの色である。
#[test]
fn name_of_a_folder_is_not_painted_again_right_of_its_mark() {
    assert_nothing_is_painted_right_of_the_marks(["MMMMMMMM", "iiiiiiii"]);
}

// 日本語の名前のフォルダーでも、アイコンの右の余白は、1つの色である。
#[test]
fn japanese_name_of_a_folder_is_not_painted_again_right_of_its_mark() {
    assert_nothing_is_painted_right_of_the_marks(["サンプルの図形", "テスト"]);
}

// フォルダーの項目は、アイコンの上を押しても、サブメニューが開く。
#[test]
fn pressing_the_mark_of_a_folder_opens_its_submenu() {
    let dir = TempDir::new().unwrap();
    put(dir.path(), "shapes/circle.wasm", b"sample");
    let mut runner = show_sheet(dir.path(), (1024., 768.), (600, 400));
    open_menu(&mut runner);

    let mark = labelled_areas(&runner, OPENS_A_SUBMENU)[0];
    click(&mut runner, mark.center());

    assert!(shown(&runner, "circle").is_some());
}

// メニューの描画関数を選ぶと、その描画関数の描画オブジェクトが、台紙とオブジェクトパネルに加わる。メニューは閉じる。
#[test]
fn choosing_a_drawing_function_adds_its_drawing() {
    let dir = TempDir::new().unwrap();
    put(dir.path(), "shapes/star.wasm", PROBE);
    let mut runner = show_sheet(dir.path(), (1024., 768.), (600, 400));
    open_menu(&mut runner);
    press(&mut runner, "shapes");

    press(&mut runner, PROBE_NAME);

    assert_eq!(labelled_areas(&runner, DRAWING_OBJECT).len(), 1);
    let names: Vec<String> = items(&runner).into_iter().map(|item| item.name).collect();
    assert_eq!(names, [PROBE_NAME]);
    assert!(role_areas(&runner, AccessibilityRole::Menu).is_empty());
}

const NO_FUNCTIONS: &str = "描画関数がありません";

// 描画関数がないときは、メニューに、ないことが出る。
#[test]
fn menu_tells_that_there_are_no_drawing_functions() {
    let dir = TempDir::new().unwrap();
    let mut runner = show_sheet(dir.path(), (1024., 768.), (600, 400));

    open_menu(&mut runner);

    assert!(shown(&runner, NO_FUNCTIONS).is_some());
}

// メニューの外を押すと、メニューが閉じ、描画オブジェクトは加わらない。
#[test]
fn pressing_outside_the_menu_closes_it() {
    let dir = TempDir::new().unwrap();
    put(dir.path(), "star.wasm", PROBE);
    let mut runner = show_sheet(dir.path(), (1024., 768.), (600, 400));
    open_menu(&mut runner);

    let sheet = sheet_area(&runner);
    click(&mut runner, sheet.center());

    assert!(role_areas(&runner, AccessibilityRole::Menu).is_empty());
    assert!(labelled_areas(&runner, DRAWING_OBJECT).is_empty());
}

pub(super) const REFUSING: &[u8] = include_bytes!(
    "../../../../drawing-function/drawing-function-host/tests/plugins/refusing.wasm"
);
pub(super) const UNUSABLE: &str = "このプラグインは使えません。";

fn with_plugin(dir: &TempDir, bytes: &[u8]) -> TestingRunner {
    put(dir.path(), "shapes/sample.wasm", bytes);
    let mut runner = show_sheet(dir.path(), (1024., 768.), (600, 400));
    open_menu(&mut runner);
    press(&mut runner, "shapes");
    press(&mut runner, PROBE_NAME);
    runner
}

// 使えないプラグインを選ぶと、エラーのダイアログに、描画関数の名前と、使えないことが出る。描画オブジェクトは加わらない。
#[test]
fn choosing_an_unusable_plugin_shows_an_error_dialog() {
    let dir = TempDir::new().unwrap();

    let runner = with_plugin(&dir, REFUSING);

    assert!(shown(&runner, UNUSABLE).is_some());
    assert!(shown(&runner, PROBE_NAME).is_some());
    assert!(labelled_areas(&runner, DRAWING_OBJECT).is_empty());
}

const INVALID: &[u8] =
    include_bytes!("../../../../drawing-function/drawing-function-host/tests/plugins/invalid.wasm");
const NOT_DRAWN: &str = "図形を描けませんでした。";

// `draw`がバリデーションエラーを返すと、ダイアログに、描けなかったことと、エラーの名前とメッセージが出る。
#[test]
fn validation_errors_of_draw_are_shown_in_the_dialog() {
    let dir = TempDir::new().unwrap();

    let runner = with_plugin(&dir, INVALID);

    assert!(shown(&runner, NOT_DRAWN).is_some());
    assert!(shown(&runner, "points: round corners need 12 points or fewer").is_some());
    assert!(labelled_areas(&runner, DRAWING_OBJECT).is_empty());
}

const SIZELESS: &[u8] = include_bytes!(
    "../../../../drawing-function/drawing-function-host/tests/plugins/sizeless.wasm"
);
const OK: &str = "OK";

// `draw`がほかの形で失敗すると、ダイアログに、描けなかったことだけが出る。
#[test]
fn other_failures_of_draw_are_shown_in_the_dialog() {
    let dir = TempDir::new().unwrap();

    let runner = with_plugin(&dir, SIZELESS);

    assert!(shown(&runner, NOT_DRAWN).is_some());
    assert!(label_area(&runner, |label| label.contains(": ")).is_none());
    assert!(labelled_areas(&runner, DRAWING_OBJECT).is_empty());
}

// ダイアログのOKを押すと、ダイアログが閉じる。同じ描画関数をもう一度選ぶと、ダイアログがまた出る。
#[test]
fn ok_closes_the_dialog_and_the_same_failure_shows_it_again() {
    let dir = TempDir::new().unwrap();
    let mut runner = with_plugin(&dir, REFUSING);

    press(&mut runner, OK);
    assert!(shown(&runner, UNUSABLE).is_none());

    open_menu(&mut runner);
    press(&mut runner, "shapes");
    press(&mut runner, PROBE_NAME);
    assert!(shown(&runner, UNUSABLE).is_some());
}

fn press_escape(runner: &mut TestingRunner) {
    runner.press_key(Key::Named(NamedKey::Escape));
    runner.sync_and_update();
}

// Escを押すと、メニューが閉じる。
#[test]
fn escape_closes_the_menu() {
    let dir = TempDir::new().unwrap();
    put(dir.path(), "star.wasm", PROBE);
    let mut runner = show_sheet(dir.path(), (1024., 768.), (600, 400));
    open_menu(&mut runner);

    press_escape(&mut runner);

    assert!(role_areas(&runner, AccessibilityRole::Menu).is_empty());
}

// Escを押すと、エラーのダイアログが閉じる。
#[test]
fn escape_closes_the_error_dialog() {
    let dir = TempDir::new().unwrap();
    let mut runner = with_plugin(&dir, REFUSING);

    press_escape(&mut runner);

    assert!(shown(&runner, UNUSABLE).is_none());
}

pub(super) fn panel_names(runner: &TestingRunner) -> Vec<String> {
    items(runner).into_iter().map(|item| item.name).collect()
}

// メニューが開いている間と、エラーのダイアログが出ている間は、選択しているテキストに文字が入らない。
#[test]
fn typing_does_not_reach_the_selected_text_behind_the_menu_or_the_dialog() {
    let dir = TempDir::new().unwrap();
    put(dir.path(), "sample.wasm", REFUSING);
    let mut runner = show_sheet(dir.path(), (1024., 768.), (600, 400));
    add_sample_text(&mut runner);
    let before = panel_names(&runner);

    open_menu(&mut runner);
    runner.write_text("x");
    runner.sync_and_update();
    let behind_the_menu = panel_names(&runner);
    press(&mut runner, PROBE_NAME);
    runner.write_text("y");
    runner.sync_and_update();

    assert!(shown(&runner, UNUSABLE).is_some());
    assert_eq!(behind_the_menu, before);
    assert_eq!(panel_names(&runner), before);
}

const LONG_NAME: &str = "a-sample-drawing-function-with-a-long-name";
const LONG_FILE: &str = "a-sample-drawing-function-with-a-long-name.wasm";

pub(super) fn role_areas(runner: &TestingRunner, role: AccessibilityRole) -> Vec<Area> {
    runner.find_many(|node, element| {
        (element.accessibility().builder.role() == role).then(|| area_of(&node))
    })
}

fn open_nested_menus(dir: &TempDir) -> TestingRunner {
    put(dir.path(), "star.wasm", PROBE);
    put(dir.path(), LONG_FILE, b"sample");
    put(dir.path(), "shapes/round/circle.wasm", b"sample");
    let mut runner = show_sheet(dir.path(), (1024., 768.), (600, 400));
    open_menu(&mut runner);
    press(&mut runner, "shapes");
    press(&mut runner, "round");
    runner
}

// メニューとサブメニューは、内容に合う幅で出て、ウィンドウの全幅には広がらない。
#[test]
fn menus_are_not_as_wide_as_the_window() {
    let dir = TempDir::new().unwrap();

    let runner = open_nested_menus(&dir);

    let menus = role_areas(&runner, AccessibilityRole::Menu);
    assert_eq!(menus.len(), 3);
    assert!(
        menus.iter().all(|menu| menu.width < 1024. / 2.),
        "{menus:?}"
    );
}

fn assert_same_widths(items: &[Area]) {
    assert!(
        items
            .iter()
            .all(|item| (item.width - items[0].width).abs() < 0.5),
        "{items:?}"
    );
}

// メニューとサブメニューのそれぞれで、項目は、いちばん長い項目と同じ幅である。
#[test]
fn items_of_a_menu_are_as_wide_as_the_widest_one() {
    let dir = TempDir::new().unwrap();
    put(dir.path(), "star.wasm", PROBE);
    put(dir.path(), LONG_FILE, b"sample");
    put(dir.path(), "shapes/circle.wasm", b"sample");
    put(dir.path(), &format!("shapes/{LONG_FILE}"), b"sample");
    let mut runner = show_sheet(dir.path(), (1024., 768.), (600, 400));

    open_menu(&mut runner);
    let top = role_areas(&runner, AccessibilityRole::MenuItem);
    press(&mut runner, "shapes");
    let submenu: Vec<Area> = role_areas(&runner, AccessibilityRole::MenuItem)
        .into_iter()
        .filter(|item| !top.contains(item))
        .collect();

    assert_eq!(top.len(), 3);
    assert_same_widths(&top);
    assert_eq!(submenu.len(), 2);
    assert_same_widths(&submenu);
}

// 短い名前の項目も、行の右端を押せば選べる。
#[test]
fn a_short_item_is_chosen_at_the_right_end_of_its_row() {
    let dir = TempDir::new().unwrap();
    put(dir.path(), "star.wasm", PROBE);
    put(dir.path(), LONG_FILE, b"sample");
    let mut runner = show_sheet(dir.path(), (1024., 768.), (600, 400));
    open_menu(&mut runner);
    let label = shown(&runner, PROBE_NAME).unwrap();
    let long = shown(&runner, LONG_NAME).unwrap();
    let row = role_areas(&runner, AccessibilityRole::MenuItem)
        .into_iter()
        .find(|item| item.contains(label.center()))
        .unwrap();
    assert!(row.right() >= long.right());

    click(&mut runner, (row.right() - 2., row.center().1));

    assert_eq!(labelled_areas(&runner, DRAWING_OBJECT).len(), 1);
}

// メニューは、「図形を追加」のボタンのすぐ下に、ボタンの左端にそろえて出る。
#[test]
fn menu_opens_just_below_the_add_shape_button() {
    let dir = TempDir::new().unwrap();
    put(dir.path(), "star.wasm", PROBE);
    let mut runner = show_sheet(dir.path(), (1024., 768.), (600, 400));

    open_menu(&mut runner);

    let button = add_shape_button(&runner);
    let menu = role_areas(&runner, AccessibilityRole::Menu)[0];
    assert!((menu.left - button.left).abs() < 16., "{menu:?} {button:?}");
    assert!(
        menu.top >= button.bottom() - 1. && menu.top - button.bottom() < 16.,
        "{menu:?} {button:?}"
    );
}

// テキストオブジェクトを足して「文字の書式」のダイアログが出ている間も、「図形を追加」のメニューは、ダイアログより上に出る。重なった所でフォルダーの項目を押すと、そのサブメニューが開く。
#[test]
fn menu_opens_over_the_text_options_dialog() {
    let dir = TempDir::new().unwrap();
    put(dir.path(), &format!("{WIDE_FOLDER}/star.wasm"), PROBE);
    let mut runner = show_sheet(dir.path(), (800., 768.), (600, 400));
    add_sample_text(&mut runner);
    open_menu(&mut runner);

    let dialog = dialog_area(&runner);
    let folder = shown(&runner, WIDE_FOLDER).expect("missing the folder");
    let left = folder.left.max(dialog.left);
    let right = folder.right().min(dialog.right());
    let top = folder.top.max(dialog.top);
    let bottom = folder.bottom().min(dialog.bottom());
    assert!(left < right && top < bottom, "{folder:?} {dialog:?}");
    click(&mut runner, ((left + right) / 2., (top + bottom) / 2.));

    assert!(shown(&runner, PROBE_NAME).is_some());
}

// サブメニューを開いたまま、×ボタンで保存するかを尋ねるダイアログが出ると、メニューは閉じる。サブメニューの項目があった所を押しても、描画オブジェクトは加わらない。フォルダーの中のフォルダーのサブメニューでも、同じである。
#[test]
fn question_from_the_close_button_closes_the_menu_and_its_submenus() {
    for (plugin, folders) in [
        ("shapes/star.wasm", &["shapes"][..]),
        ("shapes/round/star.wasm", &["shapes", "round"][..]),
    ] {
        let dir = TempDir::new().unwrap();
        put(dir.path(), plugin, PROBE);
        let mut launched = launch(&dir, &FakeDialog::default());
        let runner = &mut launched.runner;
        add_sample_text(runner);
        open_menu(runner);
        for folder in folders {
            press(runner, folder);
        }
        let item = shown(runner, PROBE_NAME).expect("missing the item");

        launched.exit.on_close();
        settle(runner);
        assert!(has_question(runner));
        click(runner, item.center());

        assert!(
            labelled_areas(runner, DRAWING_OBJECT).is_empty(),
            "{plugin}"
        );
        assert!(has_question(runner));
        assert!(
            role_areas(runner, AccessibilityRole::Menu).is_empty(),
            "{plugin}"
        );
    }
}
