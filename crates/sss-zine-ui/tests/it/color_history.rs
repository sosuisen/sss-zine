use std::{fs, path::Path};

use freya::prelude::{NavigationMode, Platform};
use freya_testing::prelude::*;
use sss_zine_core::Model;
use tempfile::TempDir;

use super::background::create;
use super::color_panel::{button_area, panel_area, type_in_panel};
use super::format_dialog::{press_choice, press_escape};
use super::format_shadow::input;
use super::sheet_size_dialog::group_area;
use super::sheet_view::{
    Area, area_of, cancelled_dialogs, label_area, painted_color, start_new_sheet,
};
use super::text::{add_sample_text, click};
use super::waiting::{click_into_field, settle, wait_until};

const HISTORY_COLOR: &str = "履歴の色 ";
const HEX: &str = "HEX";
const EYEDROPPER: &str = "スポイト";
const TEXT_COLOR: &str = "文字の色";
const TEXT_COLOR_CODE: &str = "文字の色のコード";
const SHADOW: &str = "影";
const SHADOW_COLOR: &str = "影の色";
const BACKGROUND_PICKER: &str = "背景色の選択";
const SHEET_SETTINGS: &str = "設定";
const SHEET_SETTINGS_TITLE: &str = "台紙の設定";
const WINDOW: (f32, f32) = (1024., 768.);
const IN_A_ROW: usize = 8;
const TEN_COLORS: [&str; 10] = [
    "#ff0000", "#00ff00", "#0000ff", "#ffff00", "#ff00ff", "#00ffff", "#804020", "#208040",
    "#402080", "#c0c0c0",
];

