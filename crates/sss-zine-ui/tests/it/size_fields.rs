use freya::prelude::*;
use freya_testing::prelude::*;
use tempfile::TempDir;

use super::format_dialog::press_choice;
use super::format_spacing::{input, replace};
use super::language::{in_each_language, tr};
use super::leaving::label_areas;
use super::object_opacity::{KINDS, Kind, file_with_look, opened};
use super::object_panel::panel_area;
use super::saving::FakeDialog;
use super::selection::click_item;
use super::sheet_view::{Area, label_area, toolbar_area};
use super::text::labelled_areas;
use super::waiting::settle;

pub(super) const ROW_HEIGHT: f32 = 20.;

pub(super) fn width_name() -> &'static str {
    tr("幅", "Width")
}

pub(super) fn height_name() -> &'static str {
    tr("高さ", "Height")
}

fn angle_name() -> &'static str {
    tr("角度", "Angle")
}

pub(super) fn opened_with(dir: &TempDir, kind: Kind) -> TestingRunner {
    let file = file_with_look(dir.path(), kind, r#""rotation": 0"#);
    opened(dir, file, &FakeDialog::default())
}

pub(super) fn sizes(runner: &TestingRunner) -> (String, String) {
    (
        input(runner, width_name()).text,
        input(runner, height_name()).text,
    )
}

pub(super) fn type_and_leave(runner: &mut TestingRunner, name: &str, text: &str) {
    replace(runner, name, text);
    runner.press_key(Key::Named(NamedKey::Enter));
    settle(runner);
}

pub(super) fn toolbar_label(runner: &TestingRunner, text: &str) -> Area {
    let toolbar = toolbar_area(runner);
    label_areas(runner, text)
        .into_iter()
        .find(|area| toolbar.contains(area.center()))
        .unwrap_or_else(|| panic!("missing the label in the toolbar: {text}"))
}

pub(super) fn is_inside(outer: Area, inner: Area) -> bool {
    outer.left <= inner.left
        && inner.right() <= outer.right()
        && outer.top <= inner.top
        && inner.bottom() <= outer.bottom()
}

// 何も選択していないとき、幅と高さの欄は空で、押せない。オブジェクトを選択すると、欄はそのオブジェクトの幅と高さを表示する。画像、描画オブジェクト、テキストオブジェクトのどれも同じである。
#[test]
fn size_fields_show_the_size_of_the_selected_object() {
    for kind in KINDS {
        let dir = TempDir::new().unwrap();
        let mut runner = opened_with(&dir, kind);
        for name in [width_name(), height_name()] {
            let field = input(&runner, name);
            assert!(field.is_disabled, "{kind:?} {name}");
            assert_eq!(field.text, "", "{kind:?} {name}");
        }

        click_item(&mut runner, 0);

        assert!(!input(&runner, width_name()).is_disabled, "{kind:?}");
        assert_eq!(sizes(&runner), ("300".into(), "120".into()), "{kind:?}");
    }
}

// 縦横比固定がオフのとき、幅と高さの欄に打った数は、Enterで欄を離れると、選択しているオブジェクトの幅と高さになる。ほかのオブジェクトを選択して戻っても、欄はその大きさを表示する。
#[test]
fn typed_width_and_height_resize_the_object_when_the_field_is_left() {
    for kind in KINDS {
        let dir = TempDir::new().unwrap();
        let mut runner = opened_with(&dir, kind);
        click_item(&mut runner, 0);
        if !matches!(kind, Kind::Text) {
            press_choice(&mut runner, tr("縦横比固定", "Keep ratio"));
        }

        type_and_leave(&mut runner, width_name(), "200");
        type_and_leave(&mut runner, height_name(), "80.5");
        click_item(&mut runner, 1);
        let lower = sizes(&runner);
        click_item(&mut runner, 0);

        assert_ne!(lower, ("200".into(), "80.5".into()), "{kind:?}");
        assert_eq!(sizes(&runner), ("200".into(), "80.5".into()), "{kind:?}");
    }
}

// 数でない文字、0以下の数、空の欄は、オブジェクトに反映しない。欄を離れると、欄はオブジェクトの今の幅に戻る。
#[test]
fn text_that_is_not_a_size_is_not_given_to_the_object() {
    for typed in ["abc", "-5", "0", ""] {
        let dir = TempDir::new().unwrap();
        let mut runner = opened_with(&dir, Kind::Image);
        click_item(&mut runner, 0);

        type_and_leave(&mut runner, width_name(), typed);

        assert_eq!(sizes(&runner), ("300".into(), "120".into()), "{typed}");
    }
}

// ツールバーでは、「図形を追加」の右に仕切りがあり、その右に大きさの欄が2段で並ぶ。上の段は「W:」、幅の欄、「px」、回転のラベル、角度の欄、「°」で、下の段は「H:」、高さの欄である。どれもツールバーに収まり、ラベルは折り返さない。日本語と英語で確かめる。
#[test]
fn size_block_sits_right_of_a_divider_after_the_shape_menu_in_two_rows() {
    in_each_language(check_the_size_block);
}

fn check_the_size_block() {
    let dir = TempDir::new().unwrap();
    let mut runner = opened_with(&dir, Kind::Image);
    click_item(&mut runner, 0);

    let toolbar = toolbar_area(&runner);
    let add_shape = label_area(&runner, |text| text == tr("図形を追加", "Add a shape"))
        .expect("missing the add shape button");
    let divider = labelled_areas(&runner, tr("仕切り", "Divider"))[1];
    let width = input(&runner, width_name()).area;
    let height = input(&runner, height_name()).area;
    let angle = input(&runner, angle_name()).area;
    let w = toolbar_label(&runner, "W:");
    let h = toolbar_label(&runner, "H:");
    let turn = toolbar_label(&runner, tr("回転:", "Rotate:"));
    let degree = toolbar_label(&runner, "°");
    let first_row = [w, width, turn, angle, degree];
    let second_row = [h, height];
    assert!(
        add_shape.right() <= divider.left,
        "{add_shape:?} {divider:?}"
    );
    assert!(divider.right() <= w.left, "{divider:?} {w:?}");
    for pair in first_row.windows(2).chain(second_row.windows(2)) {
        assert!(pair[0].right() <= pair[1].left, "{pair:?}");
    }
    for area in first_row.into_iter().chain(second_row) {
        assert!(is_inside(toolbar, area), "{toolbar:?} {area:?}");
        assert!(area.height <= ROW_HEIGHT, "{area:?}");
    }
    for area in first_row {
        assert!(area.bottom() <= height.top + 1., "{area:?} {height:?}");
    }
}

// 幅の欄と高さの欄の左の端は、そろっている。日本語と英語で確かめる。
#[test]
fn width_and_height_fields_start_at_the_same_x() {
    in_each_language(|| {
        let dir = TempDir::new().unwrap();
        let mut runner = opened_with(&dir, Kind::Image);
        click_item(&mut runner, 0);

        let width = input(&runner, width_name()).area;
        let height = input(&runner, height_name()).area;

        assert_eq!(width.left, height.left, "{width:?} {height:?}");
    });
}

// 幅の欄に打ったあと、Enterを押さずに別のオブジェクトを選択しても、打った値はどちらのオブジェクトにも入らない。
#[test]
fn typed_width_is_not_given_to_another_object_selected_before_confirming() {
    let dir = TempDir::new().unwrap();
    let mut runner = opened_with(&dir, Kind::Image);
    click_item(&mut runner, 0);

    replace(&mut runner, width_name(), "50");
    click_item(&mut runner, 1);
    settle(&mut runner);
    let lower = sizes(&runner);
    click_item(&mut runner, 0);

    assert_eq!(lower, ("200".into(), "250".into()));
    assert_eq!(sizes(&runner), ("300".into(), "120".into()));
}

// 幅と高さの欄でEscを押すと、打った値は取り消され、欄はオブジェクトの今の大きさに戻る。
#[test]
fn escape_cancels_the_typed_size() {
    for name in [width_name(), height_name()] {
        let dir = TempDir::new().unwrap();
        let mut runner = opened_with(&dir, Kind::Image);
        click_item(&mut runner, 0);

        replace(&mut runner, name, "50");
        runner.press_key(Key::Named(NamedKey::Escape));
        settle(&mut runner);
        let shown = sizes(&runner);
        click_item(&mut runner, 1);
        click_item(&mut runner, 0);

        assert_eq!(shown, ("300".into(), "120".into()), "{name}");
        assert_eq!(sizes(&runner), ("300".into(), "120".into()), "{name}");
    }
}

// 角度の欄は、ツールバーにあり、オブジェクトパネルにはない。
#[test]
fn angle_field_is_in_the_toolbar_and_not_in_the_object_panel() {
    let dir = TempDir::new().unwrap();
    let runner = opened_with(&dir, Kind::Image);

    let angle = input(&runner, angle_name()).area;

    assert!(is_inside(toolbar_area(&runner), angle), "{angle:?}");
    assert!(!panel_area(&runner).contains(angle.center()), "{angle:?}");
}
