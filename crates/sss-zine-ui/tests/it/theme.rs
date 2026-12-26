use freya::prelude::*;
use freya_testing::prelude::*;
use image::{Rgba, RgbaImage};
use tempfile::TempDir;

use super::color_panel::{button_area, panel_area};
use super::drawing_menu::role_areas;
use super::drawing_options::{options_dialog, with_drawing};
use super::exporting::{export, open_export_menu, show_exporting};
use super::format_dialog::{choice, open_settings, press_choice};
use super::format_shadow::{input, show_one};
use super::format_spacing::{dialog_area, input as spacing_input};
use super::object_panel::panel_area as object_panel_area;
use super::sheet_view::{
    Area, cancelled_dialogs, label_area, sheet_area, show_sheet, start_new_sheet,
};
use super::text::{add_sample_text, click, text_areas};
use super::text_color::{pixels_in, screen};

const WINDOW: (f32, f32) = (1024., 768.);
const WIDE_WINDOW: (f32, f32) = (1600., 768.);
const SHEET: (u32, u32) = (600, 400);
const SHEET_SIZE: &str = "台紙サイズ";
const FONT: &str = "フォント";
const TEXT_COLOR: &str = "文字の色";
const SHADOW: &str = "影";
const SHADOW_COLOR: &str = "影の色";
const SHADOW_FIELDS: [&str; 4] = [
    "影の横のずれ",
    "影の縦のずれ",
    "影のぼかし",
    "影の色のコード",
];
const DRAWING_COLOR: &str = "Fill";
const BOLD: &str = "太字";
const LEFT_ALIGN: &str = "左";
const CENTER_ALIGN: &str = "中央";
const LINE_HEIGHT: &str = "行の高さ";
const AUTO: &str = "自動";
const FONT_SIZE: f32 = 32.;
const FILE: &str = "ファイル";
const A4: &str = "A4(144dpi) - 1192x1684";
const WHITE: [u8; 3] = [255, 255, 255];
const BLACK: [u8; 3] = [0, 0, 0];

fn color_at(picture: &RgbaImage, (x, y): (f32, f32)) -> [u8; 3] {
    rgb(*picture.get_pixel(x as u32, y as u32))
}

fn rgb(pixel: Rgba<u8>) -> [u8; 3] {
    let [red, green, blue, _] = pixel.0;
    [red, green, blue]
}

fn is_dark(color: [u8; 3]) -> bool {
    color.iter().all(|channel| *channel < 128)
}

fn is_light(color: [u8; 3]) -> bool {
    color.iter().all(|channel| *channel > 200)
}

fn is_black(color: [u8; 3]) -> bool {
    color.iter().all(|channel| *channel < 20)
}

fn is_brighter(color: [u8; 3], than: [u8; 3]) -> bool {
    color
        .iter()
        .zip(than)
        .all(|(channel, other)| *channel > other)
}

fn has_light_characters(picture: &RgbaImage, area: Area) -> bool {
    pixels_in(picture, area)
        .into_iter()
        .any(|pixel| is_light(rgb(pixel)))
}

fn lightest_in(picture: &RgbaImage, area: Area) -> u8 {
    pixels_in(picture, area)
        .into_iter()
        .filter_map(|pixel| rgb(pixel).into_iter().min())
        .max()
        .expect("an empty area")
}

fn lightest_in_the_shadow_fields(runner: &mut TestingRunner, is_disabled: bool) -> [u8; 4] {
    let picture = screen(runner);
    SHADOW_FIELDS.map(|name| {
        let field = input(runner, name);
        assert_eq!(field.is_disabled, is_disabled, "{name}");
        lightest_in(&picture, field.area)
    })
}

fn lightest_away_from_the_border(picture: &RgbaImage, field: Area) -> u8 {
    let inside = Area {
        left: field.left + 3.,
        top: field.top + 3.,
        width: field.width - 6.,
        height: field.height - 6.,
    };
    lightest_in(picture, inside)
}

fn edge_left_of(picture: &RgbaImage, swatch: Area) -> [u8; 3] {
    let y = swatch.center().1;
    [0.5, 1.5]
        .map(|outside| color_at(picture, (swatch.left - outside, y)))
        .into_iter()
        .max()
        .expect("two pixels")
}

