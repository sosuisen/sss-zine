use freya::prelude::*;
use freya_testing::prelude::*;
use tempfile::TempDir;

use super::background_image::is_disabled;
use super::format_dialog::{close_dialog, open_settings};
use super::format_spacing::{input, replace};
use super::leaving::label_areas;
use super::object_opacity::{
    Kind, LOWER, UPPER, assert_near_color, file_with, file_with_look, mix, opened, sheet_colors,
};
use super::object_panel::panel_area;
use super::saving::FakeDialog;
use super::selection::{click_item, show_caret};
use super::sheet_view::{Area, area_of, assert_near, toolbar_area};
use super::text::{items, labelled_areas};

const OPACITY: &str = "不透明度";
const TITLE: &str = "オブジェクト";
const DELETE: &str = "削除";
const THUMBNAIL: &str = "サムネイル";
const SAVE: &str = "保存";

fn opened_with(dir: &TempDir, kind: Kind, opacity: u32) -> TestingRunner {
    opened(
        dir,
        file_with(dir.path(), kind, opacity),
        &FakeDialog::default(),
    )
}

struct Line {
    text: String,
    area: Area,
}

fn item_lines(runner: &TestingRunner, index: usize) -> Vec<Line> {
    let item = items(runner)[index].area;
    let mut lines: Vec<Line> = runner.find_many(|node, element| {
        let label = Label::try_downcast(element)?;
        let area = area_of(&node);
        item.contains(area.center()).then(|| Line {
            text: label.text.to_string(),
            area,
        })
    });
    lines.sort_by(|a, b| a.area.top.total_cmp(&b.area.top));
    lines
}

pub(super) fn line_texts(runner: &TestingRunner, index: usize) -> Vec<String> {
    item_lines(runner, index)
        .into_iter()
        .map(|line| line.text)
        .collect()
}

fn inside(runner: &TestingRunner, label: &str, item: Area) -> Area {
    labelled_areas(runner, label)
        .into_iter()
        .find(|area| item.contains(area.center()))
        .unwrap_or_else(|| panic!("missing {label} in the item"))
}

fn assert_apart_vertically(upper: Area, lower: Area) {
    assert!(upper.bottom() <= lower.top, "{upper:?} {lower:?}");
}

// 不透明度の欄は、オブジェクトパネルの「オブジェクト」の行のすぐ下、最初の項目より上にある。欄の右には「%」がある。
#[test]
fn opacity_field_is_just_below_the_top_row_with_a_percent_sign_at_its_right() {
    let dir = TempDir::new().unwrap();
    let runner = opened_with(&dir, Kind::Image, 100);

    let field = input(&runner, OPACITY).area;

    let panel = panel_area(&runner);
    let title = label_areas(&runner, TITLE)[0];
    let first = items(&runner)[0].area;
    assert!(panel.contains(field.center()), "{field:?} {panel:?}");
    assert_apart_vertically(title, field);
    assert_apart_vertically(field, first);
    let percent = label_areas(&runner, "%")
        .into_iter()
        .find(|area| panel.contains(area.center()))
        .expect("missing the percent sign");
    assert!(field.right() <= percent.left, "{field:?} {percent:?}");
    assert!(field.top <= percent.center().1 && percent.center().1 <= field.bottom());
}

// 何も選択していないとき、不透明度の欄は空で、押せない。オブジェクトを選択すると、欄は押せるようになり、そのオブジェクトの不透明度を表示する。
#[test]
fn opacity_field_shows_the_opacity_of_the_selected_object() {
    let dir = TempDir::new().unwrap();
    let mut runner = opened_with(&dir, Kind::Image, 35);
    let unselected = input(&runner, OPACITY);
    assert!(unselected.is_disabled);
    assert_eq!(unselected.text, "");

    click_item(&mut runner, 0);
    let upper = input(&runner, OPACITY);
    click_item(&mut runner, 1);
    let lower = input(&runner, OPACITY);

    assert!(!upper.is_disabled);
    assert_eq!((upper.text.as_str(), lower.text.as_str()), ("35", "100"));
}

