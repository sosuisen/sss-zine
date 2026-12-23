use freya::prelude::*;
use freya_testing::prelude::*;
use sss_zine_ui::{AppExit, MenuBar, MenuCommand};
use std::path::{Path, PathBuf};
use tempfile::TempDir;

use super::format_dialog::drag;
use super::format_spacing::input;
use super::keyboard;
use super::language::{in_each_language, tr};
use super::leaving::press_discard;
use super::modal_focus::focus_like_a_window;
use super::object_opacity::{
    BACK, Kind, LOWER, UPPER, assert_near_color, file_with_look, opened, sheet_colors,
};
use super::object_panel::panel_area;
use super::opacity_field::line_texts;
use super::saving::FakeDialog;
use super::selection::{click_item, show_caret};
use super::sheet_view::show_sheet_with_menu_bar;
use super::sheet_view::{Area, area_of, assert_near, label_area, painted_color};
use super::text::click;
use super::typing::{shown_texts, type_characters};
use super::waiting::{focused_role, settle, wait_until};

const OPACITY: &str = "不透明度";
const APP_SETTINGS: &str = "アプリの設定";
const NAMES: [&str; 3] = ["通常", "乗算", "スクリーン"];
const ENGLISH_NAMES: [&str; 3] = ["Normal", "Multiply", "Screen"];
const CURRENT_ROW_COLOR: [u8; 3] = [45, 95, 165];

struct Menu {
    shown: String,
    is_disabled: bool,
    area: Area,
}

fn blend_menu(runner: &TestingRunner) -> Menu {
    let panel = panel_area(runner);
    let mut menus = runner
        .find_many(|node, element| {
            let builder = &element.accessibility().builder;
            let area = area_of(&node);
            let shown = builder.label().unwrap_or_default();
            let is_blend =
                shown.is_empty() || NAMES.contains(&shown) || ENGLISH_NAMES.contains(&shown);
            (builder.role() == AccessibilityRole::ComboBox
                && is_blend
                && panel.contains(area.center()))
            .then(|| Menu {
                shown: builder.label().unwrap_or_default().to_owned(),
                is_disabled: builder.is_disabled(),
                area,
            })
        })
        .into_iter();
    let menu = menus.next().expect("missing the blend menu");
    assert!(menus.next().is_none(), "more than one blend menu");
    menu
}

struct Row {
    name: String,
    area: Area,
}

fn rows(runner: &TestingRunner) -> Vec<Row> {
    let options: Vec<(String, Area)> = runner.find_many(|node, element| {
        let accessibility = element.accessibility();
        (accessibility.builder.role() == AccessibilityRole::ListBoxOption)
            .then(|| Some((accessibility.builder.label()?.to_owned(), area_of(&node))))
            .flatten()
    });
    let mut rows: Vec<Row> = runner.find_many(|node, element| {
        let label = Label::try_downcast(element)?;
        let area = area_of(&node);
        options
            .iter()
            .any(|(name, option)| *name == *label.text && option.contains(area.center()))
            .then(|| Row {
                name: label.text.to_string(),
                area,
            })
    });
    rows.sort_by(|a, b| a.area.top.total_cmp(&b.area.top));
    rows
}

fn list_area(runner: &TestingRunner) -> Area {
    runner
        .find(|node, element| {
            (element.accessibility().builder.role() == AccessibilityRole::ListBox)
                .then(|| area_of(&node))
        })
        .expect("missing the blend list")
}

fn open_menu(runner: &mut TestingRunner) {
    let center = blend_menu(runner).area.center();
    click(runner, center);
    runner.sync_and_update();
}

fn choose(runner: &mut TestingRunner, name: &str) {
    open_menu(runner);
    let row = rows(runner)
        .into_iter()
        .find(|row| row.name == name)
        .unwrap_or_else(|| panic!("missing the row: {name}"));
    click(runner, row.area.center());
    runner.sync_and_update();
}