fn assert_edge_brighter_than_the_dialog(picture: &RgbaImage, swatch: Area, dialog: [u8; 3]) {
    let edge = edge_left_of(picture, swatch);
    assert!(
        edge.iter()
            .zip(dialog)
            .all(|(edge, dialog)| u32::from(*edge) >= u32::from(dialog) + 25),
        "{edge:?} {dialog:?}"
    );
}

fn choice_button(runner: &TestingRunner, name: &str, is_chosen: bool) -> Area {
    let found = choice(runner, name).unwrap_or_else(|| panic!("missing the choice: {name}"));
    assert_eq!(found.is_selected, is_chosen, "{name}");
    found.area
}

fn inside_of(picture: &RgbaImage, button: Area) -> [u8; 3] {
    color_at(picture, (button.left + 2.5, button.center().1))
}

fn top_edge_of(picture: &RgbaImage, button: Area) -> [u8; 3] {
    color_at(picture, (button.center().0, button.top + 0.5))
}

fn is_blue([red, green, blue]: [u8; 3]) -> bool {
    u32::from(blue) >= u32::from(red) + 100 && u32::from(blue) >= u32::from(green) + 100
}

fn is_grey(color: [u8; 3]) -> bool {
    color.iter().max().unwrap() - color.iter().min().unwrap() < 16
}

fn differs(color: [u8; 3], from: [u8; 3]) -> bool {
    color
        .iter()
        .zip(from)
        .any(|(channel, other)| channel.abs_diff(other) >= 20)
}

fn left_of(label: Area) -> (f32, f32) {
    (label.left - 8., label.center().1)
}

fn left_edge_inside(area: Area) -> (f32, f32) {
    (area.left + 4., area.center().1)
}

fn label_named(runner: &TestingRunner, name: &str) -> Area {
    label_area(runner, |text| text == name).unwrap_or_else(|| panic!("missing label: {name}"))
}

fn with_format_dialog(dir: &TempDir) -> (TestingRunner, Area) {
    let mut runner = show_sheet(dir.path(), WINDOW, SHEET);
    add_sample_text(&mut runner);
    let dialog = dialog_area(&runner);
    (runner, dialog)
}

fn with_size_dialog(dir: &TempDir) -> (TestingRunner, Area) {
    let runner = start_new_sheet(dir.path(), WINDOW, 1., cancelled_dialogs());
    let title = label_named(&runner, SHEET_SIZE);
    (runner, title)
}

fn part_inside(runner: &TestingRunner, role: AccessibilityRole, outer: Area) -> Area {
    role_areas(runner, role)
        .into_iter()
        .find(|area| outer.contains(area.center()))
        .unwrap_or_else(|| panic!("missing a part of the role {role:?} inside {outer:?}"))
}

fn opened_list(runner: &mut TestingRunner, menu: Area) -> Area {
    click(runner, menu.center());
    runner.sync_and_update();
    role_areas(runner, AccessibilityRole::ListBox)
        .into_iter()
        .next()
        .expect("missing the opened list")
}

fn assert_dark_with_light_characters(picture: &RgbaImage, background: (f32, f32), label: Area) {
    let color = color_at(picture, background);
    assert!(is_dark(color), "{color:?}");
    assert!(has_light_characters(picture, label), "{label:?}");
}

fn assert_dark_well_with_light_characters(picture: &RgbaImage, dialog: [u8; 3], field: Area) {
    let well = color_at(picture, left_edge_inside(field));
    assert!(is_dark(well), "{well:?}");
    assert!(is_brighter(dialog, well), "{dialog:?} {well:?}");
    assert!(has_light_characters(picture, field), "{field:?}");
}

fn assert_brighter(inside: [u8; 3], dialog: [u8; 3]) {
    assert!(is_brighter(inside, dialog), "{inside:?} {dialog:?}");
}

