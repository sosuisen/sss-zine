use freya::prelude::*;
use freya_testing::prelude::*;
use tempfile::TempDir;

use super::language::tr;
use super::leaving::label_areas;
use super::sheet_view::{
    Area, area_of, assert_near, drop_files, image_areas, label_area, painted_color, png,
    scale_label, sheet_area, show_sheet, wait_for_color,
};
use super::text::press_add_text;

const PANEL: &str = "オブジェクトパネル";
const TOOLBAR: &str = "ツールバー";
const THUMBNAIL: &str = "サムネイル";
const EMPTY: &str = "オブジェクトはありません";

fn labelled_areas(runner: &TestingRunner, label: &str) -> Vec<Area> {
    runner.find_many(|node, element| {
        (element.accessibility().builder.label() == Some(label)).then(|| area_of(&node))
    })
}

pub(super) fn panel_area(runner: &TestingRunner) -> Area {
    labelled_areas(runner, tr(PANEL, "Object panel"))
        .into_iter()
        .next()
        .expect("missing the object panel")
}

fn items(runner: &TestingRunner) -> Vec<(String, Area)> {
    runner.find_many(|node, element| {
        let accessibility = element.accessibility();
        (accessibility.builder.role() == AccessibilityRole::ListItem).then(|| {
            (
                accessibility.builder.label().unwrap_or_default().to_owned(),
                area_of(&node),
            )
        })
    })
}

fn is_inside(inner: Area, outer: Area) -> bool {
    inner.left >= outer.left - 1.
        && inner.right() <= outer.right() + 1.
        && inner.top >= outer.top - 1.
        && inner.bottom() <= outer.bottom() + 1.
}

// オブジェクトパネルは、ウィンドウの右端に、メニューの行の下から下端まで表示される。幅は240pxである。
#[test]
fn object_panel_fills_the_right_edge_of_the_window_below_the_menu() {
    let dir = TempDir::new().unwrap();

    let runner = show_sheet(dir.path(), (1024., 768.), (600, 400));

    let panel = panel_area(&runner);
    assert_near(panel.width, 240.);
    assert_near(panel.right(), 1024.);
    let menu = label_area(&runner, |text| text == "ファイル").expect("missing the file menu");
    assert!(menu.bottom() <= panel.top, "{menu:?} {panel:?}");
    assert!(panel.top < 50., "{panel:?}");
    assert_near(panel.bottom(), 768.);
}

// 台紙は、パネルの左の領域に収まる倍率で表示される。3000px×500pxの台紙は、幅784pxの領域から余白を引いた752pxの幅になる。
#[test]
fn sheet_fits_the_area_left_of_the_object_panel() {
    let dir = TempDir::new().unwrap();

    let runner = show_sheet(dir.path(), (1024., 768.), (3000, 500));

    let sheet = sheet_area(&runner);
    let panel = panel_area(&runner);
    assert!(sheet.right() <= panel.left, "{sheet:?} {panel:?}");
    assert_near(sheet.width, 752.);
}

// ツールバーは、パネルの左にある。パネルの上には重ならない。
#[test]
fn toolbar_is_left_of_the_object_panel() {
    let dir = TempDir::new().unwrap();

    let runner = show_sheet(dir.path(), (300., 768.), (600, 400));

    let panel = panel_area(&runner);
    let toolbar = labelled_areas(&runner, TOOLBAR)[0];
    assert_near(toolbar.left, 0.);
    assert_near(toolbar.right(), panel.left);
}