// 不透明度の欄に40を打つと、選択しているオブジェクトの不透明度が40%になる。台紙では下の色と混ざり、項目の1行目は「40% 通常」になる。
#[test]
fn typed_opacity_is_given_to_the_selected_object() {
    let dir = TempDir::new().unwrap();
    let mut runner = opened_with(&dir, Kind::Image, 100);
    click_item(&mut runner, 0);

    replace(&mut runner, OPACITY, "40");

    let (over_lower, _) = sheet_colors(&mut runner, 1.);
    assert_near_color(over_lower, mix(UPPER, LOWER, 0.4), "over the lower");
    assert_eq!(line_texts(&runner, 0)[0], "40% 通常");
    assert_eq!(line_texts(&runner, 1)[0], "100% 通常");
}

// 0から100までの整数でない入力は、オブジェクトに反映しない。
#[test]
fn opacity_out_of_the_range_is_not_given_to_the_object() {
    for typed in ["101", "-1", "abc", "1.5"] {
        let dir = TempDir::new().unwrap();
        let mut runner = opened_with(&dir, Kind::Image, 60);
        click_item(&mut runner, 0);

        replace(&mut runner, OPACITY, typed);

        assert_eq!(line_texts(&runner, 0)[0], "60% 通常", "{typed}");
    }
}

// テキストオブジェクトを選択して、不透明度の欄に打った文字は、テキストオブジェクトには入らない。
#[test]
fn typing_in_the_opacity_field_does_not_change_the_selected_text() {
    let dir = TempDir::new().unwrap();
    let mut runner = opened_with(&dir, Kind::Text, 100);
    click_item(&mut runner, 0);
    show_caret(&mut runner);

    replace(&mut runner, OPACITY, "40");

    assert_eq!(line_texts(&runner, 0), ["40% 通常", "HHHH"]);
}

// テキストオブジェクトを選択したまま、不透明度の欄に50と打つと、その場で、文字が下の色と半分ずつ混ざって描かれる。
#[test]
fn opacity_typed_for_the_selected_text_is_drawn_at_once() {
    let dir = TempDir::new().unwrap();
    let mut runner = opened_with(&dir, Kind::Text, 100);
    click_item(&mut runner, 0);

    replace(&mut runner, OPACITY, "50");

    let (over_lower, _) = sheet_colors(&mut runner, 1.);
    assert_near_color(over_lower, mix(UPPER, LOWER, 0.5), "over the lower");
}

