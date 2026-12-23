use freya::prelude::*;
use freya_testing::prelude::*;
use sss_zine_ui::MenuCommand;
use tempfile::TempDir;

use super::blend_menu::{WithMenuBar, image_opened_by_the_menu_bar};
use super::delete_key::{
    has_caret, image_selected_in_the_panel, press_delete, send_key, text_clicked_in_the_panel,
};
use super::drawing_options::{reveal, with_drawing, with_plugin_in_a_tall_window};
use super::font_size::font_size_fields;
use super::format_dialog::{drag, press_choice, show_with_text};
use super::format_shadow::input as shadow_input;
use super::format_spacing::{input, replace};
use super::modal_focus::focus_like_a_window;
use super::object_opacity::{Kind, file_with, file_with_look, opened, rendered};
use super::saving::FakeDialog;
use super::selection::click_item;
use super::sheet_view::{Area, area_of, label_area, painted_color};
use super::text::{click, items};
use super::waiting::{click_into_field, focused_role, settle, wait_until};
use super::window_size::resize_window;

const LETTER_SPACING: &str = "文字の間隔";
const LINE_HEIGHT: &str = "行の高さ";
const OPACITY: &str = "不透明度";
const ANGLE: &str = "角度";
const FONT_SIZE: &str = "フォントサイズ";
const WINDOW: (f32, f32) = (1024., 768.);
const DISABLED_TEXT: u8 = 120;
const ENABLED_BUTTON: u8 = 170;
const FORMAT_TITLE: &str = "文字の書式";
const BLUE: [u8; 3] = [0, 120, 255];
const GREY: [u8; 3] = [110, 110, 110];

fn node_area(runner: &TestingRunner, role: AccessibilityRole, name: &str) -> Option<Area> {
    runner.find(|node, element| {
        let accessibility = element.accessibility();
        (accessibility.builder.role() == role && accessibility.builder.label() == Some(name))
            .then(|| area_of(&node))
    })
}

fn slider_button(runner: &TestingRunner, name: &str) -> Option<Area> {
    node_area(
        runner,
        AccessibilityRole::Button,
        &format!("{name}のスライダー"),
    )
}

pub(super) fn open_slider(runner: &mut TestingRunner, name: &str) {
    let button = slider_button(runner, name)
        .unwrap_or_else(|| panic!("missing the slider button of {name}"));
    click(runner, button.center());
}

fn slider_step(runner: &TestingRunner, name: &str) -> Option<f64> {
    runner.find(|_, element| {
        let builder = &element.accessibility().builder;
        (builder.role() == AccessibilityRole::Slider && builder.label() == Some(name))
            .then(|| builder.numeric_value_step())?
    })
}

pub(super) fn slider_values(runner: &TestingRunner, name: &str) -> Option<(f64, f64, f64)> {
    runner.find(|_, element| {
        let builder = &element.accessibility().builder;
        (builder.role() == AccessibilityRole::Slider && builder.label() == Some(name)).then(
            || {
                Some((
                    builder.numeric_value()?,
                    builder.min_numeric_value()?,
                    builder.max_numeric_value()?,
                ))
            },
        )?
    })
}

pub(super) fn press_slider_at(runner: &mut TestingRunner, name: &str, share: f32) {
    let at = place_on_slider(runner, name, share);
    click(runner, at);
}

pub(super) fn place_on_slider(runner: &TestingRunner, name: &str, share: f32) -> (f32, f32) {
    let strip = node_area(runner, AccessibilityRole::Slider, name)
        .unwrap_or_else(|| panic!("missing the slider of {name}"));
    (strip.left + strip.width * share, strip.center().1)
}

pub(super) fn press_slider_end(runner: &mut TestingRunner, name: &str, at_right: bool) {
    let strip = node_area(runner, AccessibilityRole::Slider, name)
        .unwrap_or_else(|| panic!("missing the slider of {name}"));
    let x = if at_right {
        strip.right() - 1.
    } else {
        strip.left + 1.
    };
    click(runner, (x, strip.center().1));
}

// 文字の間隔の欄の▼で開くスライダーは、-50%から200%までで、つまみは今の値にある。スライダーの右の端を押すと、文字の間隔は200%になる。
#[test]
fn letter_spacing_slider_runs_from_minus_50_to_200() {
    let dir = TempDir::new().unwrap();
    let mut runner = show_with_text(&dir, &FakeDialog::default());

    open_slider(&mut runner, LETTER_SPACING);
    assert_eq!(
        slider_values(&runner, LETTER_SPACING),
        Some((0., -50., 200.))
    );
    press_slider_end(&mut runner, LETTER_SPACING, true);

    assert_eq!(input(&runner, LETTER_SPACING).text, "200");
}

// 行の高さが「自動」のとき、行の高さの欄の▼で開くスライダーは、50%から300%までで、つまみは100%の所にある。スライダーの右の端を押すと、行の高さは300%になる。
#[test]
fn line_height_slider_runs_from_50_to_300_and_shows_auto_at_100() {
    let dir = TempDir::new().unwrap();
    let mut runner = show_with_text(&dir, &FakeDialog::default());
    assert_eq!(input(&runner, LINE_HEIGHT).text, "自動");

    open_slider(&mut runner, LINE_HEIGHT);
    assert_eq!(slider_values(&runner, LINE_HEIGHT), Some((100., 50., 300.)));
    press_slider_end(&mut runner, LINE_HEIGHT, true);

    assert_eq!(input(&runner, LINE_HEIGHT).text, "300");
}