fn write_history(dir: &Path, codes: &[&str]) {
    let list = codes
        .iter()
        .map(|code| format!(r#""{code}""#))
        .collect::<Vec<_>>()
        .join(", ");
    fs::write(
        dir.join("settings.json"),
        format!(r#"{{"sheet_width": 600, "sheet_height": 400, "color_history": [{list}]}}"#),
    )
    .unwrap();
}

pub(super) fn show_with_history(dir: &TempDir, codes: &[&str]) -> TestingRunner {
    write_history(dir.path(), codes);
    let mut runner = create(dir.path(), cancelled_dialogs());
    add_sample_text(&mut runner);
    runner
}

pub(super) fn saved_history(dir: &Path) -> Vec<String> {
    let settings = fs::read_to_string(dir.join("settings.json")).unwrap();
    Model::new(Some(&settings))
        .color_history()
        .iter()
        .map(|color| color.to_hex())
        .collect()
}

fn history_colors(runner: &TestingRunner) -> Vec<(String, Area)> {
    runner.find_many(|node, element| {
        let accessibility = element.accessibility();
        let code = accessibility.builder.label()?.strip_prefix(HISTORY_COLOR)?;
        (accessibility.builder.role() == AccessibilityRole::Button)
            .then(|| (code.to_owned(), area_of(&node)))
    })
}

fn history_codes(runner: &TestingRunner) -> Vec<String> {
    history_colors(runner)
        .into_iter()
        .map(|(code, _)| code)
        .collect()
}

fn press_button(runner: &mut TestingRunner, name: &str) {
    let button = button_area(runner, name);
    click(runner, button.center());
}

fn press_outside(runner: &mut TestingRunner) {
    let outside = (5.0_f64, 5.0_f64);
    for name in [MouseEventName::MouseDown, MouseEventName::MouseUp] {
        runner.send_event(PlatformEvent::Mouse {
            name,
            cursor: outside.into(),
            button: Some(MouseButton::Right),
        });
    }
    settle(runner);
}

fn press_background_picker(runner: &mut TestingRunner) {
    let picker = group_area(runner, BACKGROUND_PICKER).expect("missing the background picker");
    click(runner, picker.center());
}

pub(super) fn focused_name(runner: &mut TestingRunner) -> Option<String> {
    let focus = runner.sync_and_update().focus;
    runner.find(|_, element| {
        let accessibility = element.accessibility();
        (accessibility.a11y_id == Some(focus))
            .then(|| accessibility.builder.label().map(str::to_owned))
    })?
}

pub(super) fn tab_to(runner: &mut TestingRunner, name: &str) {
    runner.press_key(Key::Named(NamedKey::Tab));
    wait_until(runner, &format!("the focus on {name}"), |runner| {
        focused_name(runner).as_deref() == Some(name)
    });
}

// 履歴が空のとき、パネルに履歴の色はなく、パネルはHEXの行のすぐ下で終わる。
#[test]
fn panel_without_a_history_shows_no_history_colors_and_ends_under_the_hex_row() {
    let dir = TempDir::new().unwrap();
    let mut runner = show_with_history(&dir, &[]);

    press_button(&mut runner, TEXT_COLOR);

    assert!(history_colors(&runner).is_empty());
    let panel = panel_area(&runner).unwrap();
    let hex = input(&runner, HEX).area;
    assert!(panel.bottom() - hex.bottom() < 20., "{panel:?} {hex:?}");
}

// 履歴の色は、HEXの行の下に、パネルの中に、8個ずつの行で並ぶ。新しい色が左上で、左から右へ、上の行から下の行へ古くなる。どれも正方形で、その色で塗られる。
#[test]
fn history_colors_are_under_the_hex_row_in_rows_of_eight_newest_first() {
    let dir = TempDir::new().unwrap();
    let mut runner = show_with_history(&dir, &TEN_COLORS);

    press_button(&mut runner, TEXT_COLOR);

    let colors = history_colors(&runner);
    assert_eq!(history_codes(&runner), TEN_COLORS);
    let panel = panel_area(&runner).unwrap();
    let hex = input(&runner, HEX).area;
    let (first_row, second_row) = colors.split_at(IN_A_ROW);
    for row in [first_row, second_row] {
        for pair in row.windows(2) {
            let (left, right) = (pair[0].1, pair[1].1);
            assert!((left.top - right.top).abs() < 1., "{left:?} {right:?}");
            assert!(left.right() <= right.left, "{left:?} {right:?}");
        }
    }
    let (first, ninth) = (first_row[0].1, second_row[0].1);
    assert!(first.top >= hex.bottom(), "{first:?} {hex:?}");
    assert!(ninth.top >= first.bottom(), "{ninth:?} {first:?}");
    assert!((ninth.left - first.left).abs() < 1., "{ninth:?} {first:?}");
    let picture = image::load_from_memory(runner.render().as_bytes())
        .unwrap()
        .to_rgb8();
    for (code, area) in &colors {
        assert!((area.width - area.height).abs() < 1., "{area:?}");
        assert!(
            panel.left <= area.left && area.right() <= panel.right(),
            "{area:?}"
        );
        assert!(area.bottom() <= panel.bottom(), "{area:?} {panel:?}");
        let (x, y) = area.center();
        let [red, green, blue] = picture.get_pixel(x as u32, y as u32).0;
        assert_eq!(&format!("#{red:02x}{green:02x}{blue:02x}"), code);
    }
}

// 履歴の色を押すと、文字の色はその色になり、パネルのHEXの欄もその色を示す。パネルは開いたままである。閉じて開き直すと、押した色は、いちばん新しい所にある。
#[test]
fn pressed_history_color_becomes_the_text_color_and_the_newest_of_the_history() {
    let dir = TempDir::new().unwrap();
    let mut runner = show_with_history(&dir, &["#804020", "#0000ff"]);
    press_button(&mut runner, TEXT_COLOR);
    let (_, blue) = history_colors(&runner).remove(1);

    click(&mut runner, blue.center());

    assert_eq!(input(&runner, TEXT_COLOR_CODE).text, "#0000ff");
    assert_eq!(input(&runner, HEX).text, "#0000ff");
    assert_eq!(history_codes(&runner), ["#804020", "#0000ff"]);
    press_button(&mut runner, TEXT_COLOR);
    press_button(&mut runner, TEXT_COLOR);
    assert_eq!(history_codes(&runner), ["#0000ff", "#804020"]);
}

// HEXの欄からTabを2回押すと、スポイトのボタンの次に履歴の色に移り、EnterかSpaceを押すと、文字の色はその色になる。パネルは開いたままである。
#[test]
fn history_color_is_pressed_with_the_keyboard() {
    for key in [Key::Named(NamedKey::Enter), Key::Character(" ".to_owned())] {
        let dir = TempDir::new().unwrap();
        let mut runner = show_with_history(&dir, &["#804020"]);
        press_button(&mut runner, TEXT_COLOR);
        let hex = input(&runner, HEX).area;
        click_into_field(&mut runner, hex.center());

        tab_to(&mut runner, EYEDROPPER);
        tab_to(&mut runner, "履歴の色 #804020");
        runner.press_key(key.clone());
        settle(&mut runner);

        assert_eq!(input(&runner, TEXT_COLOR_CODE).text, "#804020", "{key:?}");
        assert_eq!(input(&runner, HEX).text, "#804020", "{key:?}");
    }
}

// 文字の色のパネルで色を選んでも、パネルが開いている間は、履歴に入らない。パネルの外を押して閉じると、その色が履歴に入り、設定のファイルに書かれる。次の色を選んで見本のボタンで閉じると、その色がいちばん新しい所に入る。
#[test]
fn picked_text_color_enters_the_history_when_the_panel_is_closed() {
    let dir = TempDir::new().unwrap();
    let mut runner = show_with_history(&dir, &[]);
    press_button(&mut runner, TEXT_COLOR);
    type_in_panel(&mut runner, HEX, "804020");
    assert!(history_colors(&runner).is_empty());
    assert!(saved_history(dir.path()).is_empty());

    press_outside(&mut runner);

    assert!(panel_area(&runner).is_none());
    assert_eq!(saved_history(dir.path()), ["#804020"]);
    press_button(&mut runner, TEXT_COLOR);
    assert_eq!(history_codes(&runner), ["#804020"]);
    type_in_panel(&mut runner, HEX, "0000ff");
    press_button(&mut runner, TEXT_COLOR);
    assert_eq!(saved_history(dir.path()), ["#0000ff", "#804020"]);
}

// パネルを開いて、色を変えずに閉じると、履歴は変わらない。今の文字の色も、履歴に入らない。
#[test]
fn panel_closed_without_a_change_leaves_the_history() {
    let dir = TempDir::new().unwrap();
    let mut runner = show_with_history(&dir, &["#804020"]);
    press_button(&mut runner, TEXT_COLOR);

    press_outside(&mut runner);

    assert_eq!(saved_history(dir.path()), ["#804020"]);
    press_button(&mut runner, TEXT_COLOR);
    assert_eq!(history_codes(&runner), ["#804020"]);
}

// 影をオンにして影の色のパネルで選んだ色は、閉じると履歴に入り、文字の色のパネルの履歴にも出る。
#[test]
fn picked_shadow_color_is_in_the_history_of_the_text_color_panel() {
    let dir = TempDir::new().unwrap();
    let mut runner = show_with_history(&dir, &[]);
    press_choice(&mut runner, SHADOW);
    press_button(&mut runner, SHADOW_COLOR);
    type_in_panel(&mut runner, HEX, "c81e28");

    press_button(&mut runner, SHADOW_COLOR);

    assert_eq!(saved_history(dir.path()), ["#c81e28"]);
    press_button(&mut runner, TEXT_COLOR);
    assert_eq!(history_codes(&runner), ["#c81e28"]);
}

// 台紙がまだないときの、台紙サイズのダイアログの背景色のパネルで選んだ色も、閉じると履歴に入る。
#[test]
fn picked_background_color_enters_the_history_before_the_sheet_is_made() {
    let dir = TempDir::new().unwrap();
    write_history(dir.path(), &["#0000ff"]);
    let mut runner = start_new_sheet(dir.path(), WINDOW, 1., cancelled_dialogs());
    press_background_picker(&mut runner);
    assert_eq!(history_codes(&runner), ["#0000ff"]);
    type_in_panel(&mut runner, HEX, "804020");

    press_background_picker(&mut runner);

    assert!(panel_area(&runner).is_none());
    assert_eq!(saved_history(dir.path()), ["#804020", "#0000ff"]);
}

// 台紙の設定のダイアログの背景色のパネルで色を選び、パネルを開いたままEscでダイアログを閉じても、その色は履歴に入る。
#[test]
fn picked_background_color_enters_the_history_when_escape_closes_the_dialog() {
    let dir = TempDir::new().unwrap();
    write_history(dir.path(), &[]);
    let mut runner = create(dir.path(), cancelled_dialogs());
    let settings = label_area(&runner, |text| text == SHEET_SETTINGS).expect("missing the button");
    click(&mut runner, settings.center());
    press_background_picker(&mut runner);
    type_in_panel(&mut runner, HEX, "804020");

    press_escape(&mut runner);

    assert!(label_area(&runner, |text| text == SHEET_SETTINGS_TITLE).is_none());
    assert_eq!(saved_history(dir.path()), ["#804020"]);
}

// 履歴が16個のとき、色は8個ずつの2行に並ぶ。最小のウィンドウに縮めても、パネルはウィンドウの中に収まり、履歴の色はどれもパネルの中にある。
#[test]
fn sixteen_history_colors_are_in_two_rows_and_the_panel_fits_in_the_smallest_window() {
    let dir = TempDir::new().unwrap();
    let codes: Vec<String> = (0..16).map(|level| format!("#{level:02x}80ff")).collect();
    let codes: Vec<&str> = codes.iter().map(String::as_str).collect();
    let mut runner = show_with_history(&dir, &codes);
    press_button(&mut runner, TEXT_COLOR);

    runner.run_in(|| {
        let mut root_size = Platform::get().current_window().root_size;
        let mut size = *root_size.peek();
        (size.width, size.height) = sss_zine_ui::MIN_WINDOW_SIZE;
        root_size.set(size);
    });
    settle(&mut runner);

    let panel = panel_area(&runner).unwrap();
    assert!(panel.left >= 0. && panel.top >= 0., "{panel:?}");
    let (width, height) = sss_zine_ui::MIN_WINDOW_SIZE;
    assert!(
        panel.right() <= width && panel.bottom() <= height,
        "{panel:?}"
    );
    let colors = history_colors(&runner);
    assert_eq!(colors.len(), 16);
    let mut tops: Vec<i32> = colors.iter().map(|(_, area)| area.top as i32).collect();
    tops.dedup();
    assert_eq!(tops.len(), 2, "{tops:?}");
    for (_, area) in colors {
        assert!(
            panel.left <= area.left && area.right() <= panel.right(),
            "{area:?} {panel:?}"
        );
        assert!(area.bottom() <= panel.bottom(), "{area:?} {panel:?}");
    }
}

// 履歴の色の縁は、灰色である。履歴の色（#804020）とも、パネルの背景とも違い、パネルの背景より明るい。キーボードで操作しているときにTabで移ると、その色の縁は、もっと明るい色になり、太くなる。縁の画素は、OSによって隣の色と少し混ざるので、明るさの範囲で確かめる。
#[test]
fn history_color_focused_with_the_keyboard_has_a_light_edge() {
    let dir = TempDir::new().unwrap();
    let mut runner = show_with_history(&dir, &["#804020"]);
    press_button(&mut runner, TEXT_COLOR);
    let (_, color) = history_colors(&runner).remove(0);
    let edge = (color.left + 0.5, color.center().1);
    let panel = panel_area(&runner).unwrap();
    let background = painted_color(&mut runner, (panel.left + 4., panel.center().1));
    let dim = painted_color(&mut runner, edge);
    let (darkest, lightest) = (dim.iter().min().unwrap(), dim.iter().max().unwrap());
    assert!(lightest - darkest < 16, "{dim:?}");
    assert!(
        dim.iter()
            .zip(background)
            .all(|(edge, panel)| u16::from(*edge) >= u16::from(panel) + 20),
        "{dim:?} {background:?}"
    );
    let hex = input(&runner, HEX).area;
    click_into_field(&mut runner, hex.center());
    runner.run_in(|| {
        let mut mode = Platform::get().current_window().navigation_mode;
        mode.set(NavigationMode::Keyboard);
    });

    tab_to(&mut runner, EYEDROPPER);
    tab_to(&mut runner, "履歴の色 #804020");
    settle(&mut runner);

    let inside = (color.left + 1.5, color.center().1);
    for point in [edge, inside] {
        let light = painted_color(&mut runner, point);
        assert!(
            light
                .iter()
                .zip(dim)
                .all(|(light, dim)| u16::from(*light) >= u16::from(dim) + 60),
            "{light:?} {dim:?}"
        );
    }
}
