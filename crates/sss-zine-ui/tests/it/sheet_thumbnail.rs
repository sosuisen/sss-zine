use tempfile::TempDir;

use super::sheet_view::{Area, assert_near, label_area, show_sheet};
use super::text::labelled_areas;

const WINDOW: (f32, f32) = (1024., 768.);
const SHEET_THUMBNAIL: &str = "台紙のサムネイル";

fn thumbnail_area(runner: &freya_testing::prelude::TestingRunner) -> Area {
    let areas = labelled_areas(runner, SHEET_THUMBNAIL);
    assert_eq!(areas.len(), 1, "{areas:?}");
    areas[0]
}

// 台紙の行で、台紙のサムネイルは「台紙」の左に並ぶ。高さは40pxで、台紙の縦横比を保つ。
#[test]
fn sheet_thumbnail_is_left_of_the_sheet_label_at_40px_high() {
    let dir = TempDir::new().unwrap();
    let runner = show_sheet(dir.path(), WINDOW, (600, 400));

    let thumbnail = thumbnail_area(&runner);
    let sheet_label = label_area(&runner, |label| label == "台紙").unwrap();
    assert_near(thumbnail.height, 40.);
    assert_near(thumbnail.width, 60.);
    assert!(
        thumbnail.right() <= sheet_label.left,
        "{thumbnail:?} {sheet_label:?}"
    );
    assert_near(thumbnail.center().1, sheet_label.center().1);
}