// 影をつけると、横のずれと縦のずれの欄の▼で開くスライダーは-100%から100%まで、ぼかしの欄のスライダーは0%から100%までで、つまみは今の5%にある。スライダーの右の端を押すと、その値は100%になる。
#[test]
fn shadow_sliders_run_over_the_ranges_of_their_fields() {
    let dir = TempDir::new().unwrap();
    let mut runner = show_with_text(&dir, &FakeDialog::default());
    press_choice(&mut runner, "影");

    for (name, min) in [
        ("影の横のずれ", -100.),
        ("影の縦のずれ", -100.),
        ("影のぼかし", 0.),
    ] {
        open_slider(&mut runner, name);
        assert_eq!(
            slider_values(&runner, name),
            Some((5., min, 100.)),
            "{name}"
        );
        press_slider_end(&mut runner, name, true);
        assert_eq!(shadow_input(&runner, name).text, "100", "{name}");
        open_slider(&mut runner, name);
    }
}

// 何も選んでいないとき、不透明度の▼は押せない。オブジェクトを選ぶと、▼で開くスライダーは0%から100%までで、つまみは今の不透明度にある。スライダーの右の端を押すと、不透明度は100%になる。
#[test]
fn opacity_slider_runs_from_0_to_100_for_the_selected_object() {
    let dir = TempDir::new().unwrap();
    let file = file_with(dir.path(), Kind::Image, 35);
    let mut runner = opened(&dir, file, &FakeDialog::default());
    open_slider(&mut runner, OPACITY);
    assert_eq!(slider_values(&runner, OPACITY), None);

    click_item(&mut runner, 0);
    open_slider(&mut runner, OPACITY);
    assert_eq!(slider_values(&runner, OPACITY), Some((35., 0., 100.)));
    press_slider_end(&mut runner, OPACITY, true);

    assert_eq!(input(&runner, OPACITY).text, "100");
}