// オブジェクトパネルの項目は2行である。1行目に不透明度と合成方法を、半角の空白で区切って出し、2行目に名前を出す。どの種類のオブジェクトも同じである。
#[test]
fn item_shows_the_opacity_and_the_blend_mode_above_its_name() {
    for (kind, name) in [
        (Kind::Image, "upper.png"),
        (Kind::Drawing, "shapes/sample"),
        (Kind::Text, "HHHH"),
    ] {
        let dir = TempDir::new().unwrap();
        let file = file_with_look(dir.path(), kind, r#""opacity": 35, "blend": "multiply""#);
        let runner = opened(&dir, file, &FakeDialog::default());

        assert_eq!(line_texts(&runner, 0), ["35% 乗算", name], "{kind:?}");
        assert_eq!(
            line_texts(&runner, 1),
            ["100% 通常", "lower.png"],
            "{kind:?}"
        );
    }
}

// 項目の1行目と2行目は、サムネイルの右に、上から順に、重ならずに並ぶ。「削除」のボタンは1行目の右の端にあり、2行目とは重ならない。
#[test]
fn thumbnail_lines_and_delete_button_of_an_item_do_not_overlap() {
    let dir = TempDir::new().unwrap();
    let runner = opened_with(&dir, Kind::Image, 35);
    let item = items(&runner)[1].area;

    let [opacity, name] = &item_lines(&runner, 1)[..] else {
        panic!("two lines");
    };

    let thumbnail = inside(&runner, THUMBNAIL, item);
    let delete = inside(&runner, DELETE, item);
    for line in [&opacity.area, &name.area] {
        assert!(thumbnail.right() <= line.left, "{thumbnail:?} {line:?}");
    }
    assert_apart_vertically(opacity.area, name.area);
    assert_apart_vertically(delete, name.area);
    let middle = delete.center().1;
    assert!(
        opacity.area.top <= middle && middle <= opacity.area.bottom(),
        "{delete:?} {opacity:?}",
        opacity = opacity.area
    );
    assert!(
        opacity.area.right() <= delete.left,
        "{opacity:?} {delete:?}",
        opacity = opacity.area
    );
    assert_near(item.right() - delete.right(), 8.);
}

// 開いた直後の台紙で、不透明度の欄から不透明度を変えると、保存していない変更になり、「保存」を押せるようになる。
#[test]
fn changed_opacity_makes_the_save_button_pressable() {
    let dir = TempDir::new().unwrap();
    let mut runner = opened_with(&dir, Kind::Image, 100);
    click_item(&mut runner, 0);
    assert!(is_disabled(&runner, SAVE));

    replace(&mut runner, OPACITY, "40");

    assert!(!is_disabled(&runner, SAVE));
}

// 不透明度の欄でEnterを押すと、欄からフォーカスが外れる。そのあと打った数字は、欄に入らない。
#[test]
fn enter_leaves_the_opacity_field() {
    let dir = TempDir::new().unwrap();
    let mut runner = opened_with(&dir, Kind::Image, 100);
    click_item(&mut runner, 0);
    replace(&mut runner, OPACITY, "4");

    runner.press_key(Key::Named(NamedKey::Enter));
    runner.sync_and_update();
    runner.write_text("0");
    runner.sync_and_update();

    assert_eq!(input(&runner, OPACITY).text, "4");
    assert_eq!(line_texts(&runner, 0)[0], "4% 通常");
}

// オブジェクトパネルの文字は13pxで、パネルの外の16pxの文字（台紙の設定のダイアログの「px」）の16分の13の高さである。「オブジェクト」、「%」、台紙の幅と高さ、倍率のどれも同じである。書式のダイアログの文字は12pxなので、閉じて確かめる。
#[test]
fn text_of_the_object_panel_is_thirteen_px() {
    let dir = TempDir::new().unwrap();
    let mut runner = opened_with(&dir, Kind::Text, 100);
    click_item(&mut runner, 0);
    close_dialog(&mut runner);
    open_settings(&mut runner);
    let panel = panel_area(&runner);
    let toolbar = toolbar_area(&runner);
    let outside = label_areas(&runner, "px")
        .into_iter()
        .find(|area| !panel.contains(area.center()) && !toolbar.contains(area.center()))
        .expect("missing a label outside the panel");

    for text in [
        // "台紙", "－" and "＋" are left out. Their glyphs may come from another font, whose line height differs by the OS.
        TITLE, "%", "W:", "H:", "600px", "400px", "100%",
    ] {
        let inside: Vec<Area> = label_areas(&runner, text)
            .into_iter()
            .filter(|area| panel.contains(area.center()))
            .collect();
        assert!(!inside.is_empty(), "{text}");
        for area in inside {
            assert!(
                (area.height - outside.height * 13. / 16.).abs() <= 1.5,
                "{text}: {area:?} {outside:?}"
            );
        }
    }
}

// 項目の1行目（不透明度と合成方法）の文字は10pxで、2行目（名前）の13pxの文字の13分の10の高さである。
#[test]
fn look_line_of_an_item_is_ten_px() {
    let dir = TempDir::new().unwrap();
    let runner = opened_with(&dir, Kind::Image, 35);

    let [look, name] = &item_lines(&runner, 1)[..] else {
        panic!("two lines");
    };

    assert_eq!(look.text, "100% 通常");
    assert!(
        (look.area.height - name.area.height * 10. / 13.).abs() <= 1.,
        "{:?} {:?}",
        look.area,
        name.area
    );
    assert!(look.area.height < name.area.height - 2.);
}