// 台紙サイズのダイアログは、暗い背景で塗られ、文字は明るい色で描かれる。
#[test]
fn modal_dialog_is_dark_and_its_characters_are_light() {
    let dir = TempDir::new().unwrap();
    let (mut runner, title) = with_size_dialog(&dir);

    let picture = screen(&mut runner);

    assert_dark_with_light_characters(&picture, left_of(title), title);
}

// 「文字の書式」のダイアログは、暗い背景で塗られ、文字は明るい色で描かれる。
#[test]
fn movable_dialog_is_dark_and_its_characters_are_light() {
    let dir = TempDir::new().unwrap();
    let (mut runner, dialog) = with_format_dialog(&dir);
    let font = label_named(&runner, FONT);

    let picture = screen(&mut runner);

    assert_dark_with_light_characters(&picture, left_edge_inside(dialog), font);
}

// 台紙サイズのダイアログの入力欄は、ダイアログの背景より暗い色で塗られ、文字は明るい色で描かれる。
#[test]
fn input_in_a_modal_dialog_is_darker_than_the_dialog_and_its_characters_are_light() {
    let dir = TempDir::new().unwrap();
    let (mut runner, title) = with_size_dialog(&dir);
    let field = role_areas(&runner, AccessibilityRole::TextInput)[0];

    let picture = screen(&mut runner);

    let dialog = color_at(&picture, left_of(title));
    assert_dark_well_with_light_characters(&picture, dialog, field);
}

// 「文字の書式」のダイアログの入力欄は、ダイアログの背景より暗い色で塗られ、文字は明るい色で描かれる。
#[test]
fn input_in_a_movable_dialog_is_darker_than_the_dialog_and_its_characters_are_light() {
    let dir = TempDir::new().unwrap();
    let (mut runner, dialog) = with_format_dialog(&dir);
    let field = part_inside(&runner, AccessibilityRole::TextInput, dialog);

    let picture = screen(&mut runner);

    let dialog = color_at(&picture, left_edge_inside(dialog));
    assert_dark_well_with_light_characters(&picture, dialog, field);
}

// フォントの一覧の中は、ダイアログの背景より明るい色で塗られる。
#[test]
fn font_list_is_brighter_than_the_dialog() {
    let dir = TempDir::new().unwrap();
    let (mut runner, dialog) = with_format_dialog(&dir);
    let dialog_color = color_at(&screen(&mut runner), left_edge_inside(dialog));
    let menu = part_inside(&runner, AccessibilityRole::ComboBox, dialog);

    let list = opened_list(&mut runner, menu);

    let inside = (list.left + 2., list.bottom() - 2.);
    assert_brighter(color_at(&screen(&mut runner), inside), dialog_color);
}

// 合成方法の一覧の中は、ダイアログの背景より明るい色で塗られる。
#[test]
fn blend_list_is_brighter_than_the_dialog() {
    let dir = TempDir::new().unwrap();
    let (mut runner, dialog) = with_format_dialog(&dir);
    let dialog_color = color_at(&screen(&mut runner), left_edge_inside(dialog));
    let panel = object_panel_area(&runner);
    let menu = part_inside(&runner, AccessibilityRole::ComboBox, panel);

    let list = opened_list(&mut runner, menu);

    let inside = (list.left + 4., list.bottom() - 4.);
    assert_brighter(color_at(&screen(&mut runner), inside), dialog_color);
}

// 台紙サイズの規定値の一覧の中は、ダイアログの背景より明るい色で塗られる。
#[test]
fn preset_list_is_brighter_than_the_dialog() {
    let dir = TempDir::new().unwrap();
    let (mut runner, title) = with_size_dialog(&dir);
    let dialog_color = color_at(&screen(&mut runner), left_of(title));
    let shown = label_named(&runner, A4);

    click(&mut runner, shown.center());
    runner.move_cursor((1., 1.));
    runner.sync_and_update();

    let lowest = role_areas(&runner, AccessibilityRole::ListBoxOption)
        .into_iter()
        .max_by(|a, b| a.top.total_cmp(&b.top))
        .expect("the list is not open");
    let beside_the_name = (lowest.right() - 4., lowest.center().1);
    assert_brighter(
        color_at(&screen(&mut runner), beside_the_name),
        dialog_color,
    );
}