// 「台紙」の行には、左から、「台紙」、設定のボタン、台紙の幅と高さが並ぶ。幅は上の段に「W:」と「3000px」、高さは下の段に「H:」と「1000px」で、2つの数の左の端はそろう。表示倍率は、その行の下にある。どれもツールバーの外にある。
#[test]
fn sheet_row_shows_the_width_and_the_height_in_two_lines() {
    let dir = TempDir::new().unwrap();

    let runner = show_sheet(dir.path(), (1024., 768.), (3000, 1000));

    let panel = panel_area(&runner);
    let toolbar = labelled_areas(&runner, TOOLBAR)[0];
    let area = |text: &str| {
        label_areas(&runner, text)
            .into_iter()
            .find(|area| !toolbar.contains(area.center()))
            .expect(text)
    };
    let row = area("台紙");
    let settings = labelled_areas(&runner, "設定")[0];
    let (w, width, h, height) = (area("W:"), area("3000px"), area("H:"), area("1000px"));
    let scale = scale_label(&runner).0;
    for part in [w, width, h, height, scale] {
        assert!(is_inside(part, panel), "{part:?} {panel:?}");
        assert!(!is_inside(part, toolbar), "{part:?} {toolbar:?}");
    }
    assert!(row.right() <= settings.left, "{row:?} {settings:?}");
    assert!(settings.right() <= w.left, "{settings:?} {w:?}");
    assert!(w.right() <= width.left && h.right() <= height.left);
    assert_near(width.left, height.left);
    assert!(w.bottom() <= h.top, "{w:?} {h:?}");
    assert_near(w.center().1, width.center().1);
    assert_near(h.center().1, height.center().1);
    assert!(
        row.top < h.bottom() && w.top < row.bottom(),
        "{row:?} {w:?} {h:?}"
    );
    assert!(h.bottom() <= scale.top, "{h:?} {scale:?}");
}

// 幅がいちばん大きい台紙（16384px×400px）でも、台紙の幅と高さの文字は、パネルの中に収まる。
#[test]
fn widest_sheet_keeps_its_width_and_height_in_the_panel() {
    let dir = TempDir::new().unwrap();

    let runner = show_sheet(dir.path(), (1024., 768.), (16384, 400));

    let panel = panel_area(&runner);
    let area = |text: &str| label_area(&runner, |label| label == text).expect(text);
    for part in [area("16384px"), area("400px")] {
        assert!(is_inside(part, panel), "{part:?} {panel:?}");
    }
}

// 項目が多くてパネルがスクロールするときも、「台紙」の行の下の表示倍率の行は、パネルの一番下にある。
#[test]
fn sheet_row_and_scale_stay_at_the_bottom_of_the_panel_while_the_items_scroll() {
    let dir = TempDir::new().unwrap();
    let mut runner = show_sheet(dir.path(), (1024., 768.), (600, 400));
    for _ in 0..20 {
        press_add_text(&mut runner);
    }

    let panel = panel_area(&runner);
    let row = label_area(&runner, |text| text == "台紙").expect("missing the sheet row");
    assert!(items(&runner).len() >= 20);
    let scale = scale_label(&runner).0;
    let fit = labelled_areas(&runner, "ウィンドウに合わせる")[0];
    assert!(row.bottom() <= fit.top, "{row:?} {fit:?}");
    assert_near(scale.center().1, fit.center().1);
    // The buttons of the row are 32px high, and 8px are free under them.
    assert_near(panel.bottom() - fit.center().1, 8. + 16.);
}

// オブジェクトがないとき、パネルに「オブジェクトはありません」と表示される。画像をドロップすると、消える。
#[test]
fn object_panel_says_so_while_the_sheet_has_no_object() {
    let dir = TempDir::new().unwrap();
    let mut runner = show_sheet(dir.path(), (1024., 768.), (600, 400));
    let file = png(dir.path(), "sample.png", 200, 100);

    let message = label_area(&runner, |text| text == EMPTY).expect("missing the message");
    assert!(is_inside(message, panel_area(&runner)));
    assert!(items(&runner).is_empty());

    let point = sheet_area(&runner).center();
    drop_files(&mut runner, &[file], point);

    assert!(label_area(&runner, |text| text == EMPTY).is_none());
}

