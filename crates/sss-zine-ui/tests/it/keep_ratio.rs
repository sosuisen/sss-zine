use std::fs;

use freya::prelude::*;
use freya_testing::prelude::*;
use tempfile::TempDir;

use super::drawing_resizing::show_drawing_of_a_missing_plugin;
use super::format_dialog::{choice, press_choice, settings_text};
use super::format_spacing::input;
use super::language::{in_each_language, tr};
use super::object_opacity::{KINDS, Kind};
use super::resizing::{assert_changed, drag_handle, show_image, show_image_off_center};
use super::selection::{click_item, frame_areas};
use super::sheet_view::{
    Area, area_of, cancelled_dialogs, label_area, send_shift, show_sheet, start_new_sheet,
    toolbar_area,
};
use super::size_fields::{
    ROW_HEIGHT, height_name, is_inside, opened_with, sizes, toolbar_label, type_and_leave,
    width_name,
};
use super::text::{add_sample_text_without_its_dialog, click};
use super::text_color::{pixels_in, screen};

const CORNER: &str = "右下のハンドル";

fn keep_ratio_name() -> &'static str {
    tr("縦横比固定", "Keep ratio")
}

fn is_on(runner: &TestingRunner) -> bool {
    choice(runner, keep_ratio_name())
        .expect("missing the keep ratio check box")
        .is_selected
}

fn is_enabled(runner: &TestingRunner) -> bool {
    !choice(runner, keep_ratio_name())
        .expect("missing the keep ratio check box")
        .is_disabled
}

fn press_keep_ratio(runner: &mut TestingRunner) {
    press_choice(runner, keep_ratio_name());
}

fn lightest_of_the_name(runner: &mut TestingRunner) -> u32 {
    let name = toolbar_label(runner, keep_ratio_name());
    pixels_in(&screen(runner), name)
        .into_iter()
        .filter_map(|pixel| pixel.0[..3].iter().copied().min())
        .max()
        .map(u32::from)
        .expect("an empty label")
}

fn svg_areas_inside(runner: &TestingRunner, outer: Area) -> Vec<Area> {
    runner
        .find_many(|node, element| {
            (element.accessibility().builder.role() == AccessibilityRole::SvgRoot)
                .then(|| area_of(&node))
        })
        .into_iter()
        .filter(|area| is_inside(outer, *area))
        .collect()
}

// ツールバーの下の段では、「H:」、高さの欄、「px」の右に、「縦横比固定」のチェックボックスがある。ツールバーに収まり、上の段より下にあり、折り返さない。日本語と英語で確かめる。
#[test]
fn keep_ratio_check_box_sits_right_of_the_height_in_the_second_row() {
    in_each_language(|| {
        let dir = TempDir::new().unwrap();
        let mut runner = opened_with(&dir, Kind::Image);
        click_item(&mut runner, 0);

        let toolbar = toolbar_area(&runner);
        let width = input(&runner, width_name()).area;
        let height = input(&runner, height_name()).area;
        let unit = toolbar_label(&runner, "px");
        let check_box = choice(&runner, keep_ratio_name())
            .expect("missing the check box")
            .area;
        let text = toolbar_label(&runner, keep_ratio_name());

        assert!(height.right() <= check_box.left, "{height:?} {check_box:?}");
        assert!(unit.right() <= check_box.left, "{unit:?} {check_box:?}");
        assert!(
            width.bottom() <= check_box.top + 1.,
            "{width:?} {check_box:?}"
        );
        assert!(is_inside(toolbar, check_box), "{toolbar:?} {check_box:?}");
        assert!(check_box.height <= ROW_HEIGHT, "{check_box:?}");
        assert!(text.height <= ROW_HEIGHT, "{text:?}");
    });
}

