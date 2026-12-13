use std::time::Duration;

use freya::prelude::*;
use freya_testing::prelude::*;
use tempfile::TempDir;

use super::selection::frame_areas;
use super::sheet_view::{
    Area, area_of, assert_near, drop_files, label_area, plain_png, png, sheet_area, show_sheet,
    wait_for_color,
};

const ADD_TEXT: &str = "テキストを追加";
const NEW_TEXT: &str = "テキスト";
const TEXT_OBJECT: &str = "テキストのオブジェクト";
const PANEL: &str = "オブジェクトパネル";
const EMPTY: &str = "オブジェクトはありません";
const RED: [u8; 3] = [255, 0, 0];

pub(super) struct Item {
    pub(super) name: String,
    pub(super) area: Area,
    pub(super) is_selected: bool,
}

pub(super) fn labelled_areas(runner: &TestingRunner, label: &str) -> Vec<Area> {
    runner.find_many(|node, element| {
        (element.accessibility().builder.label() == Some(label)).then(|| area_of(&node))
    })
}

pub(super) fn items(runner: &TestingRunner) -> Vec<Item> {
    runner.find_many(|node, element| {
        let accessibility = element.accessibility();
        (accessibility.builder.role() == AccessibilityRole::ListItem).then(|| Item {
            name: accessibility.builder.label().unwrap_or_default().to_owned(),
            area: area_of(&node),
            is_selected: accessibility.builder.is_selected() == Some(true),
        })
    })
}

pub(super) fn click(runner: &mut TestingRunner, at: (f32, f32)) {
    runner.click_cursor((f64::from(at.0), f64::from(at.1)));
    runner.poll(Duration::from_millis(10), Duration::from_millis(300));
}

pub(super) fn press_add_text(runner: &mut TestingRunner) {
    let button = label_area(runner, |text| text == ADD_TEXT).expect("missing the add button");
    click(runner, button.center());
}

pub(super) fn add_sample_text(runner: &mut TestingRunner) {
    press_add_text(runner);
    runner.write_text(NEW_TEXT);
    runner.sync_and_update();
}

pub(super) fn text_areas(runner: &TestingRunner) -> Vec<Area> {
    labelled_areas(runner, TEXT_OBJECT)
}

// オブジェクトパネルの上端に、「テキストを追加」のボタンがある。オブジェクトがないときも、ある。
#[test]
fn add_text_button_is_at_the_top_of_the_object_panel() {
    let dir = TempDir::new().unwrap();
    let runner = show_sheet(dir.path(), (1024., 768.), (600, 400));

    let panel = labelled_areas(&runner, PANEL)[0];
    let button = label_area(&runner, |text| text == ADD_TEXT).expect("missing the add button");
    let message = label_area(&runner, |text| text == EMPTY).expect("missing the message");

    assert!(button.left >= panel.left && button.right() <= panel.right());
    assert!(button.top >= panel.top);
    assert!(button.bottom() <= message.top);
}

// ボタンを押して文字を打つと、文字が、台紙の中央の枠の左上から、幅400pxで表示される。文字の高さは、1行の高さである。
#[test]
fn pressing_the_add_text_button_shows_a_text_at_the_center_of_the_sheet() {
    let dir = TempDir::new().unwrap();
    let mut runner = show_sheet(dir.path(), (1024., 768.), (600, 400));
    assert!(text_areas(&runner).is_empty());

    add_sample_text(&mut runner);

    let sheet = sheet_area(&runner);
    let texts = text_areas(&runner);
    assert_eq!(texts.len(), 1);
    assert_near(texts[0].left, sheet.left + 100.);
    assert_near(texts[0].top, sheet.top + 150.);
    assert_near(texts[0].width, 400.);
    assert!(
        (32. ..64.).contains(&texts[0].height),
        "{} is not the height of one line",
        texts[0].height
    );
}

// 縮めて表示された台紙では、テキストの幅も文字も、台紙と同じ倍率で縮む。
#[test]
fn text_on_a_shrunk_sheet_is_shrunk_at_the_same_scale() {
    let dir = TempDir::new().unwrap();
    let mut full = show_sheet(dir.path(), (1024., 768.), (600, 400));
    add_sample_text(&mut full);
    let full_height = text_areas(&full)[0].height;

    let mut runner = show_sheet(dir.path(), (1024., 768.), (2400, 1600));
    add_sample_text(&mut runner);

    let sheet = sheet_area(&runner);
    let scale = sheet.width / 2400.;
    assert!(scale < 0.5);
    let text = text_areas(&runner)[0];
    assert_near(text.left, sheet.left + 1000. * scale);
    assert_near(text.top, sheet.top + 750. * scale);
    assert_near(text.width, 400. * scale);
    let height = text.height;
    assert!(
        (height - full_height * scale).abs() <= 2.,
        "{height} is not near {}",
        full_height * scale
    );
}

// 足したテキストは、パネルの一番上の項目になり、選択された表示になる。項目には、テキストの文字が出る。
#[test]
fn added_text_is_listed_at_the_top_of_the_panel_as_selected() {
    let dir = TempDir::new().unwrap();
    let mut runner = show_sheet(dir.path(), (1024., 768.), (600, 400));
    let file = png(dir.path(), "sample.png", 100, 60);
    let center = sheet_area(&runner).center();
    drop_files(&mut runner, &[file], center);

    add_sample_text(&mut runner);

    let items = items(&runner);
    assert_eq!(items.len(), 2);
    assert_eq!(items[0].name, NEW_TEXT);
    assert_eq!(items[1].name, "sample.png");
    let characters = label_area(&runner, |text| text == NEW_TEXT).expect("missing the characters");
    assert!(characters.top >= items[0].area.top && characters.bottom() <= items[0].area.bottom());
    assert!(items[0].area.bottom() <= items[1].area.top + 1.);
    assert!(items[0].is_selected);
    assert!(!items[1].is_selected);
    assert!(label_area(&runner, |text| text == EMPTY).is_none());
}