// サムネイルには、その項目の画像が描かれる。赤の画像、緑の画像の順にドロップすると、上の項目のサムネイルは緑で、下の項目のサムネイルは赤である。
#[test]
fn thumbnail_shows_the_image_of_its_item() {
    const RED: [u8; 3] = [255, 0, 0];
    const GREEN: [u8; 3] = [0, 255, 0];
    let dir = TempDir::new().unwrap();
    let mut runner = show_sheet(dir.path(), (1024., 768.), (600, 400));
    let point = sheet_area(&runner).center();

    for (name, color) in [("sample1.png", RED), ("sample2.png", GREEN)] {
        let file = dir.path().join(name);
        image::RgbImage::from_pixel(280, 100, image::Rgb(color))
            .save(&file)
            .unwrap();
        drop_files(&mut runner, &[file], point);
    }

    let mut thumbnails = labelled_areas(&runner, THUMBNAIL);
    thumbnails.sort_by(|a, b| a.top.total_cmp(&b.top));
    assert_eq!(thumbnails.len(), 2);
    wait_for_color(&mut runner, thumbnails[0].center(), GREEN);
    wait_for_color(&mut runner, thumbnails[1].center(), RED);
    assert_eq!(painted_color(&mut runner, thumbnails[0].center()), GREEN);
}

fn dropped_thumbnail(width: u32, height: u32) -> (Area, Area, Area) {
    let dir = TempDir::new().unwrap();
    let mut runner = show_sheet(dir.path(), (1024., 768.), (600, 400));
    let file = png(dir.path(), "sample.png", width, height);
    let point = sheet_area(&runner).center();
    drop_files(&mut runner, &[file], point);
    let [thumbnail] = labelled_areas(&runner, THUMBNAIL)[..] else {
        panic!("one thumbnail");
    };
    let (_, item) = items(&runner).remove(0);
    let name = label_area(&runner, |text| text == "sample.png").expect("missing the name");
    (thumbnail, item, name)
}

// 画像の項目のサムネイルは、縦横の比を保ち、60px×60pxの枠いっぱいの大きさで描かれる。300×100の画像は60×20、100×300の画像は20×60になる。20×20の小さい画像は、60×60に引き延ばされる。
#[test]
fn thumbnail_fills_a_box_of_sixty_px_keeping_the_ratio() {
    for (width, height, expected) in [
        (300, 100, (60., 20.)),
        (100, 300, (20., 60.)),
        (20, 20, (60., 60.)),
    ] {
        let (thumbnail, _, _) = dropped_thumbnail(width, height);

        assert_near(thumbnail.width, expected.0);
        assert_near(thumbnail.height, expected.1);
    }
}

// サムネイルは、項目の左の60px×60pxの枠の中央にある。横長の画像と縦長の画像で、サムネイルの中心は、項目の中で同じ所にある。名前は、その枠の右にある。
#[test]
fn thumbnail_is_centred_in_a_box_left_of_the_name() {
    let (wide, wide_item, wide_name) = dropped_thumbnail(300, 100);
    let (tall, tall_item, _) = dropped_thumbnail(100, 300);

    let place = |area: Area, item: Area| {
        let (x, y) = area.center();
        (x - item.left, y - item.top)
    };
    let (wide_x, wide_y) = place(wide, wide_item);
    let (tall_x, tall_y) = place(tall, tall_item);
    assert_near(wide_x, tall_x);
    assert_near(wide_y, tall_y);
    assert!(
        wide.center().0 + 30. <= wide_name.left,
        "{wide:?} {wide_name:?}"
    );
}

// 画像をドロップすると、パネルに項目が1つ増える。項目には、サムネイルと、その右にファイル名が表示される。
#[test]
fn dropped_image_is_listed_with_its_thumbnail_and_file_name() {
    let dir = TempDir::new().unwrap();
    let mut runner = show_sheet(dir.path(), (1024., 768.), (600, 400));
    let file = png(dir.path(), "sample.png", 200, 100);

    let point = sheet_area(&runner).center();
    drop_files(&mut runner, &[file], point);

    let panel = panel_area(&runner);
    let items = items(&runner);
    assert_eq!(items.len(), 1);
    let (name, item) = &items[0];
    assert_eq!(name, "sample.png");
    assert!(is_inside(*item, panel), "{item:?} {panel:?}");
    let thumbnails = labelled_areas(&runner, THUMBNAIL);
    assert_eq!(thumbnails.len(), 1);
    assert!(is_inside(thumbnails[0], *item), "{thumbnails:?} {item:?}");
    assert!(thumbnails[0].width > 0. && thumbnails[0].height > 0.);
    let text = label_area(&runner, |text| text == "sample.png").expect("missing the file name");
    assert!(is_inside(text, *item), "{text:?} {item:?}");
    assert!(
        text.left >= thumbnails[0].right(),
        "{text:?} {thumbnails:?}"
    );
}

