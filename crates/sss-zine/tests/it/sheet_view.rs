use std::{fs, path::Path};

use freya::prelude::*;
use freya_testing::prelude::*;
use tempfile::TempDir;

const CREATE: &str = "作成";
const SHEET: &str = "台紙";

/// A rectangle on the screen, in pixels of the window.
#[derive(Debug, Clone, Copy)]
struct Area {
    left: f32,
    top: f32,
    width: f32,
    height: f32,
}

impl Area {
    fn right(&self) -> f32 {
        self.left + self.width
    }

    fn bottom(&self) -> f32 {
        self.top + self.height
    }
}

fn area_of(node: &freya_testing::TestingNode) -> Area {
    let area = node.layout().area;
    Area {
        left: area.min_x(),
        top: area.min_y(),
        width: area.width(),
        height: area.height(),
    }
}

// Starts the app in a window of the given size, with this size as the last sheet size, and
// presses the create button.
fn show_sheet(settings_dir: &Path, window: (f32, f32), sheet: (u32, u32)) -> TestingRunner {
    fs::write(
        settings_dir.join("settings.json"),
        format!(
            r#"{{"sheet_width": {}, "sheet_height": {}}}"#,
            sheet.0, sheet.1
        ),
    )
    .unwrap();
    let settings_dir = settings_dir.to_path_buf();
    let (mut runner, _) = TestingRunner::new(
        move || sss_zine::root(settings_dir.clone()),
        window.into(),
        |_| (),
        1.,
    );
    runner.sync_and_update();

    let create = label_area(&runner, |text| text == CREATE).expect("missing the create button");
    runner.click_cursor((
        (create.left + create.width / 2.) as f64,
        (create.top + create.height / 2.) as f64,
    ));
    // The sheet screen measures its area first and draws the sheet after that.
    runner.sync_and_update();
    runner.sync_and_update();
    runner
}

fn label_area(runner: &TestingRunner, is_wanted: impl Fn(&str) -> bool) -> Option<Area> {
    runner.find(|node, element| {
        Label::try_downcast(element)
            .filter(|label| is_wanted(&label.text))
            .map(|_| area_of(&node))
    })
}

// The sheet tells assistive technology that it is the sheet. The tests find it the same way.
fn sheet_area(runner: &TestingRunner) -> Area {
    runner
        .find(|node, element| {
            (element.accessibility().builder.label() == Some(SHEET)).then(|| area_of(&node))
        })
        .expect("missing the sheet")
}

// The bottom edge of the bar. The bar has the same padding above and below its text.
fn bar_bottom(runner: &TestingRunner) -> f32 {
    let text = label_area(runner, |text| text.contains("px × ")).expect("missing the bar");
    text.bottom() + text.top
}

// The scale in the bar, in percent.
fn scale_percent(runner: &TestingRunner) -> u32 {
    runner
        .find(|_, element| {
            Label::try_downcast(element)
                .and_then(|label| label.text.strip_suffix('%')?.parse::<u32>().ok())
        })
        .expect("missing the scale")
}

fn assert_near(actual: f32, expected: f32) {
    assert!(
        (actual - expected).abs() <= 1.,
        "{actual} is not near {expected}"
    );
}

// ウィンドウより大きい台紙は、全体がウィンドウの中に、上の帯の下に表示される。
#[test]
fn sheet_larger_than_the_window_is_shown_whole() {
    let dir = TempDir::new().unwrap();

    let runner = show_sheet(dir.path(), (1024., 768.), (1192, 1684));

    let sheet = sheet_area(&runner);
    let bar = label_area(&runner, |text| text == "1192px × 1684px").unwrap();
    assert!(sheet.left >= 0. && sheet.right() <= 1024., "{sheet:?}");
    assert!(
        sheet.top >= bar.bottom() && sheet.bottom() <= 768.,
        "{sheet:?}"
    );
}