// 縦横比固定のチェックボックスは、文字の左に四角い枠があり、オンのときだけ、枠の中にチェックの印が出る。日本語でも英語でも同じである。
#[test]
fn keep_ratio_is_a_box_before_its_text_with_a_mark_only_when_on() {
    in_each_language(|| {
        let dir = TempDir::new().unwrap();
        let mut runner = opened_with(&dir, Kind::Image);
        click_item(&mut runner, 0);
        let control = choice(&runner, keep_ratio_name())
            .expect("missing the check box")
            .area;
        let text = toolbar_label(&runner, keep_ratio_name());
        let boxes: Vec<Area> = runner
            .find_many(|node, element| Rect::try_downcast(element).map(|_| area_of(&node)))
            .into_iter()
            .filter(|area| {
                is_inside(control, *area)
                    && area.width == area.height
                    && area.width >= 8.
                    && area.right() <= text.left
            })
            .collect();
        assert_eq!(boxes.len(), 1, "{boxes:?}");
        assert_eq!(svg_areas_inside(&runner, boxes[0]).len(), 1);

        press_keep_ratio(&mut runner);

        assert!(svg_areas_inside(&runner, boxes[0]).is_empty());
    });
}

// 縦横比固定は、起動したときオンである。押すたびに切り替わり、設定のファイルにその値が書かれる。
#[test]
fn keep_ratio_is_on_at_first_and_each_press_is_written_to_the_settings() {
    let dir = TempDir::new().unwrap();
    let mut runner = show_image(&dir);
    assert!(is_on(&runner));

    press_keep_ratio(&mut runner);
    let settings = settings_text(&dir);
    assert!(!is_on(&runner));
    assert!(settings.contains(r#""keeps_ratio": false"#), "{settings}");

    press_keep_ratio(&mut runner);
    let settings = settings_text(&dir);
    assert!(is_on(&runner));
    assert!(settings.contains(r#""keeps_ratio": true"#), "{settings}");
}

// 設定のファイルで縦横比固定がオフなら、起動したときからオフである。
#[test]
fn keep_ratio_turned_off_in_the_settings_file_is_off_after_the_launch() {
    let dir = TempDir::new().unwrap();
    fs::write(
        dir.path().join("settings.json"),
        r#"{"sheet_width": 600, "sheet_height": 400, "keeps_ratio": false}"#,
    )
    .unwrap();

    let mut runner = start_new_sheet(dir.path(), (1024., 768.), 1., cancelled_dialogs());
    let create = label_area(&runner, |text| text == "作成").expect("missing the create button");
    click(&mut runner, create.center());

    assert!(!is_on(&runner));
}

// 縦横比固定は、画像か描画オブジェクトを選択しているときだけ押せる。何も選択していないときと、テキストオブジェクトのときは押せない。
#[test]
fn keep_ratio_is_enabled_only_for_an_image_or_a_drawing() {
    for kind in KINDS {
        let dir = TempDir::new().unwrap();
        let mut runner = opened_with(&dir, kind);
        assert!(!is_enabled(&runner), "{kind:?}");

        click_item(&mut runner, 0);

        assert_eq!(is_enabled(&runner), !matches!(kind, Kind::Text), "{kind:?}");
    }
}

// 縦横比固定の名前の文字は、押せない間は、押せるときより暗い色で描かれる。画像を開いて何も選択していないときと、その画像を選択したときの、画面の色を比べる。
#[test]
fn name_of_keep_ratio_is_dimmer_while_it_cannot_be_pressed() {
    let dir = TempDir::new().unwrap();
    let mut runner = opened_with(&dir, Kind::Image);
    assert!(!is_enabled(&runner));
    let disabled = lightest_of_the_name(&mut runner);

    click_item(&mut runner, 0);

    assert!(is_enabled(&runner));
    let enabled = lightest_of_the_name(&mut runner);
    assert!(disabled + 60 < enabled, "{disabled} {enabled}");
}

// 縦横比固定がオンのとき、Shiftを押しながら画像の角のハンドルを引くと、比を保たない。100px×100pxの画像の右下のハンドルを、右へ40px、下へ10px動かすと、140px×110pxになる。
#[test]
fn shift_frees_the_corner_handle_while_keep_ratio_is_on() {
    let dir = TempDir::new().unwrap();
    let mut runner = show_image(&dir);
    let before = frame_areas(&runner)[0];

    send_shift(&mut runner, KeyboardEventName::KeyDown, Modifiers::SHIFT);
    drag_handle(&mut runner, CORNER, (40., 10.));

    assert_changed(frame_areas(&runner)[0], before, (0., 0., 40., 10.), CORNER);
}

// 縦横比固定がオンのとき、Shiftを押しながら画像の辺のハンドルを引くと、比を保たず、その向きだけ伸び縮みする。台紙の中央から外れた100px×100pxの画像の右のハンドルを右へ30px、下へ20px動かすと130px×100pxに、下のハンドルを同じだけ動かすと100px×120pxになる。
#[test]
fn shift_frees_the_side_handle_while_keep_ratio_is_on() {
    let cases = [
        ("右のハンドル", (0., 0., 30., 0.)),
        ("下のハンドル", (0., 0., 0., 20.)),
    ];

    for (name, change) in cases {
        let dir = TempDir::new().unwrap();
        let mut runner = show_image_off_center(&dir);
        let before = frame_areas(&runner)[0];

        send_shift(&mut runner, KeyboardEventName::KeyDown, Modifiers::SHIFT);
        drag_handle(&mut runner, name, (30., 20.));

        assert_changed(frame_areas(&runner)[0], before, change, name);
    }
}

// 縦横比固定がオフのとき、画像の角のハンドルは、Shiftを押さないと比を保たず、Shiftを押している間は比を保つ。100px×100pxの画像を右へ40px、下へ10px動かすと140px×110pxになり、Shiftを押して右へ14px動かすと154px×121pxになる。
#[test]
fn shift_keeps_the_ratio_of_an_image_while_keep_ratio_is_off() {
    let dir = TempDir::new().unwrap();
    let mut runner = show_image(&dir);
    press_keep_ratio(&mut runner);
    let before = frame_areas(&runner)[0];

    drag_handle(&mut runner, CORNER, (40., 10.));
    let free = frame_areas(&runner)[0];
    assert_changed(free, before, (0., 0., 40., 10.), CORNER);

    send_shift(&mut runner, KeyboardEventName::KeyDown, Modifiers::SHIFT);
    drag_handle(&mut runner, CORNER, (14., 0.));
    assert_changed(frame_areas(&runner)[0], free, (0., 0., 14., 11.), CORNER);
}

// 縦横比固定がオフのとき、Shiftを押しながら画像の辺のハンドルを引くと、比を保ち、もう一方の向きは枠の中心の線の両側へ同じだけ伸びる。台紙の中央から外れた100px×100pxの画像の右のハンドルを右へ30px、下へ20px動かすと、上下に15pxずつ伸びて130px×130pxになる。
#[test]
fn shift_and_a_side_handle_keep_the_ratio_while_keep_ratio_is_off() {
    let dir = TempDir::new().unwrap();
    let mut runner = show_image_off_center(&dir);
    press_keep_ratio(&mut runner);
    let before = frame_areas(&runner)[0];

    send_shift(&mut runner, KeyboardEventName::KeyDown, Modifiers::SHIFT);
    drag_handle(&mut runner, "右のハンドル", (30., 20.));

    assert_changed(
        frame_areas(&runner)[0],
        before,
        (0., -15., 30., 30.),
        "右のハンドル",
    );
}

// 縦横比固定がオフのとき、描画オブジェクトの角のハンドルも、Shiftを押さないと比を保たず、Shiftを押している間は比を保つ。100px×60pxの枠を右へ40px、下へ10px動かすと140px×70pxになり、Shiftを押して右へ14px動かすと154px×77pxになる。
#[test]
fn shift_keeps_the_ratio_of_a_drawing_while_keep_ratio_is_off() {
    let dir = TempDir::new().unwrap();
    let mut runner = show_drawing_of_a_missing_plugin(&dir);
    press_keep_ratio(&mut runner);
    let before = frame_areas(&runner)[0];

    drag_handle(&mut runner, CORNER, (40., 10.));
    let free = frame_areas(&runner)[0];
    assert_changed(free, before, (0., 0., 40., 10.), CORNER);

    send_shift(&mut runner, KeyboardEventName::KeyDown, Modifiers::SHIFT);
    drag_handle(&mut runner, CORNER, (14., 0.));
    assert_changed(frame_areas(&runner)[0], free, (0., 0., 14., 7.), CORNER);
}

// 縦横比固定をオフにしても、テキストオブジェクトの角のハンドルは、Shiftを押していても押していなくても、比を保たない。
#[test]
fn text_corner_handle_never_keeps_the_ratio_while_keep_ratio_is_off() {
    let dir = TempDir::new().unwrap();
    let mut runner = show_image(&dir);
    press_keep_ratio(&mut runner);
    add_sample_text_without_its_dialog(&mut runner);

    let before = frame_areas(&runner)[0];
    drag_handle(&mut runner, CORNER, (40., 10.));
    let after = frame_areas(&runner)[0];
    assert_changed(after, before, (0., 0., 40., 10.), CORNER);

    send_shift(&mut runner, KeyboardEventName::KeyDown, Modifiers::SHIFT);
    drag_handle(&mut runner, CORNER, (40., 10.));
    assert_changed(frame_areas(&runner)[0], after, (0., 0., 40., 10.), CORNER);
}

// 縦横比固定がオンのとき、画像と描画オブジェクトの幅を打つと、高さが今の比で変わる。高さを打つと、幅が変わる。300px×120pxで幅を150にすると高さは60になり、高さを30にすると幅は75になる。
#[test]
fn typed_side_changes_the_other_side_by_the_ratio_while_keep_ratio_is_on() {
    for kind in [Kind::Image, Kind::Drawing] {
        let dir = TempDir::new().unwrap();
        let mut runner = opened_with(&dir, kind);
        click_item(&mut runner, 0);

        type_and_leave(&mut runner, width_name(), "150");
        assert_eq!(sizes(&runner), ("150".into(), "60".into()), "{kind:?}");

        type_and_leave(&mut runner, height_name(), "30");
        assert_eq!(sizes(&runner), ("75".into(), "30".into()), "{kind:?}");
    }
}

// 縦横比固定がオンでも、テキストオブジェクトの幅を打つと、高さは変わらない。
#[test]
fn typed_width_of_a_text_object_keeps_its_height() {
    let dir = TempDir::new().unwrap();
    let mut runner = opened_with(&dir, Kind::Text);
    click_item(&mut runner, 0);

    type_and_leave(&mut runner, width_name(), "150");

    assert_eq!(sizes(&runner), ("150".into(), "120".into()));
}

// オブジェクトのない台紙でも、縦横比固定はオンと表示され、押せない。
#[test]
fn keep_ratio_is_disabled_on_a_sheet_without_objects() {
    let dir = TempDir::new().unwrap();
    let runner = show_sheet(dir.path(), (1024., 768.), (600, 400));

    assert!(is_on(&runner));
    assert!(!is_enabled(&runner));
}

// 縦横比固定がオンのとき、打った大きさで短いほうの辺が10pxより小さくなるなら、短いほうの辺は10pxで止まり、長いほうの辺は比を保つ。300px×120pxで幅を10にしても、高さを5にしても、25px×10pxになる。
#[test]
fn typed_side_stops_the_short_side_at_10px_and_keeps_the_ratio() {
    for (name, typed) in [(width_name(), "10"), (height_name(), "5")] {
        let dir = TempDir::new().unwrap();
        let mut runner = opened_with(&dir, Kind::Image);
        click_item(&mut runner, 0);

        type_and_leave(&mut runner, name, typed);

        assert_eq!(sizes(&runner), ("25".into(), "10".into()), "{name}");
    }
}

// 縦横比固定がオフのとき、幅を打っても高さは変わらず、高さを打っても幅は変わらない。
#[test]
fn typed_side_keeps_the_other_side_while_keep_ratio_is_off() {
    for kind in [Kind::Image, Kind::Drawing] {
        let dir = TempDir::new().unwrap();
        let mut runner = opened_with(&dir, kind);
        click_item(&mut runner, 0);
        press_keep_ratio(&mut runner);

        type_and_leave(&mut runner, width_name(), "150");
        assert_eq!(sizes(&runner), ("150".into(), "120".into()), "{kind:?}");

        type_and_leave(&mut runner, height_name(), "30");
        assert_eq!(sizes(&runner), ("150".into(), "30".into()), "{kind:?}");
    }
}