// 角度の欄の▼で開くスライダーは、-180°から180°までで、1°ずつ動き、つまみは今の角度にある。スライダーの右の端を押すと、角度は180°になる。
#[test]
fn angle_slider_runs_from_minus_180_to_180_in_whole_degrees() {
    let dir = TempDir::new().unwrap();
    let file = file_with_look(dir.path(), Kind::Image, r#""rotation": 30"#);
    let mut runner = opened(&dir, file, &FakeDialog::default());
    click_item(&mut runner, 0);

    open_slider(&mut runner, ANGLE);
    assert_eq!(slider_values(&runner, ANGLE), Some((30., -180., 180.)));
    press_slider_end(&mut runner, ANGLE, true);

    assert_eq!(input(&runner, ANGLE).text, "180");
}

// 描画オプションのintegerとfloatの欄には、プラグインの範囲のスライダーがある。POINTSは3から20まで1ずつ、幅が1に満たないRatioは0.1から1まで0.01ずつ動き、端を押すと、その端の値になる。範囲のないSeedの欄には、スライダーがない。
#[test]
fn drawing_option_sliders_run_over_the_ranges_of_the_plugin_in_their_steps() {
    let dir = TempDir::new().unwrap();
    let mut runner = with_drawing(&dir);

    reveal(&mut runner, "POINTS");
    open_slider(&mut runner, "POINTS");
    assert_eq!(slider_values(&runner, "POINTS"), Some((5., 3., 20.)));
    assert_eq!(slider_step(&runner, "POINTS"), Some(1.));
    press_slider_end(&mut runner, "POINTS", true);
    assert_eq!(input(&runner, "POINTS").text, "20");
    open_slider(&mut runner, "POINTS");

    reveal(&mut runner, "Ratio");
    open_slider(&mut runner, "Ratio");
    assert_eq!(slider_values(&runner, "Ratio"), Some((0.4, 0.1, 1.)));
    assert_eq!(slider_step(&runner, "Ratio"), Some(0.01));
    press_slider_end(&mut runner, "Ratio", false);
    assert_eq!(input(&runner, "Ratio").text, "0.1");
    open_slider(&mut runner, "Ratio");

    reveal(&mut runner, "Seed");
    assert!(slider_button(&runner, "Seed").is_none());
}

fn fill_color_at(runner: &mut TestingRunner, name: &str, share: f32) -> [u8; 3] {
    let strip = node_area(runner, AccessibilityRole::Slider, name)
        .unwrap_or_else(|| panic!("missing the slider of {name}"));
    let x = strip.left + 10. + share * (strip.width - 20.);
    painted_color(runner, (x, strip.center().1))
}

// スライダーのバーは、左の端からつまみまでが青く塗られる。範囲が0から始まらない欄でも同じで、-50%から200%の文字の間隔が0%なら左から2割、3から20のPOINTSが5なら左から約1割2分が青い。灰色は、バーの右の端までで、その先には塗られない。
#[test]
fn slider_bar_is_blue_up_to_the_thumb_and_grey_up_to_its_right_end() {
    let dir = TempDir::new().unwrap();
    let mut runner = show_with_text(&dir, &FakeDialog::default());
    open_slider(&mut runner, LETTER_SPACING);
    let spacing = [0.1, 0.3].map(|share| fill_color_at(&mut runner, LETTER_SPACING, share));
    assert_eq!(spacing, [BLUE, GREY], "{LETTER_SPACING}");
    let strip = node_area(&runner, AccessibilityRole::Slider, LETTER_SPACING).expect("strip");
    let past_the_end = painted_color(&mut runner, (strip.right() - 3., strip.center().1));
    assert_ne!(past_the_end, GREY, "{LETTER_SPACING}");

    let dir = TempDir::new().unwrap();
    let mut runner = with_drawing(&dir);
    reveal(&mut runner, "POINTS");
    open_slider(&mut runner, "POINTS");
    let points = [0.05, 0.3].map(|share| fill_color_at(&mut runner, "POINTS", share));
    assert_eq!(points, [BLUE, GREY], "POINTS");
}

fn slider_box(runner: &TestingRunner, name: &str) -> Area {
    let strip = node_area(runner, AccessibilityRole::Slider, name)
        .unwrap_or_else(|| panic!("missing the slider of {name}"));
    runner
        .find_many(|node, element| {
            (element.accessibility().builder.role() == AccessibilityRole::Pane)
                .then(|| area_of(&node))
        })
        .into_iter()
        .find(|area| area.left <= strip.left && strip.right() <= area.right())
        .unwrap_or_else(|| panic!("missing the box of the slider of {name}"))
}

fn assert_inside(window: (f32, f32), area: Area) {
    assert!(area.left >= 0. && area.top >= 0., "{area:?}");
    assert!(area.right() <= window.0 - 2., "{area:?} {window:?}");
    assert!(area.bottom() <= window.1 - 2., "{area:?} {window:?}");
}

// ウィンドウの右の端の近くにある不透明度の欄でも、開いたスライダーの箱は、ウィンドウの中に収まる。1024pxの幅でも、狭いウィンドウでも同じである。
#[test]
fn slider_box_near_the_right_edge_stays_inside_the_window() {
    for window in [(1024., 768.), (800., 600.)] {
        let dir = TempDir::new().unwrap();
        let file = file_with(dir.path(), Kind::Image, 35);
        let mut runner = opened(&dir, file, &FakeDialog::default());
        resize_window(&mut runner, window);
        runner.sync_and_update();
        click_item(&mut runner, 0);

        open_slider(&mut runner, OPACITY);

        assert_inside(window, slider_box(&runner, OPACITY));
    }
}

fn font_size_box_with_the_field_at(space_below: f32) -> (Area, Area) {
    let dir = TempDir::new().unwrap();
    let mut runner = show_with_text(&dir, &FakeDialog::default());
    let title = label_area(&runner, |text| text == FORMAT_TITLE).expect("missing the title");
    let field = font_size_fields(&runner)[0].area;
    let by = WINDOW.1 - space_below - field.bottom();
    drag(&mut runner, title.center(), (0., by), true);
    settle(&mut runner);
    let field = font_size_fields(&runner)[0].area;
    assert!(
        (WINDOW.1 - field.bottom() - space_below).abs() < 1.,
        "{field:?}"
    );

    open_slider(&mut runner, FONT_SIZE);

    let area = slider_box(&runner, FONT_SIZE);
    assert_inside(WINDOW, area);
    (area, field)
}

// フォントサイズの欄の下に、箱とウィンドウの端との4pxのすき間が入るときは、箱は欄の下に開く。入らないときは、箱は欄の上に、欄から2px以上離れて開く。
#[test]
fn slider_box_opens_above_its_field_only_when_it_does_not_fit_below() {
    let (area, field) = font_size_box_with_the_field_at(30.);
    assert!(area.top > field.bottom(), "{area:?} {field:?}");

    let (area, field) = font_size_box_with_the_field_at(24.);
    let gap = field.top - area.bottom();
    assert!((2. ..6.).contains(&gap), "{area:?} {field:?}");
}

fn brightest_in(runner: &mut TestingRunner, area: Area) -> u8 {
    let image = rendered(runner);
    let (left, top) = (area.left.floor() as u32, area.top.floor() as u32);
    let (right, bottom) = (area.right().ceil() as u32, area.bottom().ceil() as u32);
    (left..right)
        .flat_map(|x| (top..bottom).map(move |y| (x, y)))
        .map(|(x, y)| image.get_pixel(x, y).0[0])
        .max()
        .unwrap_or(0)
}

// 影を付けていないとき、影の欄の▼は、押せない欄と同じ暗い色で描かれる。影を付けると、▼は明るくなる。
#[test]
fn disabled_slider_button_is_dimmed_like_its_field() {
    let dir = TempDir::new().unwrap();
    let mut runner = show_with_text(&dir, &FakeDialog::default());
    let names = ["影の横のずれ", "影の縦のずれ", "影のぼかし"];
    let buttons = names.map(|name| slider_button(&runner, name).expect(name));

    let off = buttons.map(|button| brightest_in(&mut runner, button));
    press_choice(&mut runner, "影");
    let on = buttons.map(|button| brightest_in(&mut runner, button));

    assert_eq!(off, [DISABLED_TEXT; 3]);
    assert_eq!(on, [ENABLED_BUTTON; 3]);
}

fn delete_and_backspace(runner: &mut TestingRunner) {
    press_delete(runner);
    send_key(runner, NamedKey::Backspace, Modifiers::empty());
}

// 画像を選んで不透明度のスライダーを開き、フォーカスがスライダーにあるとき、DeleteとBackspaceは画像を消さない。スライダーも開いたままである。
#[test]
fn delete_on_an_open_slider_keeps_the_selected_image() {
    let dir = TempDir::new().unwrap();
    let mut runner = image_selected_in_the_panel(&dir);
    open_slider(&mut runner, OPACITY);
    assert_eq!(focused_role(&mut runner), Some(AccessibilityRole::Slider));

    delete_and_backspace(&mut runner);

    assert_eq!(items(&runner).len(), 2);
    assert!(slider_values(&runner, OPACITY).is_some());
}

// キャレットの隠れたテキストを選んで角度のスライダーを開くと、DeleteとBackspaceはテキストを消さない。
#[test]
fn delete_on_an_open_slider_keeps_a_text_with_a_hidden_caret() {
    let dir = TempDir::new().unwrap();
    let mut runner = text_clicked_in_the_panel(&dir);
    assert!(!has_caret(&runner));
    open_slider(&mut runner, ANGLE);

    delete_and_backspace(&mut runner);

    assert_eq!(items(&runner).len(), 1);
    assert!(slider_values(&runner, ANGLE).is_some());
}

// スライダーのつまみをマウスで押したまま動かしている間は、Deleteは何もしない。
#[test]
fn delete_while_the_thumb_is_dragged_does_nothing() {
    let dir = TempDir::new().unwrap();
    let mut runner = image_selected_in_the_panel(&dir);
    open_slider(&mut runner, OPACITY);
    let strip = node_area(&runner, AccessibilityRole::Slider, OPACITY).expect(OPACITY);
    let at = strip.center();
    mouse(&mut runner, MouseEventName::MouseDown, at);
    mouse(&mut runner, MouseEventName::MouseMove, (at.0 - 20., at.1));

    press_delete(&mut runner);
    mouse(&mut runner, MouseEventName::MouseUp, (at.0 - 20., at.1));

    assert_eq!(items(&runner).len(), 2);
}

// フォーカスが不透明度の欄そのものにあるときのDeleteは、欄の文字を消す。オブジェクトは消えない。
#[test]
fn delete_in_a_number_field_edits_its_text() {
    let dir = TempDir::new().unwrap();
    let mut runner = image_selected_in_the_panel(&dir);
    let field = input(&runner, OPACITY).area.center();
    click_into_field(&mut runner, field);
    send_key(&mut runner, NamedKey::Home, Modifiers::empty());

    press_delete(&mut runner);

    assert_eq!(input(&runner, OPACITY).text, "00");
    assert_eq!(items(&runner).len(), 2);
}

fn mouse(runner: &mut TestingRunner, name: MouseEventName, at: (f32, f32)) {
    let button = (name != MouseEventName::MouseMove).then_some(MouseButton::Left);
    runner.send_event(PlatformEvent::Mouse {
        name,
        cursor: (f64::from(at.0), f64::from(at.1)).into(),
        button,
    });
    settle(runner);
}

const RANGES: &[u8] =
    include_bytes!("../../../../drawing-function/drawing-function-host/tests/plugins/ranges.wasm");

fn ranges(dir: &TempDir) -> TestingRunner {
    with_plugin_in_a_tall_window(dir, RANGES)
}

fn opened_option(runner: &mut TestingRunner, name: &str) -> Option<(f64, f64, f64, f64)> {
    reveal(runner, name);
    slider_button(runner, name)?;
    open_slider(runner, name);
    let (value, min, max) = slider_values(runner, name)?;
    Some((value, min, max, slider_step(runner, name)?))
}

pub(super) fn key_on_slider(runner: &mut TestingRunner, key: NamedKey) {
    send_key(runner, key, Modifiers::empty());
}

// 整数の欄のスライダーは、最大値が500を超えても、右の端で500になる。整数の全範囲を持つ欄でも同じである。1から5までの狭い欄でも、1ずつ動く。最小値が500を超える欄と、最小値と最大値が同じ欄には、スライダーがない。
#[test]
fn integer_option_sliders_end_at_500_and_need_room() {
    let dir = TempDir::new().unwrap();
    let mut runner = ranges(&dir);
    for (name, min) in [("WIDE", -10.), ("FULL", f64::from(i32::MIN))] {
        assert_eq!(
            opened_option(&mut runner, name),
            Some((0., min, 500., 1.)),
            "{name}"
        );
        press_slider_end(&mut runner, name, true);
        assert_eq!(input(&runner, name).text, "500", "{name}");
        open_slider(&mut runner, name);
    }
    assert_eq!(opened_option(&mut runner, "FEW"), Some((2., 1., 5., 1.)));
    open_slider(&mut runner, "FEW");
    for name in ["HIGH", "SAME"] {
        assert_eq!(opened_option(&mut runner, name), None, "{name}");
    }
}

// 小数の欄のスライダーの端は、プラグインの最小値と、最大値と500の小さいほうで、刻みの倍数でなくても、そのまま選べる。間の位置は、最小値から刻みずつである。0.25から2までの欄では、0.25の次が0.35で、2の前が1.95である。値に、小数の誤差は出ない。
#[test]
fn float_option_sliders_reach_both_ends_and_step_from_the_minimum() {
    let dir = TempDir::new().unwrap();
    let mut runner = ranges(&dir);
    assert_eq!(opened_option(&mut runner, "TEN"), Some((2., 0., 10., 1.)));
    open_slider(&mut runner, "TEN");

    assert_eq!(
        opened_option(&mut runner, "HALF"),
        Some((0.5, 0.25, 2., 0.1))
    );
    key_on_slider(&mut runner, NamedKey::Home);
    key_on_slider(&mut runner, NamedKey::ArrowRight);
    assert_eq!(input(&runner, "HALF").text, "0.35");
    key_on_slider(&mut runner, NamedKey::End);
    assert_eq!(input(&runner, "HALF").text, "2");
    key_on_slider(&mut runner, NamedKey::ArrowLeft);
    assert_eq!(input(&runner, "HALF").text, "1.95");
    press_slider_end(&mut runner, "HALF", false);
    assert_eq!(input(&runner, "HALF").text, "0.25");
    open_slider(&mut runner, "HALF");

    assert_eq!(
        opened_option(&mut runner, "TINY"),
        Some((0.002, 0.001, 0.005, 0.01))
    );
    press_slider_end(&mut runner, "TINY", true);
    assert_eq!(input(&runner, "TINY").text, "0.005");
    press_slider_end(&mut runner, "TINY", false);
    assert_eq!(input(&runner, "TINY").text, "0.001");
    open_slider(&mut runner, "TINY");

    assert_eq!(
        opened_option(&mut runner, "HUGE"),
        Some((0., -1e19, 500., 1.))
    );
    press_slider_end(&mut runner, "HUGE", true);
    assert_eq!(input(&runner, "HUGE").text, "500");
}

const SHADOW_BLUR: &str = "影のぼかし";

fn settings_written(dir: &TempDir) -> std::time::SystemTime {
    std::fs::metadata(dir.path().join("settings.json"))
        .and_then(|metadata| metadata.modified())
        .unwrap()
}

// 影のぼかしのつまみを引く間、1つの目盛りの中でマウスを何度動かしても、値を送るのは押したときの1回だけで、設定のファイルは書き直されない。
#[test]
fn moves_within_one_tick_send_the_value_only_once() {
    let dir = TempDir::new().unwrap();
    let mut runner = show_with_text(&dir, &FakeDialog::default());
    press_choice(&mut runner, "影");
    open_slider(&mut runner, SHADOW_BLUR);
    let strip = node_area(&runner, AccessibilityRole::Slider, SHADOW_BLUR).expect(SHADOW_BLUR);
    let at = (strip.left + strip.width / 2., strip.center().1);
    mouse(&mut runner, MouseEventName::MouseDown, at);
    settle(&mut runner);
    let written = settings_written(&dir);

    for nudge in [0.1, -0.1, 0.2, -0.2, 0.3] {
        mouse(&mut runner, MouseEventName::MouseMove, (at.0 + nudge, at.1));
    }
    settle(&mut runner);

    assert_eq!(shadow_input(&runner, SHADOW_BLUR).text, "50");
    assert_eq!(settings_written(&dir), written);
    mouse(&mut runner, MouseEventName::MouseUp, at);
}

const APP_SETTINGS: &str = "アプリの設定";

// 不透明度と角度のスライダーのつまみを押したまま、アプリの設定のダイアログが出ると、ボタンを離す前にスライダーは閉じる。ボタンを離すと、スライダーは閉じていて、フォーカスはスライダーに戻らない。ダイアログを閉じても、スライダーは閉じたままである。
#[test]
fn look_slider_held_while_a_modal_dialog_comes_up_stays_closed() {
    for name in [OPACITY, ANGLE] {
        let dir = TempDir::new().unwrap();
        let WithMenuBar {
            mut runner,
            menu_bar,
            ..
        } = image_opened_by_the_menu_bar(&dir);
        focus_like_a_window(&runner);
        open_slider(&mut runner, name);
        let strip = node_area(&runner, AccessibilityRole::Slider, name).expect(name);
        mouse(&mut runner, MouseEventName::MouseDown, strip.center());

        menu_bar.press(MenuCommand::AppSettings);
        wait_until(&mut runner, "the app settings shown", |runner| {
            label_area(runner, |text| text == APP_SETTINGS).is_some()
        });
        settle(&mut runner);
        assert_eq!(slider_values(&runner, name), None, "{name}");
        mouse(&mut runner, MouseEventName::MouseUp, strip.center());
        settle(&mut runner);

        assert_eq!(slider_values(&runner, name), None, "{name}");
        assert_ne!(
            focused_role(&mut runner),
            Some(AccessibilityRole::Slider),
            "{name}"
        );
        runner.press_key(Key::Named(NamedKey::Escape));
        wait_until(&mut runner, "the app settings closed", |runner| {
            label_area(runner, |text| text == APP_SETTINGS).is_none()
        });
        settle(&mut runner);
        assert_eq!(slider_values(&runner, name), None, "{name}");
    }
}

// 角度のスライダーの左の端を押すと、角度の欄は180を示すが、つまみは左の端の-180に残る。左の矢印キーでは動かず、右の矢印キーで-179になる。Homeで左の端に戻る。閉じて開き直すと、180の角度のつまみは右の端にある。
#[test]
fn angle_slider_keeps_its_thumb_at_the_left_end_at_minus_180() {
    let dir = TempDir::new().unwrap();
    let file = file_with_look(dir.path(), Kind::Image, r#""rotation": 30"#);
    let mut runner = opened(&dir, file, &FakeDialog::default());
    click_item(&mut runner, 0);
    open_slider(&mut runner, ANGLE);

    press_slider_end(&mut runner, ANGLE, false);
    assert_eq!(input(&runner, ANGLE).text, "180");
    assert_eq!(slider_values(&runner, ANGLE), Some((-180., -180., 180.)));
    send_key(&mut runner, NamedKey::ArrowLeft, Modifiers::empty());
    assert_eq!(slider_values(&runner, ANGLE), Some((-180., -180., 180.)));
    send_key(&mut runner, NamedKey::ArrowRight, Modifiers::empty());
    assert_eq!(input(&runner, ANGLE).text, "-179");
    send_key(&mut runner, NamedKey::Home, Modifiers::empty());
    assert_eq!(input(&runner, ANGLE).text, "180");
    assert_eq!(slider_values(&runner, ANGLE), Some((-180., -180., 180.)));

    open_slider(&mut runner, ANGLE);
    open_slider(&mut runner, ANGLE);
    assert_eq!(slider_values(&runner, ANGLE), Some((180., -180., 180.)));
}

pub(super) fn expanded(runner: &TestingRunner, name: &str) -> Option<bool> {
    runner.find(|_, element| {
        let builder = &element.accessibility().builder;
        (builder.role() == AccessibilityRole::Button
            && builder.label() == Some(format!("{name}のスライダー").as_str()))
        .then(|| builder.is_expanded())?
    })
}

fn has_list_box(runner: &TestingRunner) -> bool {
    runner
        .find(|_, element| {
            (element.accessibility().builder.role() == AccessibilityRole::ListBox).then_some(())
        })
        .is_some()
}

// スライダーの▼は、閉じているときは閉じている、開いているときは開いていると、支援技術に伝える。開いたスライダーの箱は、項目の一覧（リストボックス）ではない。
#[test]
fn slider_button_tells_whether_its_slider_is_open() {
    let dir = TempDir::new().unwrap();
    let mut runner = show_with_text(&dir, &FakeDialog::default());
    assert_eq!(expanded(&runner, LETTER_SPACING), Some(false));

    open_slider(&mut runner, LETTER_SPACING);

    assert_eq!(expanded(&runner, LETTER_SPACING), Some(true));
    assert!(!has_list_box(&runner));
}

// 行の高さをスライダーで300%にしたあと、欄を空にして離れると、行の高さは「自動」に戻り、スライダーのつまみは100%の所に戻る。
#[test]
fn line_height_goes_back_to_auto_when_emptied_after_sliding() {
    let dir = TempDir::new().unwrap();
    let mut runner = show_with_text(&dir, &FakeDialog::default());
    open_slider(&mut runner, LINE_HEIGHT);
    press_slider_end(&mut runner, LINE_HEIGHT, true);
    open_slider(&mut runner, LINE_HEIGHT);
    assert_eq!(input(&runner, LINE_HEIGHT).text, "300");

    replace(&mut runner, LINE_HEIGHT, "");
    runner.press_key(Key::Named(NamedKey::Tab));
    settle(&mut runner);

    assert_eq!(input(&runner, LINE_HEIGHT).text, "自動");
    open_slider(&mut runner, LINE_HEIGHT);
    assert_eq!(slider_values(&runner, LINE_HEIGHT), Some((100., 50., 300.)));
}

// 行の高さのスライダーを開いたまま、その上の文字の間隔の欄の▼を押すと、行の高さのスライダーは閉じ、文字の間隔のスライダーだけが開く。
#[test]
fn opening_a_second_slider_closes_the_first() {
    let dir = TempDir::new().unwrap();
    let mut runner = show_with_text(&dir, &FakeDialog::default());
    open_slider(&mut runner, LINE_HEIGHT);

    open_slider(&mut runner, LETTER_SPACING);

    assert_eq!(slider_values(&runner, LINE_HEIGHT), None);
    assert_eq!(
        slider_values(&runner, LETTER_SPACING),
        Some((0., -50., 200.))
    );
}

// 0.1から1までのRatioのスライダーで、Endで右の端にしたあと←を押すと、1目盛り左の0.99になる。
#[test]
fn left_key_from_the_right_end_of_a_float_slider_moves_one_step() {
    let dir = TempDir::new().unwrap();
    let mut runner = with_drawing(&dir);
    reveal(&mut runner, "Ratio");
    open_slider(&mut runner, "Ratio");

    key_on_slider(&mut runner, NamedKey::End);
    assert_eq!(input(&runner, "Ratio").text, "1");
    key_on_slider(&mut runner, NamedKey::ArrowLeft);

    assert_eq!(input(&runner, "Ratio").text, "0.99");
}

// 影のぼかしのスライダーが右の端にあるとき、→とEndを押しても、値は送られず、設定のファイルは書き直されない。
#[test]
fn keys_past_the_right_end_send_nothing() {
    let dir = TempDir::new().unwrap();
    let mut runner = show_with_text(&dir, &FakeDialog::default());
    press_choice(&mut runner, "影");
    open_slider(&mut runner, SHADOW_BLUR);
    key_on_slider(&mut runner, NamedKey::End);
    settle(&mut runner);
    assert_eq!(shadow_input(&runner, SHADOW_BLUR).text, "100");
    let written = settings_written(&dir);

    key_on_slider(&mut runner, NamedKey::ArrowRight);
    key_on_slider(&mut runner, NamedKey::End);
    settle(&mut runner);

    assert_eq!(settings_written(&dir), written);
}

fn is_disabled(runner: &TestingRunner, name: &str) -> Option<bool> {
    runner.find(|_, element| {
        let builder = &element.accessibility().builder;
        (builder.role() == AccessibilityRole::Button
            && builder.label() == Some(format!("{name}のスライダー").as_str()))
        .then(|| builder.is_disabled())
    })
}

// 影を付けていないとき、影のぼかしの▼は、押せないボタンとして支援技術に伝わる。影を付けると、押せるボタンとして伝わる。
#[test]
fn slider_button_tells_whether_it_can_be_pressed() {
    let dir = TempDir::new().unwrap();
    let mut runner = show_with_text(&dir, &FakeDialog::default());
    assert_eq!(is_disabled(&runner, SHADOW_BLUR), Some(true));

    press_choice(&mut runner, "影");

    assert_eq!(is_disabled(&runner, SHADOW_BLUR), Some(false));
}

// 影のぼかしのスライダーが左の端にあるとき、←とHomeを押しても、値は送られず、設定のファイルは書き直されない。
#[test]
fn keys_past_the_left_end_send_nothing() {
    let dir = TempDir::new().unwrap();
    let mut runner = show_with_text(&dir, &FakeDialog::default());
    press_choice(&mut runner, "影");
    open_slider(&mut runner, SHADOW_BLUR);
    key_on_slider(&mut runner, NamedKey::Home);
    settle(&mut runner);
    assert_eq!(shadow_input(&runner, SHADOW_BLUR).text, "0");
    let written = settings_written(&dir);

    key_on_slider(&mut runner, NamedKey::ArrowLeft);
    key_on_slider(&mut runner, NamedKey::Home);
    settle(&mut runner);

    assert_eq!(settings_written(&dir), written);
}

const TIGHT: &[u8] =
    include_bytes!("../../../../drawing-function/drawing-function-host/tests/plugins/tight.wasm");

// 描画オプションの本文が234pxの高さでちょうど収まるとき、入力欄の右の端を押すとその入力欄に書け、▼を押すとスライダーが開く。234pxは、ScrollViewが100%をf32で計算すると、わずかに小さくなる高さである。
#[test]
fn the_right_end_of_option_rows_takes_a_click_at_an_exact_fit() {
    let dir = TempDir::new().unwrap();
    let mut runner = with_plugin_in_a_tall_window(&dir, TIGHT);
    reveal(&mut runner, "TEN");
    let area = input(&runner, "TEN").area;

    click(&mut runner, (area.right() - 2., area.center().1));
    runner.write_text("7");
    runner.sync_and_update();

    assert!(
        input(&runner, "TEN").text.ends_with('7'),
        "{}",
        input(&runner, "TEN").text
    );
    open_slider(&mut runner, "TEN");
    assert!(slider_values(&runner, "TEN").is_some());
}

// -πからπまでの欄のスライダーで、→を押すたびに値が変わり、←で左の端まで戻る。Endでπに、Homeで-πにちょうど届く。
#[test]
fn arrow_keys_keep_moving_over_a_minimum_with_many_decimals() {
    let dir = TempDir::new().unwrap();
    let mut runner = ranges(&dir);
    reveal(&mut runner, "PI");
    open_slider(&mut runner, "PI");
    key_on_slider(&mut runner, NamedKey::Home);
    let left = input(&runner, "PI").text;
    assert_eq!(left, "-3.141592653589793");

    let mut texts = vec![left.clone()];
    for key in [NamedKey::ArrowRight; 4]
        .into_iter()
        .chain([NamedKey::ArrowLeft; 4])
    {
        key_on_slider(&mut runner, key);
        let text = input(&runner, "PI").text;
        assert_ne!(Some(&text), texts.last(), "{texts:?}");
        texts.push(text);
    }
    assert_eq!(texts.last(), Some(&left), "{texts:?}");

    key_on_slider(&mut runner, NamedKey::End);
    assert_eq!(input(&runner, "PI").text, "3.141592653589793");
    for _ in 0..3 {
        let before = input(&runner, "PI").text;
        key_on_slider(&mut runner, NamedKey::ArrowLeft);
        assert_ne!(input(&runner, "PI").text, before);
    }
}

// 最小値が-0.30000000000000004で最大値が0.3の欄のスライダーで、真ん中の目盛りは0と示され、-0とは示されない。
#[test]
fn the_middle_tick_around_zero_shows_no_minus_sign() {
    let dir = TempDir::new().unwrap();
    let mut runner = ranges(&dir);
    reveal(&mut runner, "ZERO");
    open_slider(&mut runner, "ZERO");
    key_on_slider(&mut runner, NamedKey::Home);

    for _ in 0..5 {
        key_on_slider(&mut runner, NamedKey::PageUp);
    }

    assert_eq!(input(&runner, "ZERO").text, "0");
}

fn focus_the_letter_spacing_input(runner: &mut TestingRunner) {
    super::keyboard::navigate_with_the_keyboard(runner);
    let at = input(runner, LETTER_SPACING).area.center();
    click_into_field(runner, at);
}

fn focused_input_of(runner: &mut TestingRunner, name: &str) -> bool {
    focused_role(runner) == Some(AccessibilityRole::TextInput)
        && super::keyboard::focused_area(runner) == Some(input(runner, name).area)
}

// 文字の間隔の入力欄でTabを1回押すと、フォーカスは次の行の高さの入力欄に移る。▼のボタンには止まらない。
#[test]
fn one_tab_goes_from_a_number_field_to_the_next_field() {
    let dir = TempDir::new().unwrap();
    let mut runner = show_with_text(&dir, &FakeDialog::default());
    focus_the_letter_spacing_input(&mut runner);
    assert!(focused_input_of(&mut runner, LETTER_SPACING));

    super::keyboard::press(&mut runner, Key::Named(NamedKey::Tab));

    assert!(focused_input_of(&mut runner, LINE_HEIGHT));
}

fn letter_spacing_slider(runner: &TestingRunner) -> Option<Area> {
    node_area(runner, AccessibilityRole::Slider, LETTER_SPACING)
}

// 文字の間隔の入力欄でAlt+↓を押すと、スライダーが開き、フォーカスがスライダーに移る。
#[test]
fn alt_down_in_a_number_field_opens_its_slider_with_the_focus() {
    let dir = TempDir::new().unwrap();
    let mut runner = show_with_text(&dir, &FakeDialog::default());
    focus_the_letter_spacing_input(&mut runner);

    send_key(&mut runner, NamedKey::ArrowDown, Modifiers::ALT);

    assert!(letter_spacing_slider(&runner).is_some());
    assert!(super::keyboard::is_focused_on(
        &mut runner,
        AccessibilityRole::Slider,
        LETTER_SPACING
    ));
}

// 文字の間隔の入力欄で、Altなしの↓を押しても、スライダーは開かず、フォーカスは入力欄に残る。
#[test]
fn down_without_alt_in_a_number_field_keeps_the_slider_closed() {
    let dir = TempDir::new().unwrap();
    let mut runner = show_with_text(&dir, &FakeDialog::default());
    focus_the_letter_spacing_input(&mut runner);

    send_key(&mut runner, NamedKey::ArrowDown, Modifiers::empty());

    assert!(letter_spacing_slider(&runner).is_none());
    assert!(focused_input_of(&mut runner, LETTER_SPACING));
}

// 文字の間隔の入力欄でAlt+↓で開いたスライダーでTabを押すと、スライダーは閉じ、フォーカスは次の行の高さの入力欄に移る。
#[test]
fn tab_on_an_open_slider_goes_to_the_next_field() {
    let dir = TempDir::new().unwrap();
    let mut runner = show_with_text(&dir, &FakeDialog::default());
    focus_the_letter_spacing_input(&mut runner);
    send_key(&mut runner, NamedKey::ArrowDown, Modifiers::ALT);
    assert!(letter_spacing_slider(&runner).is_some());

    super::keyboard::press(&mut runner, Key::Named(NamedKey::Tab));

    assert!(letter_spacing_slider(&runner).is_none());
    assert!(focused_input_of(&mut runner, LINE_HEIGHT));
}

// 文字の間隔の入力欄でAlt+↓で開いたスライダーでShift+Tabを押すと、スライダーは閉じ、フォーカスは文字の間隔の入力欄に戻る。
#[test]
fn shift_tab_on_an_open_slider_goes_back_to_its_input() {
    let dir = TempDir::new().unwrap();
    let mut runner = show_with_text(&dir, &FakeDialog::default());
    focus_the_letter_spacing_input(&mut runner);
    send_key(&mut runner, NamedKey::ArrowDown, Modifiers::ALT);
    assert!(letter_spacing_slider(&runner).is_some());

    super::keyboard::shift_tab(&mut runner);

    assert!(letter_spacing_slider(&runner).is_none());
    assert!(focused_input_of(&mut runner, LETTER_SPACING));
}

// 文字の間隔のスライダーのバーをマウスで押したままTabを押すと、スライダーは閉じ、フォーカスは次の行の高さの入力欄に移る。そのあとボタンを離しても、スライダーは閉じたままで、フォーカスはスライダーに戻らない。
#[test]
fn tab_while_the_thumb_is_held_closes_the_slider() {
    let dir = TempDir::new().unwrap();
    let mut runner = show_with_text(&dir, &FakeDialog::default());
    focus_the_letter_spacing_input(&mut runner);
    send_key(&mut runner, NamedKey::ArrowDown, Modifiers::ALT);
    let at = letter_spacing_slider(&runner)
        .expect(LETTER_SPACING)
        .center();
    mouse(&mut runner, MouseEventName::MouseDown, at);

    super::keyboard::press(&mut runner, Key::Named(NamedKey::Tab));
    assert!(letter_spacing_slider(&runner).is_none());
    assert!(focused_input_of(&mut runner, LINE_HEIGHT));

    mouse(&mut runner, MouseEventName::MouseUp, at);

    assert!(letter_spacing_slider(&runner).is_none());
    assert_ne!(focused_role(&mut runner), Some(AccessibilityRole::Slider));
}

// ▼をマウスで押して開いた文字の間隔のスライダーでEnterを押すと、スライダーは閉じ、フォーカスは入力欄に移らない。
#[test]
fn enter_on_a_slider_opened_by_the_pointer_does_not_focus_the_input() {
    let dir = TempDir::new().unwrap();
    let mut runner = show_with_text(&dir, &FakeDialog::default());
    open_slider(&mut runner, LETTER_SPACING);
    assert!(super::keyboard::is_focused_on(
        &mut runner,
        AccessibilityRole::Slider,
        LETTER_SPACING
    ));

    super::keyboard::press(&mut runner, Key::Named(NamedKey::Enter));

    assert!(letter_spacing_slider(&runner).is_none());
    assert!(!focused_input_of(&mut runner, LETTER_SPACING));
}

// 文字の間隔のスライダーからTabで次の欄へ進んだあと、文字の間隔の▼を押すと、スライダーがまた開く。
#[test]
fn the_slider_button_opens_the_slider_again_after_tab_left_it() {
    let dir = TempDir::new().unwrap();
    let mut runner = show_with_text(&dir, &FakeDialog::default());
    focus_the_letter_spacing_input(&mut runner);
    send_key(&mut runner, NamedKey::ArrowDown, Modifiers::ALT);
    super::keyboard::press(&mut runner, Key::Named(NamedKey::Tab));
    assert!(letter_spacing_slider(&runner).is_none());

    open_slider(&mut runner, LETTER_SPACING);

    assert!(letter_spacing_slider(&runner).is_some());
}