// 縮小された台紙は、縦横の比を保つ。
#[test]
fn shrunk_sheet_keeps_its_aspect_ratio() {
    let dir = TempDir::new().unwrap();

    let runner = show_sheet(dir.path(), (1024., 768.), (1192, 1684));

    let sheet = sheet_area(&runner);
    assert_near(sheet.height, sheet.width * 1684. / 1192.);
}

// 上の帯に、今の倍率が表示される。台紙は、その倍率の大きさで表示される。
#[test]
fn scale_in_the_bar_is_the_scale_of_the_sheet() {
    let dir = TempDir::new().unwrap();

    let runner = show_sheet(dir.path(), (1024., 768.), (1192, 1684));

    let percent = scale_percent(&runner);
    let sheet = sheet_area(&runner);
    assert!(percent < 100, "{percent}");
    // The bar shows a whole number, so the width may differ by half a percent of 1192px.
    assert!(
        (sheet.width - 1192. * percent as f32 / 100.).abs() <= 6.,
        "{percent}% and {sheet:?}"
    );
}

// 縦長の台紙は、帯の下の領域の高さいっぱいに表示される。台紙の上と下には、16pxの余白がある。
#[test]
fn tall_sheet_has_a_margin_of_16px_above_and_below() {
    let dir = TempDir::new().unwrap();

    let runner = show_sheet(dir.path(), (1024., 768.), (1192, 1684));

    let sheet = sheet_area(&runner);
    assert_near(sheet.top - bar_bottom(&runner), 16.);
    assert_near(768. - sheet.bottom(), 16.);
}

// 横長の台紙は、ウィンドウの幅いっぱいに表示される。台紙の左と右には、16pxの余白がある。
#[test]
fn wide_sheet_has_a_margin_of_16px_on_the_left_and_right() {
    let dir = TempDir::new().unwrap();

    let runner = show_sheet(dir.path(), (1024., 768.), (3000, 1000));

    let sheet = sheet_area(&runner);
    assert_near(sheet.left, 16.);
    assert_near(1024. - sheet.right(), 16.);
}

// 横長の台紙は、帯の下の領域の、上下の中央に置かれる。上と下の余白は等しい。
#[test]
fn wide_sheet_is_centred_vertically_under_the_bar() {
    let dir = TempDir::new().unwrap();

    let runner = show_sheet(dir.path(), (1024., 768.), (3000, 1000));

    let sheet = sheet_area(&runner);
    assert_near(sheet.top - bar_bottom(&runner), 768. - sheet.bottom());
}

// ウィンドウより小さい台紙は、拡大されず、100%で表示される。
#[test]
fn sheet_smaller_than_the_window_is_shown_at_full_size() {
    let dir = TempDir::new().unwrap();

    let runner = show_sheet(dir.path(), (1024., 768.), (300, 200));

    let sheet = sheet_area(&runner);
    assert_near(sheet.width, 300.);
    assert_near(sheet.height, 200.);
    assert_eq!(scale_percent(&runner), 100);
}

// 倍率は、ウィンドウの大きさで決まる。同じ台紙でも、大きいウィンドウでは大きく表示される。
#[test]
fn sheet_is_larger_in_a_larger_window() {
    let small_dir = TempDir::new().unwrap();
    let large_dir = TempDir::new().unwrap();

    let small = show_sheet(small_dir.path(), (800., 600.), (1192, 1684));
    let large = show_sheet(large_dir.path(), (1600., 1200.), (1192, 1684));

    assert!(sheet_area(&large).width > sheet_area(&small).width * 1.5);
}

// 縦長の台紙は、左右の中央に置かれる。左と右の余白は等しい。
#[test]
fn tall_sheet_is_centred_horizontally() {
    let dir = TempDir::new().unwrap();

    let runner = show_sheet(dir.path(), (1024., 768.), (1192, 1684));

    let sheet = sheet_area(&runner);
    assert_near(sheet.left, 1024. - sheet.right());
}