// 「ファイル」のメニューの中は、ダイアログの背景より明るい色で塗られる。
#[test]
fn file_menu_is_brighter_than_the_dialog() {
    let dir = TempDir::new().unwrap();
    let (mut runner, dialog) = with_format_dialog(&dir);
    let dialog_color = color_at(&screen(&mut runner), left_edge_inside(dialog));
    let file = label_named(&runner, FILE);

    click(&mut runner, file.center());

    let menu = role_areas(&runner, AccessibilityRole::Menu)
        .into_iter()
        .next()
        .expect("the menu is not open");
    let inside = (menu.center().0, menu.top + 1.5);
    assert_brighter(color_at(&screen(&mut runner), inside), dialog_color);
}

// 書き出しのメニューの中は、ダイアログの背景より明るい色で塗られる。
#[test]
fn export_menu_is_brighter_than_the_dialog() {
    let dir = TempDir::new().unwrap();
    let (mut runner, dialog) = with_format_dialog(&dir);
    let dialog_color = color_at(&screen(&mut runner), left_edge_inside(dialog));

    open_export_menu(&mut runner);

    let menu = role_areas(&runner, AccessibilityRole::Menu)
        .into_iter()
        .next()
        .expect("the menu is not open");
    let inside = (menu.center().0, menu.top + 1.5);
    assert_brighter(color_at(&screen(&mut runner), inside), dialog_color);
}

// 描画オプションの選択肢の一覧の中は、ダイアログの背景より明るい色で塗られる。
#[test]
fn choice_list_is_brighter_than_the_dialog() {
    let dir = TempDir::new().unwrap();
    let mut runner = with_drawing(&dir);
    let dialog = options_dialog(&runner).expect("missing the options dialog");
    let row = role_areas(&runner, AccessibilityRole::ListBoxOption)[1];

    let picture = screen(&mut runner);

    let dialog_color = color_at(&picture, left_edge_inside(dialog));
    let inside = (row.left + 2., row.center().1);
    assert_brighter(color_at(&picture, inside), dialog_color);
}

// 色を選ぶパネルの中は、ダイアログの背景より明るい色で塗られる。
#[test]
fn color_panel_is_brighter_than_the_dialog() {
    let dir = TempDir::new().unwrap();
    let (mut runner, dialog) = with_format_dialog(&dir);
    let dialog_color = color_at(&screen(&mut runner), left_edge_inside(dialog));
    let swatch = button_area(&runner, TEXT_COLOR);

    click(&mut runner, swatch.center());

    let panel = panel_area(&runner).expect("the panel is not open");
    let inside = left_edge_inside(panel);
    assert_brighter(color_at(&screen(&mut runner), inside), dialog_color);
}

// 暗いダイアログが出ていても、台紙は、台紙の背景色で塗られる。既定の背景色は、白である。
#[test]
fn sheet_keeps_its_white_background_beside_a_dark_dialog() {
    let dir = TempDir::new().unwrap();
    let (mut runner, dialog) = with_format_dialog(&dir);
    let sheet = sheet_area(&runner);

    let picture = screen(&mut runner);

    assert!(is_dark(color_at(&picture, left_edge_inside(dialog))));
    let corner = (sheet.left + 4., sheet.bottom() - 4.);
    assert_eq!(color_at(&picture, corner), WHITE);
}

// 暗いダイアログが出ていても、テキストオブジェクトの文字は、そのオブジェクトの文字の色で描かれる。既定の色は、黒である。黒いカーソルは文字の末尾にあるので、1文字目の幅だけを見る。
#[test]
fn text_object_keeps_its_black_characters_beside_a_dark_dialog() {
    let dir = TempDir::new().unwrap();
    let (mut runner, dialog) = with_format_dialog(&dir);
    let text = text_areas(&runner)[0];
    let first_character = Area {
        width: FONT_SIZE,
        ..text
    };

    let picture = screen(&mut runner);

    assert!(is_dark(color_at(&picture, left_edge_inside(dialog))));
    let colors: Vec<[u8; 3]> = pixels_in(&picture, first_character)
        .into_iter()
        .map(rgb)
        .collect();
    assert!(colors.iter().any(|color| is_black(*color)));
    assert!(colors.contains(&WHITE));
}