// 足したテキストに、選択の枠が付く。枠は、幅400px、高さ100pxで、文字の高さには合わせない。
#[test]
fn selection_frame_surrounds_the_added_text() {
    let dir = TempDir::new().unwrap();
    let mut runner = show_sheet(dir.path(), (1024., 768.), (600, 400));

    add_sample_text(&mut runner);

    let text = text_areas(&runner)[0];
    let frames = frame_areas(&runner);
    assert_eq!(frames.len(), 1);
    assert_near(frames[0].left, text.left);
    assert_near(frames[0].top, text.top);
    assert_near(frames[0].width, 400.);
    assert_near(frames[0].height, 100.);
    assert!(text.height < 100.);
}

// パネルで画像の項目をクリックし、次にテキストの項目をクリックすると、選択はテキストに戻る。
#[test]
fn clicking_the_text_item_selects_the_text() {
    let dir = TempDir::new().unwrap();
    let mut runner = show_sheet(dir.path(), (1024., 768.), (600, 400));
    let file = png(dir.path(), "sample.png", 100, 60);
    let center = sheet_area(&runner).center();
    drop_files(&mut runner, &[file], center);
    add_sample_text(&mut runner);

    let image_item = items(&runner)[1].area.center();
    click(&mut runner, image_item);
    assert!(items(&runner)[1].is_selected);

    let text_item = items(&runner)[0].area.center();
    click(&mut runner, text_item);

    assert!(items(&runner)[0].is_selected);
    assert!(!items(&runner)[1].is_selected);
    let text = text_areas(&runner)[0];
    assert_near(frame_areas(&runner)[0].width, text.width);
}

fn handle_areas(runner: &TestingRunner) -> Vec<Area> {
    [
        "上のハンドル",
        "左上のハンドル",
        "右上のハンドル",
        "左のハンドル",
    ]
    .into_iter()
    .flat_map(|name| labelled_areas(runner, name))
    .collect()
}

fn is_on(areas: &[Area], at: (f32, f32)) -> bool {
    areas.iter().any(|area| {
        (area.left - 1. ..=area.right() + 1.).contains(&at.0)
            && (area.top - 1. ..=area.bottom() + 1.).contains(&at.1)
    })
}

// テキストの上にドロップした画像は、テキストの文字を隠す。文字のあった所は、選択された画像のハンドルの下のほかは、すべて画像の色になる。
#[test]
fn image_dropped_over_a_text_hides_the_characters() {
    let dir = TempDir::new().unwrap();
    let mut runner = show_sheet(dir.path(), (1024., 768.), (600, 400));
    add_sample_text(&mut runner);
    let text = text_areas(&runner)[0];
    let file = plain_png(dir.path(), "sample.png", 200, RED);

    drop_files(&mut runner, &[file], (text.left + 100., text.top + 100.));
    wait_for_color(&mut runner, (text.left + 190., text.top + 190.), RED);

    let picture = image::load_from_memory(runner.render().as_bytes())
        .unwrap()
        .to_rgb8();
    let handles = handle_areas(&runner);
    let right = (text.left + 198.) as u32;
    let bottom = text.bottom() as u32;
    for y in (text.top as u32 + 1)..bottom {
        for x in (text.left as u32 + 1)..right {
            if is_on(&handles, (x as f32, y as f32)) {
                continue;
            }
            assert_eq!(picture.get_pixel(x, y).0, RED, "at ({x}, {y})");
        }
    }
}

// 枠の中の、文字のない所をつかんでドラッグしても、テキストは動く。
#[test]
fn text_dragged_by_the_empty_part_of_its_frame_moves() {
    let dir = TempDir::new().unwrap();
    let mut runner = show_sheet(dir.path(), (1024., 768.), (600, 400));
    add_sample_text(&mut runner);
    let before = text_areas(&runner)[0];
    assert!(before.height < 80.);
    let from = (before.left + 380., before.top + 90.);
    let to = (f64::from(from.0 + 25.), f64::from(from.1 + 15.));

    runner.press_cursor((f64::from(from.0), f64::from(from.1)));
    runner.move_cursor(to);
    runner.sync_and_update();
    runner.release_cursor(to);
    runner.sync_and_update();

    let after = text_areas(&runner)[0];
    assert_near(after.left, before.left + 25.);
    assert_near(after.top, before.top + 15.);
}

// 選択されているテキストの文字の上をつかんでドラッグすると、テキストは、カーソルが動いた分だけ動く。
#[test]
fn dragged_text_moves_by_the_movement_of_the_cursor() {
    let dir = TempDir::new().unwrap();
    let mut runner = show_sheet(dir.path(), (1024., 768.), (600, 400));
    add_sample_text(&mut runner);
    let before = text_areas(&runner)[0];
    let from = (before.left + 20., before.top + before.height / 2.);
    let to = (f64::from(from.0 + 40.), f64::from(from.1 - 30.));

    runner.press_cursor((f64::from(from.0), f64::from(from.1)));
    runner.move_cursor(to);
    runner.sync_and_update();
    runner.release_cursor(to);
    runner.sync_and_update();

    let after = text_areas(&runner)[0];
    assert_near(after.left, before.left + 40.);
    assert_near(after.top, before.top - 30.);
}
