use freya::prelude::*;
use freya_testing::prelude::*;
use tempfile::TempDir;

use super::background_image::is_disabled;
use super::color_code::shown_code_width;
use super::format_spacing::{input, replace};
use super::leaving::label_areas;
use super::object_opacity::{KINDS, Kind, LOWER, UPPER, assert_near_color, file_with_look, opened};
use super::object_panel::panel_area;
use super::opacity_field::line_texts;
use super::saving::FakeDialog;
use super::selection::click_item;
use super::sheet_view::{area_of, assert_near, painted_color, sheet_area};
use super::text::items;
use super::waiting::settle;

const ANGLE: &str = "角度";
const OPACITY: &str = "不透明度";
const SAVE: &str = "保存";
const SHEET_WIDTH: f32 = 600.;
// The upper object covers x 150..450 and y 150..270, and its center is at (300, 210). Turned by
// 90 degrees, it covers x 240..360 and y 60..360. The lower image covers x 100..300 and
// y 100..350.
const ONLY_IN_TURNED: (f32, f32) = (330., 80.);
const ONLY_IN_FRAME: (f32, f32) = (200., 210.);

fn opened_with(dir: &TempDir, kind: Kind, degrees: &str) -> TestingRunner {
    let file = file_with_look(dir.path(), kind, &format!(r#""rotation": {degrees}"#));
    opened(dir, file, &FakeDialog::default())
}

fn leave_by_enter(runner: &mut TestingRunner) {
    runner.press_key(Key::Named(NamedKey::Enter));
    settle(runner);
}

fn color_on_sheet(runner: &mut TestingRunner, point: (f32, f32)) -> [u8; 3] {
    let sheet = sheet_area(runner);
    let scale = sheet.width / SHEET_WIDTH;
    painted_color(
        runner,
        (sheet.left + point.0 * scale, sheet.top + point.1 * scale),
    )
}

// 角度の欄は、合成方法のメニューと不透明度の欄と同じ行の、「%」の右にある。欄の右には「°」があり、「°」まで、オブジェクトパネルの中に収まる。行は、最初の項目より上にある。
#[test]
fn angle_field_is_right_of_the_percent_sign_in_the_row_of_the_opacity_field() {
    let dir = TempDir::new().unwrap();
    let runner = opened_with(&dir, Kind::Image, "0");

    let field = input(&runner, ANGLE).area;

    let panel = panel_area(&runner);
    let opacity = input(&runner, OPACITY).area;
    let first = items(&runner)[0].area;
    let sign_in_panel = |text: &str| {
        label_areas(&runner, text)
            .into_iter()
            .find(|area| panel.contains(area.center()))
            .unwrap_or_else(|| panic!("missing the sign: {text}"))
    };
    let (percent, degree) = (sign_in_panel("%"), sign_in_panel("°"));
    assert_eq!(
        field.center().1,
        opacity.center().1,
        "{opacity:?} {field:?}"
    );
    assert!(opacity.right() <= percent.left, "{opacity:?} {percent:?}");
    assert!(percent.right() <= field.left, "{percent:?} {field:?}");
    assert!(field.right() <= degree.left, "{field:?} {degree:?}");
    assert!(field.top <= degree.center().1 && degree.center().1 <= field.bottom());
    assert!(degree.right() <= panel.right(), "{degree:?} {panel:?}");
    assert!(field.bottom() <= first.top, "{field:?} {first:?}");
}

fn widest_sample(runner: &TestingRunner, is_sample: impl Fn(&str) -> bool) -> f32 {
    runner
        .find_many(|node, element| {
            Label::try_downcast(element)
                .filter(|label| is_sample(&label.text) && label.accessibility.builder.is_hidden())
                .map(|_| area_of(&node).width)
        })
        .into_iter()
        .fold(0., f32::max)
}

fn is_angle_sample(text: &str) -> bool {
    ('0'..='9').any(|digit| text == format!("-1{digit}{digit}.{digit}"))
}

fn assert_fits_closely(runner: &mut TestingRunner, name: &str, text: &str, widest: f32) {
    click_item(runner, 0);
    replace(runner, name, text);
    let field = input(runner, name);
    assert_eq!(field.text, text);
    assert!(widest > 0.);
    assert!(
        shown_code_width(runner, text) <= field.area.width,
        "{text} is cut in {:?}",
        field.area
    );
    assert_near(field.area.width, (widest + 12.).ceil());
}

// 不透明度の欄の幅は、いちばん幅の広い値の「100」の文字の幅に、左右の余白の6pxずつを足して、小数を切り上げた幅である。「100」は、切れずに欄に収まる。
#[test]
fn opacity_field_is_just_wide_enough_for_100() {
    let dir = TempDir::new().unwrap();
    let mut runner = opened_with(&dir, Kind::Image, "0");
    let widest = widest_sample(&runner, |text| text == "100");

    assert_fits_closely(&mut runner, OPACITY, "100", widest);
}

// 角度の欄の幅は、いちばん幅の広い6字の値（「-1」と、同じ数字を2つと、「.」と、その数字を並べた見本のうち、いちばん幅の広いもの）の文字の幅に、左右の余白の6pxずつを足して、小数を切り上げた幅である。「-180.0」は、切れずに欄に収まる。
#[test]
fn angle_field_is_just_wide_enough_for_minus_180_point_0() {
    let dir = TempDir::new().unwrap();
    let mut runner = opened_with(&dir, Kind::Image, "0");
    let widest = widest_sample(&runner, is_angle_sample);

    assert_fits_closely(&mut runner, ANGLE, "-180.0", widest);
}

// 不透明度と角度の欄の幅を決めるために置いた見本の文字は、どれも読み上げから隠れている。
#[test]
fn sample_values_that_size_the_look_fields_are_hidden_from_screen_readers() {
    let dir = TempDir::new().unwrap();
    let runner = opened_with(&dir, Kind::Image, "0");

    let samples: Vec<bool> = runner
        .find_many(|_, element| {
            Label::try_downcast(element)
                .filter(|label| label.text == "100" || is_angle_sample(&label.text))
                .map(|label| label.accessibility.builder.is_hidden())
        })
        .into_iter()
        .collect();

    assert_eq!(samples.len(), 11);
    assert!(samples.iter().all(|hidden| *hidden), "{samples:?}");
}

// 何も選択していないとき、角度の欄は空で、押せない。オブジェクトを選択すると、欄は押せるようになり、そのオブジェクトの角度を表示する。画像、描画オブジェクト、テキストオブジェクトのどれも同じである。
#[test]
fn angle_field_shows_the_angle_of_the_selected_object() {
    for kind in KINDS {
        let dir = TempDir::new().unwrap();
        let mut runner = opened_with(&dir, kind, "-12.5");
        let unselected = input(&runner, ANGLE);
        assert!(unselected.is_disabled, "{kind:?}");
        assert_eq!(unselected.text, "", "{kind:?}");

        click_item(&mut runner, 0);
        let upper = input(&runner, ANGLE);
        click_item(&mut runner, 1);
        let lower = input(&runner, ANGLE);

        assert!(!upper.is_disabled, "{kind:?}");
        assert_eq!(
            (upper.text.as_str(), lower.text.as_str()),
            ("-12.5", "0"),
            "{kind:?}"
        );
    }
}

// 角度の欄に90を打つと、選択している画像と描画オブジェクトは、その場で、90度回って台紙に描かれる。
#[test]
fn typed_angle_turns_the_selected_picture_at_once() {
    for kind in [Kind::Image, Kind::Drawing] {
        let dir = TempDir::new().unwrap();
        let mut runner = opened_with(&dir, kind, "0");
        click_item(&mut runner, 0);
        let case = format!("{kind:?}");
        assert_near_color(color_on_sheet(&mut runner, ONLY_IN_FRAME), UPPER, &case);

        replace(&mut runner, ANGLE, "90");

        assert_near_color(color_on_sheet(&mut runner, ONLY_IN_TURNED), UPPER, &case);
        assert_near_color(color_on_sheet(&mut runner, ONLY_IN_FRAME), LOWER, &case);
    }
}

// 角度の欄に打った角度は、選択しているオブジェクトだけに入る。ほかのオブジェクトを選択すると、欄はそのオブジェクトの角度になり、元のオブジェクトを選択し直すと、打った角度に戻る。画像、描画オブジェクト、テキストオブジェクトのどれも同じである。
#[test]
fn typed_angle_is_given_to_the_selected_object_only() {
    for kind in KINDS {
        let dir = TempDir::new().unwrap();
        let mut runner = opened_with(&dir, kind, "0");
        click_item(&mut runner, 0);

        replace(&mut runner, ANGLE, "-45.5");
        leave_by_enter(&mut runner);
        click_item(&mut runner, 1);
        let lower = input(&runner, ANGLE).text;
        click_item(&mut runner, 0);

        assert_eq!(lower, "0", "{kind:?}");
        assert_eq!(input(&runner, ANGLE).text, "-45.5", "{kind:?}");
    }
}

// 範囲の外の数、小数が2桁以上ある数、数でない文字、点で終わる数、空の欄は、オブジェクトに反映しない。欄からフォーカスが外れると、欄は、オブジェクトの今の角度の表示に戻る。
#[test]
fn text_that_is_not_an_angle_is_not_given_to_the_object() {
    for typed in ["180.1", "-181", "1.25", "abc", "5.", ""] {
        let dir = TempDir::new().unwrap();
        let mut runner = opened_with(&dir, Kind::Image, "30");
        click_item(&mut runner, 0);

        replace(&mut runner, ANGLE, typed);
        let while_typing = input(&runner, ANGLE).text;
        leave_by_enter(&mut runner);

        assert_eq!(while_typing, typed);
        assert_eq!(input(&runner, ANGLE).text, "30", "{typed}");
    }
}

// 欄からフォーカスが外れると、欄は、オブジェクトに入った角度を表示する。-180と打った欄は、180になる。
#[test]
fn field_shows_the_angle_of_the_object_when_it_loses_the_focus() {
    for (typed, shown) in [
        ("-180", "180"),
        ("45.0", "45"),
        ("-0.5", "-0.5"),
        ("０９０", "90"),
    ] {
        let dir = TempDir::new().unwrap();
        let mut runner = opened_with(&dir, Kind::Image, "30");
        click_item(&mut runner, 0);

        replace(&mut runner, ANGLE, typed);
        leave_by_enter(&mut runner);

        assert_eq!(input(&runner, ANGLE).text, shown, "{typed}");
    }
}

// テキストオブジェクトを選択して、角度の欄に打った文字は、テキストオブジェクトには入らない。
#[test]
fn typing_in_the_angle_field_does_not_change_the_selected_text() {
    let dir = TempDir::new().unwrap();
    let mut runner = opened_with(&dir, Kind::Text, "0");
    click_item(&mut runner, 0);

    replace(&mut runner, ANGLE, "40");

    assert_eq!(input(&runner, ANGLE).text, "40");
    assert_eq!(line_texts(&runner, 0), ["100% 通常", "HHHH"]);
}

// 開いた直後の台紙で、角度の欄から角度を変えると、保存していない変更になり、「保存」を押せるようになる。
#[test]
fn changed_angle_makes_the_save_button_pressable() {
    let dir = TempDir::new().unwrap();
    let mut runner = opened_with(&dir, Kind::Image, "0");
    click_item(&mut runner, 0);
    assert!(is_disabled(&runner, SAVE));

    replace(&mut runner, ANGLE, "40");

    assert!(!is_disabled(&runner, SAVE));
}

// 角度の欄でEnterを押すと、欄からフォーカスが外れる。そのあと打った数字は、欄に入らない。
#[test]
fn enter_leaves_the_angle_field() {
    let dir = TempDir::new().unwrap();
    let mut runner = opened_with(&dir, Kind::Image, "0");
    click_item(&mut runner, 0);
    replace(&mut runner, ANGLE, "4");

    runner.press_key(Key::Named(NamedKey::Enter));
    runner.sync_and_update();
    runner.write_text("5");
    runner.sync_and_update();

    assert_eq!(input(&runner, ANGLE).text, "4");
}