// 影がオフの間の、使えない入力欄の文字は、影をオンにして使えるようになったときより、暗い色で描かれる。影の横のずれ、縦のずれ、ぼかし、色のコードの欄で、同じである。
#[test]
fn characters_of_a_disabled_input_are_dimmer_than_those_of_an_enabled_one() {
    let dir = TempDir::new().unwrap();
    let (mut runner, _) = show_one(&dir);
    let disabled = lightest_in_the_shadow_fields(&mut runner, true);

    press_choice(&mut runner, SHADOW);

    let enabled = lightest_in_the_shadow_fields(&mut runner, false);
    for ((name, disabled), enabled) in SHADOW_FIELDS.into_iter().zip(disabled).zip(enabled) {
        assert!(
            u32::from(disabled) + 60 < u32::from(enabled),
            "{name}: {disabled} {enabled}"
        );
    }
}

// 台紙の設定のダイアログが出ている間の、使えない「行の高さ」の欄の「自動」の文字は、使えない欄の文字と同じ暗さで描かれる。使えるときの「自動」の文字より、暗い。その間、書式のダイアログには暗い幕が掛かる。幕が暗くする割合は、「行の高さ」の名前の、幕の前とあとの明るさから求める。影がオフの間の「影の横のずれ」の欄の文字と、使えるときの「自動」の文字に、この割合を掛けて比べる。広いウィンドウでは、台紙の設定のダイアログは、欄に重ならない。
#[test]
fn placeholder_of_a_disabled_input_is_as_dim_as_the_characters_of_a_disabled_input() {
    let dir = TempDir::new().unwrap();
    let mut runner = show_sheet(dir.path(), WIDE_WINDOW, SHEET);
    add_sample_text(&mut runner);
    let field = spacing_input(&runner, LINE_HEIGHT);
    let shadow_x = input(&runner, SHADOW_FIELDS[0]);
    let name = label_named(&runner, LINE_HEIGHT);
    assert!(!field.is_disabled);
    assert!(shadow_x.is_disabled);
    assert_eq!(field.text, AUTO);
    let before = screen(&mut runner);
    let enabled = u32::from(lightest_away_from_the_border(&before, field.area));
    let disabled_characters = u32::from(lightest_away_from_the_border(&before, shadow_x.area));
    let name_before = u32::from(lightest_in(&before, name));

    open_settings(&mut runner);

    let field = spacing_input(&runner, LINE_HEIGHT);
    assert!(field.is_disabled);
    assert_eq!(field.text, AUTO);
    let after = screen(&mut runner);
    let placeholder = u32::from(lightest_away_from_the_border(&after, field.area));
    let name_after = u32::from(lightest_in(&after, name));
    assert!(name_after + 40 < name_before, "{name_after} {name_before}");
    let under_the_overlay = |color: u32| color * name_after / name_before;
    assert!(
        placeholder.abs_diff(under_the_overlay(disabled_characters)) <= 8,
        "{placeholder} {disabled_characters} {name_after} {name_before}"
    );
    assert!(
        placeholder + 15 < under_the_overlay(enabled),
        "{placeholder} {enabled} {name_after} {name_before}"
    );
}

// 「文字の書式」のダイアログの色の見本のまわりには、ダイアログの背景より明るい枠がある。黒い文字の色の見本も、影がオフの間の薄い影の色の見本も、枠でダイアログと見分けられる。黒い見本の中は、枠のすぐ内側まで、黒のままである。
#[test]
fn swatches_in_the_format_dialog_have_an_edge_brighter_than_the_dialog() {
    let dir = TempDir::new().unwrap();
    let (mut runner, dialog) = with_format_dialog(&dir);
    let text_color = button_area(&runner, TEXT_COLOR);
    let shadow_color = button_area(&runner, SHADOW_COLOR);

    let picture = screen(&mut runner);

    let dialog_color = color_at(&picture, left_edge_inside(dialog));
    assert_eq!(color_at(&picture, text_color.center()), BLACK);
    assert_eq!(
        color_at(&picture, (text_color.left + 1.5, text_color.center().1)),
        BLACK
    );
    for swatch in [text_color, shadow_color] {
        assert_edge_brighter_than_the_dialog(&picture, swatch, dialog_color);
    }
}