fn opened_with(dir: &TempDir, kind: Kind, blend: &str) -> TestingRunner {
    let file = file_with_look(dir.path(), kind, &format!(r#""blend": "{blend}""#));
    opened(dir, file, &FakeDialog::default())
}

// 合成方法のメニューは、不透明度の欄と同じ行の、欄の左にある。
#[test]
fn blend_menu_is_left_of_the_opacity_field() {
    let dir = TempDir::new().unwrap();
    let runner = opened_with(&dir, Kind::Image, "normal");

    let menu = blend_menu(&runner).area;

    let field = input(&runner, OPACITY).area;
    assert!(menu.right() <= field.left, "{menu:?} {field:?}");
    let middle = menu.center().1;
    assert!(
        field.top <= middle && middle <= field.bottom(),
        "{menu:?} {field:?}"
    );
}

// メニューの高さは、隣の不透明度の欄の高さと同じである。メニューの上下の余白は、コンパクトな欄と同じに小さい。
#[test]
fn blend_menu_is_as_tall_as_the_opacity_field() {
    let dir = TempDir::new().unwrap();
    let runner = opened_with(&dir, Kind::Image, "normal");

    let menu = blend_menu(&runner).area;

    let field = input(&runner, OPACITY).area;
    assert!(
        (menu.height - field.height).abs() <= 1.,
        "{menu:?} {field:?}"
    );
}

// メニューの幅は、いちばん幅の広い名前（日本語では「スクリーン」、英語では「Multiply」）の文字の幅に、左右の余白の10pxずつを足して、小数を切り上げた幅である。その名前は、どちらの言語でも、左右の余白を残して、切れずにメニューに収まる。
#[test]
fn blend_menu_is_just_wide_enough_for_the_widest_name_in_each_language() {
    in_each_language(check_that_the_blend_menu_fits_the_widest_name);
}

fn check_that_the_blend_menu_fits_the_widest_name() {
    let dir = TempDir::new().unwrap();
    let mut runner = opened_with(&dir, Kind::Image, tr("screen", "multiply"));
    click_item(&mut runner, 0);
    let widest = tr("スクリーン", "Multiply");

    let menu = blend_menu(&runner);

    assert_eq!(menu.shown, widest);
    let name = runner
        .find_many(|node, element| {
            Label::try_downcast(element)
                .filter(|label| label.text == widest && !label.accessibility.builder.is_hidden())
                .map(|_| area_of(&node))
        })
        .into_iter()
        .find(|name| menu.area.contains(name.center()))
        .expect("missing the name in the menu");
    assert!(
        menu.area.left + 10. <= name.left,
        "{name:?} {menu:?}",
        menu = menu.area
    );
    assert!(
        name.right() + 10. <= menu.area.right(),
        "{name:?} {menu:?}",
        menu = menu.area
    );
    assert_near(menu.area.width, (name.width + 20.).ceil());
}

// 何も選択していないとき、合成方法のメニューは空で、押せない。押しても一覧は開かない。オブジェクトを選択すると、押せるようになり、そのオブジェクトの合成方法の名前を表示する。
#[test]
fn blend_menu_shows_the_blend_mode_of_the_selected_object() {
    let dir = TempDir::new().unwrap();
    let mut runner = opened_with(&dir, Kind::Image, "multiply");
    let unselected = blend_menu(&runner);
    open_menu(&mut runner);
    let rows_when_unselected = rows(&runner).len();

    click_item(&mut runner, 0);
    let upper = blend_menu(&runner);
    click_item(&mut runner, 1);
    let lower = blend_menu(&runner);

    assert!(unselected.is_disabled);
    assert_eq!(unselected.shown, "");
    assert_eq!(rows_when_unselected, 0);
    assert!(!upper.is_disabled);
    assert_eq!(
        (upper.shown.as_str(), lower.shown.as_str()),
        ("乗算", "通常")
    );
}

// メニューを押すと一覧が開き、「通常」「乗算」「スクリーン」が、上からこの順に、一覧の中に並ぶ。マウスで開いた一覧では、フォーカスが今の合成方法の行から始まるので、その行だけが青く塗られる。
#[test]
fn opened_menu_lists_normal_multiply_and_screen() {
    let dir = TempDir::new().unwrap();
    let mut runner = opened_with(&dir, Kind::Image, "multiply");
    click_item(&mut runner, 0);

    open_menu(&mut runner);

    let rows = rows(&runner);
    let list = list_area(&runner);
    let names: Vec<&str> = rows.iter().map(|row| row.name.as_str()).collect();
    assert_eq!(names, NAMES);
    for row in &rows {
        assert!(
            list.contains((row.area.left, row.area.bottom())),
            "{list:?} {:?}",
            row.area
        );
    }
    let marks: Vec<bool> = rows
        .iter()
        .map(|row| {
            let at = (list.left + 4., row.area.center().1);
            painted_color(&mut runner, at) == CURRENT_ROW_COLOR
        })
        .collect();
    assert_eq!(marks, [false, true, false]);
}

// 開いた一覧では、合成方法の1つの行が、画面の読み上げに1つの選択肢として見え、その名前は合成方法の名前である。
#[test]
fn each_blend_row_is_one_option_for_the_screen_reader() {
    let dir = TempDir::new().unwrap();
    let mut runner = opened_with(&dir, Kind::Image, "multiply");
    click_item(&mut runner, 0);

    open_menu(&mut runner);

    let options: Vec<String> = runner.find_many(|_, element| {
        let accessibility = element.accessibility();
        (accessibility.builder.role() == AccessibilityRole::ListBoxOption)
            .then(|| accessibility.builder.label().unwrap_or_default().to_owned())
    });
    assert_eq!(options, NAMES);
}

// テキストオブジェクトを選択したまま一覧を開いても、一覧は開いたままで、打った文字はテキストオブジェクトに入らない。
#[test]
fn open_list_keeps_open_and_keeps_keys_out_of_the_selected_text() {
    let dir = TempDir::new().unwrap();
    let mut runner = opened_with(&dir, Kind::Text, "normal");
    click_item(&mut runner, 0);
    show_caret(&mut runner);

    open_menu(&mut runner);
    settle(&mut runner);
    type_characters(&mut runner, "a");

    assert_eq!(rows(&runner).len(), 3);
    assert_eq!(shown_texts(&runner)[0].characters, "HHHH");
}

// 一覧で「スクリーン」を選ぶと、選択しているオブジェクトがスクリーンで描かれる。メニューと、項目の1行目に「スクリーン」と出て、ほかの項目は変わらない。一覧は閉じる。
#[test]
fn chosen_blend_mode_is_given_to_the_selected_object() {
    let dir = TempDir::new().unwrap();
    let mut runner = opened_with(&dir, Kind::Image, "normal");
    click_item(&mut runner, 0);

    choose(&mut runner, "スクリーン");

    let screen = |under: [u8; 3]| {
        [0, 1, 2].map(|i| {
            (255. - (255. - f32::from(UPPER[i])) * (255. - f32::from(under[i])) / 255.).round()
                as u8
        })
    };
    let (over_lower, over_back) = sheet_colors(&mut runner, 1.);
    assert_near_color(over_lower, screen(LOWER), "over the lower");
    assert_near_color(over_back, screen(BACK), "over the back");
    assert_eq!(blend_menu(&runner).shown, "スクリーン");
    assert_eq!(line_texts(&runner, 0)[0], "100% スクリーン");
    assert_eq!(line_texts(&runner, 1)[0], "100% 通常");
    assert!(rows(&runner).is_empty());
}

// 開いた一覧は、オブジェクトパネルの中に収まる。一覧はメニューのすぐ下に出て、角のない四角である。
#[test]
fn open_list_is_inside_the_panel_below_the_menu() {
    let dir = TempDir::new().unwrap();
    let mut runner = opened_with(&dir, Kind::Image, "normal");
    click_item(&mut runner, 0);
    let menu = blend_menu(&runner).area;

    open_menu(&mut runner);

    let list = list_area(&runner);
    let panel = panel_area(&runner);
    assert!(
        panel.left <= list.left && list.right() <= panel.right(),
        "{list:?} {panel:?}"
    );
    assert!(list.bottom() <= panel.bottom(), "{list:?} {panel:?}");
    assert!(
        menu.bottom() <= list.top && list.top - menu.bottom() < 4.,
        "{menu:?} {list:?}"
    );
}

// 「文字の書式」と「描画オプション」のダイアログを、メニューのすぐ下に動かしても、開いた一覧は、ダイアログより上に出て、行を選べる。テキストオブジェクトを選択したまま一覧を開いても、一覧は閉じない。
#[test]
fn open_list_is_above_the_options_dialogs() {
    for (kind, title) in [
        (Kind::Text, "文字の書式"),
        (Kind::Drawing, "描画オプション"),
    ] {
        let dir = TempDir::new().unwrap();
        let mut runner = opened_with(&dir, kind, "normal");
        click_item(&mut runner, 0);
        runner.sync_and_update();
        let menu = blend_menu(&runner).area;
        let title_area = label_area(&runner, |text| text == title)
            .unwrap_or_else(|| panic!("missing the dialog: {title}"));
        let to = (menu.left, menu.bottom() + 30.);
        let by = (to.0 - title_area.left, to.1 - title_area.center().1);
        drag(&mut runner, title_area.center(), by, true);
        let row_place = (menu.left + 10., menu.bottom() + 40.);
        let dialog = dialog_of(&runner, title);
        assert!(
            dialog.contains(row_place),
            "{title}: {dialog:?} {row_place:?}"
        );

        choose(&mut runner, "乗算");

        assert_eq!(blend_menu(&runner).shown, "乗算", "{title}");
    }
}

fn dialog_of(runner: &TestingRunner, title: &str) -> Area {
    runner
        .find(|node, element| {
            let accessibility = element.accessibility();
            (accessibility.builder.role() == AccessibilityRole::Dialog
                && accessibility.builder.label() == Some(title))
            .then(|| area_of(&node))
        })
        .unwrap_or_else(|| panic!("missing the dialog: {title}"))
}

type Closer = fn(&mut TestingRunner);

// 一覧が開いている間に、一覧の外を押すか、メニューをもう一度押すか、EscかEnterを押すと、一覧は閉じる。合成方法は変わらず、オブジェクトは選択されたままである。
#[test]
fn open_list_closes_without_changing_the_blend_mode() {
    let closers: [(&str, Closer); 4] = [
        ("press outside", |runner| {
            let title =
                label_area(runner, |text| text == "オブジェクト").expect("missing the title");
            click(runner, title.center());
        }),
        ("press the menu", |runner| {
            let center = blend_menu(runner).area.center();
            click(runner, center);
        }),
        ("escape", |runner| {
            runner.press_key(Key::Named(NamedKey::Escape));
        }),
        ("enter", |runner| {
            runner.press_key(Key::Named(NamedKey::Enter));
        }),
    ];
    for (name, close) in closers {
        let dir = TempDir::new().unwrap();
        let mut runner = opened_with(&dir, Kind::Image, "multiply");
        click_item(&mut runner, 0);
        open_menu(&mut runner);
        assert_eq!(rows(&runner).len(), 3, "{name}");

        close(&mut runner);
        settle(&mut runner);

        assert!(rows(&runner).is_empty(), "{name}");
        assert_eq!(blend_menu(&runner).shown, "乗算", "{name}");
    }
}

// テキストオブジェクトを選択したまま一覧で合成方法を選ぶと、フォーカスはテキストオブジェクトに戻り、その後に打った文字は、テキストオブジェクトの文字に足される。
#[test]
fn focus_returns_to_the_text_object_after_choosing() {
    let dir = TempDir::new().unwrap();
    let mut runner = opened_with(&dir, Kind::Text, "normal");
    click_item(&mut runner, 0);
    show_caret(&mut runner);

    choose(&mut runner, "乗算");
    runner.sync_and_update();
    type_characters(&mut runner, "a");

    assert_eq!(line_texts(&runner, 0)[1], "HHHHa");
}

fn focus_the_menu_with_keys(runner: &mut TestingRunner, shown: &str) {
    let field = input(runner, OPACITY).area.center();
    click(runner, field);
    keyboard::shift_tab_to(runner, AccessibilityRole::ComboBox, shown);
}

fn image_with_the_menu_focused_by_keys(dir: &TempDir) -> TestingRunner {
    let mut runner = opened_with(dir, Kind::Image, "normal");
    click_item(&mut runner, 0);
    keyboard::navigate_with_the_keyboard(&runner);
    focus_the_menu_with_keys(&mut runner, "通常");
    runner
}

fn open_the_list_with_enter(runner: &mut TestingRunner) {
    keyboard::press(runner, Key::Named(NamedKey::Enter));
    assert_eq!(rows(runner).len(), 3, "the list is not open");
}

fn press_down(runner: &mut TestingRunner, times: usize) {
    for _ in 0..times {
        keyboard::press(runner, Key::Named(NamedKey::ArrowDown));
    }
}

// キーボードで操作しているときに、Tabで合成方法のメニューにフォーカスが来ても、一覧は開かず、メニューにフォーカスの枠が出る。
#[test]
fn keyboard_focus_on_the_blend_menu_shows_the_ring_without_opening_the_list() {
    let dir = TempDir::new().unwrap();
    let mut runner = image_with_the_menu_focused_by_keys(&dir);

    assert!(rows(&runner).is_empty());
    assert!(keyboard::has_focus_ring(&mut runner));
}

// 合成方法のメニューにキーでフォーカスを移し、EnterかSpaceを押すと、一覧が開く。
#[test]
fn enter_or_space_on_the_focused_blend_menu_opens_the_list() {
    for key in [Key::Named(NamedKey::Enter), keyboard::space()] {
        let dir = TempDir::new().unwrap();
        let mut runner = image_with_the_menu_focused_by_keys(&dir);

        keyboard::press(&mut runner, key.clone());

        assert_eq!(rows(&runner).len(), 3, "{key:?}");
    }
}

// 合成方法が「通常」の画像で、キーで開いた合成方法の一覧では「通常」の行にフォーカスがあり、↓を押すと「乗算」の行に移る。青く塗られるのはフォーカスのある行だけで、今の合成方法の「通常」の行は塗られず、行に枠は出ない。
#[test]
fn arrow_down_moves_the_focus_over_the_blend_rows() {
    let dir = TempDir::new().unwrap();
    let mut runner = image_with_the_menu_focused_by_keys(&dir);
    open_the_list_with_enter(&mut runner);

    assert!(keyboard::is_focused_on(
        &mut runner,
        AccessibilityRole::ListBoxOption,
        "通常"
    ));
    press_down(&mut runner, 1);

    assert!(keyboard::is_focused_on(
        &mut runner,
        AccessibilityRole::ListBoxOption,
        "乗算"
    ));
    assert_eq!(keyboard::filled_rows(&mut runner), ["乗算"]);
    assert!(!keyboard::has_focus_ring(&mut runner));
}

// 合成方法の一覧の行でEnterかSpaceを押すと、選択しているオブジェクトがその合成方法になり、一覧が閉じ、フォーカスはメニューに戻る。
#[test]
fn keys_choose_a_blend_mode_and_bring_the_focus_back_to_the_menu() {
    for key in [Key::Named(NamedKey::Enter), keyboard::space()] {
        let dir = TempDir::new().unwrap();
        let mut runner = image_with_the_menu_focused_by_keys(&dir);
        open_the_list_with_enter(&mut runner);
        press_down(&mut runner, 2);

        keyboard::press(&mut runner, key.clone());

        assert!(rows(&runner).is_empty(), "{key:?}");
        assert_eq!(blend_menu(&runner).shown, "スクリーン", "{key:?}");
        assert_eq!(line_texts(&runner, 0)[0], "100% スクリーン", "{key:?}");
        assert_eq!(
            keyboard::focused_role(&mut runner),
            Some(AccessibilityRole::ComboBox),
            "{key:?}"
        );
    }
}

// 合成方法の一覧の行でTabを押すと、一覧が閉じ、フォーカスはメニューに戻る。
#[test]
fn tab_on_a_blend_row_closes_the_list_and_focuses_the_menu() {
    let dir = TempDir::new().unwrap();
    let mut runner = image_with_the_menu_focused_by_keys(&dir);
    open_the_list_with_enter(&mut runner);
    press_down(&mut runner, 2);

    keyboard::press(&mut runner, Key::Named(NamedKey::Tab));

    assert!(rows(&runner).is_empty());
    assert_eq!(
        keyboard::focused_role(&mut runner),
        Some(AccessibilityRole::ComboBox)
    );
}

// 合成方法の一覧をEnterで開いたあと、Tabでメニューから離れ、Shift+Tabでメニューに戻っても、一覧は開かない。
#[test]
fn blend_list_stays_closed_after_tabbing_away_and_back() {
    let dir = TempDir::new().unwrap();
    let mut runner = image_with_the_menu_focused_by_keys(&dir);
    open_the_list_with_enter(&mut runner);

    keyboard::press(&mut runner, Key::Named(NamedKey::Tab));
    keyboard::shift_tab_to(&mut runner, AccessibilityRole::ComboBox, "通常");

    assert!(rows(&runner).is_empty());
}

// 合成方法の一覧の行にキーでフォーカスを移したあと、メニューを押すと、一覧が閉じる。
#[test]
fn pressing_the_blend_menu_while_a_row_has_the_focus_closes_the_list() {
    let dir = TempDir::new().unwrap();
    let mut runner = image_with_the_menu_focused_by_keys(&dir);
    open_the_list_with_enter(&mut runner);
    press_down(&mut runner, 1);

    let center = blend_menu(&runner).area.center();
    click(&mut runner, center);

    assert!(rows(&runner).is_empty());
}

// 何も選択していないとき、合成方法のメニューには、Tabでもフォーカスが来ない。
#[test]
fn disabled_blend_menu_is_skipped_by_tab() {
    let dir = TempDir::new().unwrap();
    let mut runner = opened_with(&dir, Kind::Image, "normal");
    assert!(blend_menu(&runner).is_disabled);

    for _ in 0..30 {
        keyboard::press(&mut runner, Key::Named(NamedKey::Tab));
        let area = keyboard::focused_area(&mut runner);
        assert!(
            area != Some(blend_menu(&runner).area),
            "the disabled menu has the focus"
        );
    }
}

// 合成方法の一覧の行でShift+Tabを押すと、一覧が閉じ、フォーカスはメニューに戻る。
#[test]
fn shift_tab_on_a_blend_row_closes_the_list_and_focuses_the_menu() {
    let dir = TempDir::new().unwrap();
    let mut runner = image_with_the_menu_focused_by_keys(&dir);
    open_the_list_with_enter(&mut runner);
    press_down(&mut runner, 2);

    keyboard::shift_tab(&mut runner);

    assert!(rows(&runner).is_empty());
    assert!(keyboard::is_focused_on(
        &mut runner,
        AccessibilityRole::ComboBox,
        "通常"
    ));
}

// キーで開いた合成方法の一覧では、今の合成方法の行にフォーカスがあり、青く塗られるのはその行だけである。↓を押すと、その次の行に移る。
#[test]
fn enter_opens_the_blend_list_with_the_focus_on_the_current_blend() {
    let dir = TempDir::new().unwrap();
    let mut runner = opened_with(&dir, Kind::Image, "multiply");
    click_item(&mut runner, 0);
    keyboard::navigate_with_the_keyboard(&runner);
    focus_the_menu_with_keys(&mut runner, "乗算");

    keyboard::press(&mut runner, Key::Named(NamedKey::Enter));

    assert!(keyboard::is_focused_on(
        &mut runner,
        AccessibilityRole::ListBoxOption,
        "乗算"
    ));
    assert_eq!(keyboard::filled_rows(&mut runner), ["乗算"]);
    press_down(&mut runner, 1);
    assert!(keyboard::is_focused_on(
        &mut runner,
        AccessibilityRole::ListBoxOption,
        "スクリーン"
    ));
}

// キーで開いた合成方法の一覧で、先頭の行で↑を押すとメニューにフォーカスが移り、一覧は開いたままである。そこで↓を押すと、先頭の行に戻る。
#[test]
fn arrow_up_on_the_first_blend_row_goes_to_the_menu_and_arrow_down_comes_back() {
    let dir = TempDir::new().unwrap();
    let mut runner = image_with_the_menu_focused_by_keys(&dir);
    open_the_list_with_enter(&mut runner);

    keyboard::press(&mut runner, Key::Named(NamedKey::ArrowUp));
    assert!(keyboard::is_focused_on(
        &mut runner,
        AccessibilityRole::ComboBox,
        "通常"
    ));
    assert_eq!(rows(&runner).len(), 3);
    press_down(&mut runner, 1);

    assert!(keyboard::is_focused_on(
        &mut runner,
        AccessibilityRole::ListBoxOption,
        "通常"
    ));
}

// キーで開いた合成方法の一覧で、先頭の行で↑を押してメニューに戻ったあと、Tabでメニューから離れ、Shift+Tabでメニューに戻ると、一覧は閉じている。
#[test]
fn blend_list_left_from_the_menu_by_tab_stays_closed_after_coming_back() {
    let dir = TempDir::new().unwrap();
    let mut runner = image_with_the_menu_focused_by_keys(&dir);
    open_the_list_with_enter(&mut runner);
    keyboard::press(&mut runner, Key::Named(NamedKey::ArrowUp));

    keyboard::press(&mut runner, Key::Named(NamedKey::Tab));
    keyboard::shift_tab_to(&mut runner, AccessibilityRole::ComboBox, "通常");

    assert!(rows(&runner).is_empty());
}

pub(super) struct WithMenuBar {
    pub(super) runner: TestingRunner,
    pub(super) menu_bar: MenuBar,
    dialog: FakeDialog,
    file: PathBuf,
}

pub(super) fn image_opened_by_the_menu_bar(dir: &TempDir) -> WithMenuBar {
    let file = file_with_look(dir.path(), Kind::Image, r#""blend": "multiply""#);
    let dialog = FakeDialog::default();
    let menu_bar = MenuBar::new();
    let mut runner = show_sheet_with_menu_bar(
        dir.path(),
        dialog.dialogs(),
        AppExit::new(|| ()),
        menu_bar.clone(),
    );
    open_by_the_menu_bar(&mut runner, (&menu_bar, &dialog), &file);
    press_discard(&mut runner);
    settle(&mut runner);
    click_item(&mut runner, 0);
    WithMenuBar {
        runner,
        menu_bar,
        dialog,
        file,
    }
}

fn open_by_the_menu_bar(
    runner: &mut TestingRunner,
    (menu_bar, dialog): (&MenuBar, &FakeDialog),
    file: &Path,
) {
    dialog.open(Some(file.to_path_buf()));
    menu_bar.press(MenuCommand::Open);
    settle(runner);
}

// 合成方法の一覧を開いている間に、メニューバーの「開く...」でファイルを開き直して、選択が外れると、一覧は閉じる。オブジェクトを選択し直しても、フォーカスは合成方法のメニューへ移らず、一覧は閉じたままである。
#[test]
fn blend_list_closes_for_good_when_the_selection_goes_away_without_a_press() {
    let dir = TempDir::new().unwrap();
    let WithMenuBar {
        mut runner,
        menu_bar,
        dialog,
        file,
    } = image_opened_by_the_menu_bar(&dir);
    focus_like_a_window(&runner);
    open_menu(&mut runner);
    assert_eq!(rows(&runner).len(), 3);

    open_by_the_menu_bar(&mut runner, (&menu_bar, &dialog), &file);
    assert!(rows(&runner).is_empty());
    click_item(&mut runner, 0);
    settle(&mut runner);

    assert_ne!(focused_role(&mut runner), Some(AccessibilityRole::ComboBox));
    assert!(rows(&runner).is_empty());
}

// 合成方法の一覧の行の上でマウスのボタンを押したまま、アプリの設定のダイアログが出て、ボタンを離しても、フォーカスは一覧に戻らない。ダイアログを閉じると、一覧は閉じたままで、メニューを押せば、また開く。
#[test]
fn blend_row_held_while_a_modal_dialog_comes_up_leaves_the_list_closed_and_ready_to_open() {
    let dir = TempDir::new().unwrap();
    let WithMenuBar {
        mut runner,
        menu_bar,
        ..
    } = image_opened_by_the_menu_bar(&dir);
    focus_like_a_window(&runner);
    open_menu(&mut runner);
    let row = rows(&runner).remove(1).area.center();
    let cursor = (f64::from(row.0), f64::from(row.1));
    runner.send_event(PlatformEvent::Mouse {
        name: MouseEventName::MouseDown,
        cursor: cursor.into(),
        button: Some(MouseButton::Left),
    });
    runner.sync_and_update();

    menu_bar.press(MenuCommand::AppSettings);
    wait_until(&mut runner, "the app settings shown", |runner| {
        label_area(runner, |text| text == APP_SETTINGS).is_some()
    });
    runner.send_event(PlatformEvent::Mouse {
        name: MouseEventName::MouseUp,
        cursor: cursor.into(),
        button: Some(MouseButton::Left),
    });
    settle(&mut runner);

    assert!(rows(&runner).is_empty());
    assert_ne!(
        focused_role(&mut runner),
        Some(AccessibilityRole::ListBoxOption)
    );
    runner.press_key(Key::Named(NamedKey::Escape));
    wait_until(&mut runner, "the app settings closed", |runner| {
        label_area(runner, |text| text == APP_SETTINGS).is_none()
    });
    settle(&mut runner);
    assert!(rows(&runner).is_empty());
    open_menu(&mut runner);
    assert_eq!(rows(&runner).len(), 3);
}

// 合成方法の一覧の「通常」の行でマウスのボタンを押したまま、「乗算」の行へ動かし、一覧の外へ出てから離すと、一覧は開いたままで、合成方法は変わらず、「乗算」の行が青く塗られている。
#[test]
fn blend_row_held_and_moved_off_the_list_chooses_nothing_and_keeps_a_row_filled() {
    let dir = TempDir::new().unwrap();
    let mut runner = opened_with(&dir, Kind::Image, "normal");
    click_item(&mut runner, 0);
    open_menu(&mut runner);
    settle(&mut runner);
    let list = list_area(&runner);
    let at = |runner: &TestingRunner, name: &str| {
        let row = rows(runner)
            .into_iter()
            .find(|row| row.name == name)
            .unwrap_or_else(|| panic!("missing the row: {name}"));
        let (x, y) = row.area.center();
        (f64::from(x), f64::from(y))
    };
    let pressed = at(&runner, "通常");
    runner.move_cursor(pressed);
    settle(&mut runner);
    runner.press_cursor(pressed);
    settle(&mut runner);
    let next = at(&runner, "乗算");
    runner.move_cursor(next);
    settle(&mut runner);
    let outside = (f64::from(list.left - 40.), next.1);
    runner.move_cursor(outside);
    settle(&mut runner);

    runner.release_cursor(outside);
    settle(&mut runner);

    assert!(!rows(&runner).is_empty());
    assert_eq!(blend_menu(&runner).shown, "通常");
    assert_eq!(keyboard::filled_rows(&mut runner), ["乗算"]);
}
