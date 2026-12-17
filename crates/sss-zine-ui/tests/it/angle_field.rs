use freya::prelude::*;
use freya_testing::prelude::*;
use tempfile::TempDir;

use super::background_image::is_disabled;
use super::format_spacing::{input, replace};
use super::leaving::label_areas;
use super::object_opacity::{KINDS, Kind, LOWER, UPPER, assert_near_color, file_with_look, opened};
use super::object_panel::panel_area;
use super::opacity_field::line_texts;
use super::saving::FakeDialog;
use super::selection::click_item;
use super::sheet_view::{painted_color, sheet_area};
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

// 角度の欄は、オブジェクトパネルの、不透明度の欄の下、最初の項目より上にある。欄の右には「°」がある。角度は不透明度より桁が多いので、欄は不透明度の欄より広い。
#[test]
fn angle_field_is_below_the_opacity_field_and_wider_with_a_degree_sign_at_its_right() {
    let dir = TempDir::new().unwrap();
    let runner = opened_with(&dir, Kind::Image, "0");

    let field = input(&runner, ANGLE).area;

    let panel = panel_area(&runner);
    let opacity = input(&runner, OPACITY).area;
    let first = items(&runner)[0].area;
    assert!(panel.contains(field.center()), "{field:?} {panel:?}");
    assert!(opacity.bottom() <= field.top, "{opacity:?} {field:?}");
    assert!(field.bottom() <= first.top, "{field:?} {first:?}");
    assert!(opacity.width < field.width, "{opacity:?} {field:?}");
    let sign = label_areas(&runner, "°")
        .into_iter()
        .find(|area| panel.contains(area.center()))
        .expect("missing the degree sign");
    assert!(field.right() <= sign.left, "{field:?} {sign:?}");
    assert!(field.top <= sign.center().1 && sign.center().1 <= field.bottom());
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