// 項目は、重ね順に並ぶ。上に重なっている画像が、上に来る。後からドロップした画像が、上に重なる。
#[test]
fn items_are_listed_from_the_top_object_to_the_bottom_object() {
    let dir = TempDir::new().unwrap();
    let mut runner = show_sheet(dir.path(), (1024., 768.), (600, 400));
    let first = png(dir.path(), "first.png", 200, 100);
    let second = png(dir.path(), "second.png", 100, 200);
    let point = sheet_area(&runner).center();

    drop_files(&mut runner, &[first], point);
    drop_files(&mut runner, &[second], point);

    let items = items(&runner);
    let names: Vec<&str> = items.iter().map(|(name, _)| name.as_str()).collect();
    assert_eq!(names, ["second.png", "first.png"]);
    assert!(items[0].1.bottom() <= items[1].1.top, "{items:?}");
}

// 長いファイル名は、パネルの幅からはみ出さず、1行のままである。行の高さは、「オブジェクトはありません」の1行と同じである。
#[test]
fn long_file_name_stays_on_one_line_inside_the_object_panel() {
    let dir = TempDir::new().unwrap();
    let mut runner = show_sheet(dir.path(), (1024., 768.), (600, 400));
    let name = format!("{}.png", "sample-".repeat(20));
    let file = png(dir.path(), &name, 200, 100);
    let one_line = label_area(&runner, |text| text == EMPTY).unwrap().height;

    let point = sheet_area(&runner).center();
    drop_files(&mut runner, &[file], point);

    let panel = panel_area(&runner);
    let text = label_area(&runner, |text| text == name).expect("missing the file name");
    assert!(is_inside(text, panel), "{text:?} {panel:?}");
    assert_near(text.height, one_line);
}

// パネルの上にドロップした画像は、台紙の中央に置かれる。パネルは、台紙の外である。
#[test]
fn image_dropped_on_the_object_panel_is_placed_at_the_center_of_the_sheet() {
    let dir = TempDir::new().unwrap();
    let mut runner = show_sheet(dir.path(), (1024., 768.), (600, 400));
    let file = png(dir.path(), "sample.png", 200, 100);

    let point = panel_area(&runner).center();
    drop_files(&mut runner, &[file], point);

    let sheet = sheet_area(&runner);
    let images = image_areas(&runner);
    assert_eq!(images.len(), 1);
    assert_near(images[0].center().0, sheet.center().0);
    assert_near(images[0].center().1, sheet.center().1);
}

const SEPARATOR: &str = "区切り";

// となり合う項目の間には、1pxのセパレーターがある。3つの項目では、間の2本だけで、最初の項目の上と最後の項目の下にはない。
#[test]
fn separators_lie_only_between_neighbouring_items() {
    let dir = TempDir::new().unwrap();
    let mut runner = show_sheet(dir.path(), (1024., 768.), (600, 400));
    let point = sheet_area(&runner).center();
    for name in ["first.png", "second.png", "third.png"] {
        drop_files(&mut runner, &[png(dir.path(), name, 200, 100)], point);
    }

    let items = items(&runner);
    let mut separators = labelled_areas(&runner, SEPARATOR);
    separators.sort_by(|a, b| a.top.total_cmp(&b.top));

    assert_eq!(separators.len(), 2);
    for (index, separator) in separators.iter().enumerate() {
        assert_near(separator.height, 1.);
        assert_near(separator.top, items[index].1.bottom());
        assert_near(separator.bottom(), items[index + 1].1.top);
    }
}