// 描画オプションの色の見本のまわりにも、ダイアログの背景より明るい枠がある。
#[test]
fn swatch_in_the_drawing_options_has_an_edge_brighter_than_the_dialog() {
    let dir = TempDir::new().unwrap();
    let mut runner = with_drawing(&dir);
    let dialog = options_dialog(&runner).expect("missing the options dialog");
    let swatch = button_area(&runner, DRAWING_COLOR);

    let picture = screen(&mut runner);

    let dialog_color = color_at(&picture, left_edge_inside(dialog));
    assert_edge_brighter_than_the_dialog(&picture, swatch, dialog_color);
}

// 「文字の書式」のダイアログの、選ばれている揃えの「左」のボタンは、青い背景で描かれる。選ばれていない揃えの「中央」と「太字」のボタンは、ダイアログの背景より明るい背景で描かれる。どのボタンのアイコンも、明るい色で描かれる。
#[test]
fn chosen_choice_button_is_blue_and_the_others_are_brighter_than_the_dialog() {
    let dir = TempDir::new().unwrap();
    let (mut runner, dialog) = with_format_dialog(&dir);
    let chosen = choice_button(&runner, LEFT_ALIGN, true);
    let others = [CENTER_ALIGN, BOLD].map(|name| choice_button(&runner, name, false));

    let picture = screen(&mut runner);

    let dialog_color = color_at(&picture, left_edge_inside(dialog));
    let blue = inside_of(&picture, chosen);
    assert!(is_blue(blue), "{blue:?}");
    assert!(has_light_characters(&picture, chosen));
    for button in others {
        assert_brighter(inside_of(&picture, button), dialog_color);
        assert!(has_light_characters(&picture, button), "{button:?}");
    }
}

// 「文字の書式」のダイアログの、揃えの「左」と「中央」、「太字」のボタンには、灰色の枠がある。枠の色は、ボタンの中の色とも、ダイアログの背景とも違う。選ばれているボタンでも、選ばれていないボタンでも、同じである。
#[test]
fn choice_buttons_have_a_grey_edge_that_differs_from_their_inside_and_from_the_dialog() {
    let dir = TempDir::new().unwrap();
    let (mut runner, dialog) = with_format_dialog(&dir);
    let buttons = [
        choice_button(&runner, LEFT_ALIGN, true),
        choice_button(&runner, CENTER_ALIGN, false),
        choice_button(&runner, BOLD, false),
    ];

    let picture = screen(&mut runner);

    let dialog_color = color_at(&picture, left_edge_inside(dialog));
    for button in buttons {
        let edge = top_edge_of(&picture, button);
        let inside = inside_of(&picture, button);
        assert!(is_grey(edge), "{edge:?}");
        assert!(differs(edge, inside), "{edge:?} {inside:?}");
        assert!(differs(edge, dialog_color), "{edge:?} {dialog_color:?}");
    }
}

// 「文字の書式」のダイアログを開いたまま書き出したPNGに、テーマの色は入らない。文字は黒で、テキストオブジェクトの枠の中だけに描かれ、枠の外は、すべて台紙の白である。
#[test]
fn exported_png_has_no_color_of_the_theme() {
    let dir = TempDir::new().unwrap();
    let mut runner = show_exporting(&dir, SHEET, 1.);
    add_sample_text(&mut runner);
    let dialog = dialog_area(&runner);
    let dialog_color = color_at(&screen(&mut runner), left_edge_inside(dialog));
    assert!(is_dark(dialog_color), "{dialog_color:?}");

    let picture = export(&mut runner, &dir);

    for (x, y, pixel) in picture.enumerate_pixels() {
        let is_in_the_text_object = (100..500).contains(&x) && (150..250).contains(&y);
        assert!(
            is_in_the_text_object || rgb(*pixel) == WHITE,
            "({x}, {y}) {pixel:?}"
        );
    }
    assert!(picture.pixels().any(|pixel| is_black(rgb(*pixel))));
}
