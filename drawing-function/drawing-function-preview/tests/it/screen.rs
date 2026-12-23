use std::{
    path::{Path, PathBuf},
    sync::{
        Mutex,
        mpsc::{Receiver, Sender, channel},
    },
    time::{Duration, Instant},
};

use drawing_function_preview::{export::Exporter, model::Plugin, screen};
use freya::prelude::*;
use freya_testing::prelude::*;

use crate::sample::{Broken, Framed, Sample, Thin, WIDE_LABEL, Wide, length_color};

pub(super) const WINDOW: (f32, f32) = (840., 640.);
const COLUMN_WIDTH: f32 = 240.;
const COLUMN_LEFT: f32 = WINDOW.0 - COLUMN_WIDTH;
const RED: [u8; 3] = [255, 0, 0];
const GREEN: [u8; 3] = [0, 255, 0];
const BLUE: [u8; 3] = [0, 0, 255];
const WHITE: [u8; 3] = [255, 255, 255];
const GROUND: [u8; 3] = [232, 232, 232];
const FRAME_LINE: [u8; 3] = [120, 120, 120];
pub(super) const MARGIN: f32 = 12.;
// The band under the free size frame, for the label of its size.
pub(super) const SIZE_BAND: f32 = 32.;
const CURRENT_ROW: [u8; 3] = [210, 230, 255];
const SHORTCUT_KEY: Modifiers = if cfg!(target_os = "macos") {
    Modifiers::META
} else {
    Modifiers::CONTROL
};

#[derive(Debug, Clone, Copy, PartialEq)]
pub(super) struct Area {
    pub(super) left: f32,
    pub(super) top: f32,
    pub(super) width: f32,
    pub(super) height: f32,
}

impl Area {
    pub(super) fn right(&self) -> f32 {
        self.left + self.width
    }

    pub(super) fn bottom(&self) -> f32 {
        self.top + self.height
    }

    pub(super) fn center(&self) -> (f32, f32) {
        (self.left + self.width / 2., self.top + self.height / 2.)
    }

    fn holds(&self, other: &Area) -> bool {
        self.left <= other.left
            && other.right() <= self.right()
            && self.top <= other.top
            && other.bottom() <= self.bottom()
    }
}

pub(super) fn area_of(node: &freya_testing::TestingNode) -> Area {
    let area = node.layout().area;
    Area {
        left: area.min_x(),
        top: area.min_y(),
        width: area.width(),
        height: area.height(),
    }
}

pub(super) fn show_in<T>(window: (f32, f32)) -> TestingRunner
where
    T: drawing_function_sdk::Arguments + drawing_function_sdk::Draw + 'static,
{
    show_scaled::<T>(window, 1., None)
}

pub(super) fn show_scaled<T>(
    window: (f32, f32),
    scale: f64,
    exporter: Option<Exporter>,
) -> TestingRunner
where
    T: drawing_function_sdk::Arguments + drawing_function_sdk::Draw + 'static,
{
    let plugin = Plugin::of::<T>();
    let (mut runner, ()) = TestingRunner::new(
        move || screen(&plugin, exporter.as_ref()),
        window.into(),
        |_| (),
        scale,
    );
    runner.poll(Duration::from_millis(10), Duration::from_millis(300));
    runner
}

pub(super) fn show() -> TestingRunner {
    show_in::<Sample>(WINDOW)
}

pub(super) fn label_areas(runner: &TestingRunner, text: &str) -> Vec<Area> {
    runner.find_many(|node, element| {
        Label::try_downcast(element)
            .is_some_and(|label| label.text == text)
            .then(|| area_of(&node))
    })
}

pub(super) fn label_area(runner: &TestingRunner, text: &str) -> Area {
    let areas = label_areas(runner, text);
    assert_eq!(areas.len(), 1, "labels with the text {text:?}");
    areas[0]
}

pub(super) fn named_area(
    runner: &TestingRunner,
    role: AccessibilityRole,
    name: &str,
) -> Option<Area> {
    runner.find(|node, element| {
        let accessibility = element.accessibility();
        (accessibility.builder.role() == role && accessibility.builder.label() == Some(name))
            .then(|| area_of(&node))
    })
}

fn field_area(runner: &TestingRunner, label: &str) -> Area {
    named_area(runner, AccessibilityRole::Group, label).expect("missing the field")
}

pub(super) struct Entry {
    pub(super) text: String,
    pub(super) area: Area,
}

pub(super) fn entry(runner: &TestingRunner, label: &str) -> Entry {
    entry_above(runner, label, WINDOW.1)
}

fn entry_above(runner: &TestingRunner, label: &str, bottom: f32) -> Entry {
    let field = field_area(runner, label);
    let mut entries = runner
        .find_many(|node, element| {
            let accessibility = element.accessibility();
            (accessibility.builder.role() == AccessibilityRole::TextInput
                && field.holds(&area_of(&node)))
            .then(|| Entry {
                text: accessibility.builder.label().unwrap_or_default().to_owned(),
                area: area_of(&node),
            })
        })
        .into_iter();
    let entry = entries.next().expect("missing the entry");
    assert!(
        entry.area.bottom() <= bottom,
        "the entry is below the window"
    );
    // The open color panel has its own entries. They come after the entry of the field.
    let is_panel_open = panel_part(runner, PANEL).is_some();
    assert!(
        is_panel_open || entries.next().is_none(),
        "more than one entry"
    );
    entry
}

pub(super) fn click(runner: &mut TestingRunner, at: (f32, f32)) {
    let at = (f64::from(at.0), f64::from(at.1));
    runner.press_cursor(at);
    runner.sync_and_update();
    runner.release_cursor(at);
    runner.poll(Duration::from_millis(10), Duration::from_millis(300));
}

fn retype(runner: &mut TestingRunner, label: &str, text: &str) {
    retype_above(runner, label, WINDOW.1, text);
}

fn retype_above(runner: &mut TestingRunner, label: &str, bottom: f32, text: &str) {
    let at = entry_above(runner, label, bottom).area.center();
    click(runner, at);
    runner.send_event(PlatformEvent::Keyboard {
        name: KeyboardEventName::KeyDown,
        key: Key::Character("a".to_owned()),
        code: Code::KeyA,
        modifiers: SHORTCUT_KEY,
    });
    runner.sync_and_update();
    if text.is_empty() {
        runner.press_key(Key::Named(NamedKey::Backspace));
    } else {
        runner.write_text(text);
    }
    runner.poll(Duration::from_millis(10), Duration::from_millis(300));
}

pub(super) fn picture_area(runner: &TestingRunner) -> Option<Area> {
    named_area(runner, AccessibilityRole::Image, "Picture")
}

pub(super) fn painted_color(runner: &mut TestingRunner, at: (f32, f32)) -> [u8; 3] {
    let picture = image::load_from_memory(runner.render().as_bytes())
        .unwrap()
        .to_rgb8();
    picture.get_pixel(at.0 as u32, at.1 as u32).0
}

const PANEL: &str = "Color picker";
const HUE: &str = "Hue";
const SHADES: &str = "Saturation and value";
const HISTORY: &str = "Color history";
const HISTORY_COLOR: &str = "History color ";

fn panel_part(runner: &TestingRunner, name: &str) -> Option<Area> {
    named_area(runner, AccessibilityRole::Group, name)
}

fn history_codes(runner: &TestingRunner) -> Vec<String> {
    runner.find_many(|_, element| {
        let accessibility = element.accessibility();
        let code = accessibility.builder.label()?.strip_prefix(HISTORY_COLOR)?;
        (accessibility.builder.role() == AccessibilityRole::Button).then(|| code.to_owned())
    })
}

fn close_the_panel(runner: &mut TestingRunner) {
    click(runner, (50., 50.));
    assert!(
        panel_part(runner, PANEL).is_none(),
        "the panel is still open"
    );
}

fn pick_a_third_of_the_hues(runner: &mut TestingRunner) {
    pick_hue_at(runner, 1. / 3.);
}

fn pick_hue_at(runner: &mut TestingRunner, part: f32) {
    let hue = panel_part(runner, HUE).expect("missing the hue bar");
    click(runner, (hue.left + hue.width * part, hue.center().1));
}

fn pick_and_close(runner: &mut TestingRunner, button: (f32, f32), part: f32) {
    click(runner, button);
    pick_hue_at(runner, part);
    close_the_panel(runner);
}

fn picker_button(runner: &TestingRunner) -> (f32, f32) {
    let entry_area = entry(runner, "色").area;
    (entry_area.right() + 16., entry_area.center().1)
}

pub(super) fn assert_near(left: f32, right: f32) {
    assert!((left - right).abs() <= 1., "{left} is not near {right}");
}

// 表示名、解説、フィールドのラベルが、窓の右の列に、この順に、上から下へ並ぶ。
#[test]
fn name_description_and_field_labels_are_stacked_in_the_right_column_in_this_order() {
    let runner = show();

    let texts = [
        "Sample",
        "A drawing function for the tests.",
        "数",
        "倍率",
        "Line",
        "色",
        "ゆらぎ",
    ];
    let areas = texts.map(|text| label_area(&runner, text));
    for pair in areas.windows(2) {
        assert!(pair[0].bottom() <= pair[1].top, "{pair:?}");
    }
    for area in areas {
        assert!(
            area.left >= COLUMN_LEFT && area.right() <= WINDOW.0,
            "{area:?}"
        );
    }
}

// 整数と小数のフィールドは、ラベルの右、同じ行に、最小値と最大値を出す。入力欄より上で、列の幅に収まる。
#[test]
fn the_range_of_a_number_field_is_shown_to_the_right_of_its_label() {
    let runner = show();

    for (label, range) in [("数", "1 – 20"), ("倍率", "0 – 4")] {
        let (name, shown) = (label_area(&runner, label), label_area(&runner, range));
        assert!(shown.left >= name.right(), "{label}: {name:?} {shown:?}");
        assert!(shown.right() <= WINDOW.0, "{shown:?}");
        assert!(shown.width > 0. && shown.height > 0., "{shown:?}");
        assert_near(shown.center().1, name.center().1);
        assert!(shown.bottom() <= entry(&runner, label).area.top);
    }
}

// 長いラベルは折り返し、いちばん広い整数の範囲も、ラベルの右で列の幅に収まる。入力欄は、その下にある。
#[test]
fn a_long_label_wraps_and_leaves_the_widest_range_inside_the_column() {
    let window = (WINDOW.0, WINDOW.1 * 2.);
    let runner = show_in::<Wide>(window);

    let name = label_area(&runner, WIDE_LABEL);
    let shown = label_area(&runner, "-2147483648 – 2147483647");
    assert!(name.left >= COLUMN_LEFT, "{name:?}");
    assert!(name.right() <= shown.left, "{name:?} {shown:?}");
    assert!(shown.right() <= WINDOW.0, "{shown:?}");
    assert!(name.height > shown.height * 1.5, "{name:?} {shown:?}");
    let entry = entry_above(&runner, WIDE_LABEL, window.1).area;
    assert!(name.bottom() <= entry.top && shown.bottom() <= entry.top);
}

// 入力欄は、そのフィールドのラベルの下、次のフィールドのラベルの上にあり、列の幅に収まる。最初の文字は既定値である。
#[test]
fn each_entry_is_under_its_label_inside_the_column_and_starts_with_the_default() {
    let runner = show();

    let count = entry(&runner, "数");
    assert_eq!(count.text, "5");
    assert_eq!(entry(&runner, "倍率").text, "1.5");
    assert_eq!(entry(&runner, "色").text, "ff0000");
    assert_eq!(entry(&runner, "ゆらぎ").text, "0");
    assert!(label_area(&runner, "数").bottom() <= count.area.top);
    assert!(count.area.bottom() <= label_area(&runner, "倍率").top);
    assert!(count.area.left >= COLUMN_LEFT && count.area.right() <= WINDOW.0);
    assert!(count.area.width >= 100.);
}

// 初めは、絵の枠は、SVGの幅と高さの比のまま、余白を引いた絵の場所に収まる最大の大きさで、中央にある。絵は、枠いっぱいに描かれる。
#[test]
fn the_frame_first_keeps_the_ratio_of_the_svg_and_sits_in_the_middle_of_its_place() {
    let mut runner = show();

    let frame = picture_area(&runner).expect("missing the picture");
    assert_near(frame.width, 576.);
    assert_near(frame.height, 576.);
    assert_near(frame.left, MARGIN);
    assert_near(frame.top, 32.);
    assert_eq!(painted_color(&mut runner, (MARGIN + 5., 37.)), RED);
    assert_eq!(painted_color(&mut runner, (295., 315.)), RED);
    assert_eq!(painted_color(&mut runner, (305., 37.)), WHITE);
    assert_eq!(painted_color(&mut runner, (MARGIN + 5., 325.)), WHITE);
}

// 枠の外は地の色で、枠の外側に1pxの線がある。枠の中の余白は白い。
#[test]
fn the_frame_has_a_line_around_it_and_the_ground_outside_has_its_own_color() {
    let mut runner = show();

    for outside in [(3., 3.), (COLUMN_LEFT - 3., 3.), (300., 20.), (300., 620.)] {
        assert_eq!(painted_color(&mut runner, outside), GROUND, "{outside:?}");
    }
    for line in [
        (MARGIN - 1., 500.),
        (MARGIN + 576., 500.),
        (500., 31.),
        (500., 608.),
    ] {
        assert_eq!(painted_color(&mut runner, line), FRAME_LINE, "{line:?}");
    }
    assert_eq!(painted_color(&mut runner, (580., 600.)), WHITE);
}

// 幅が高さの2倍のSVGでは、枠も、幅が高さの2倍になる。
#[test]
fn the_frame_follows_the_ratio_of_another_svg() {
    let mut runner = show();

    retype(&mut runner, "数", "10");

    let frame = picture_area(&runner).expect("missing the picture");
    assert_near(frame.width, 576.);
    assert_near(frame.height, 288.);
    assert_near(frame.left, MARGIN);
    assert_near(frame.top, 176.);
}

// 高さが幅の5倍のSVGでは、枠は、高さに合わせた大きさで、左右の中央にある。
#[test]
fn the_frame_of_a_tall_svg_fits_the_height_of_its_place() {
    let mut runner = show();

    retype(&mut runner, "数", "1");

    let frame = picture_area(&runner).expect("missing the picture");
    assert_eq!(
        (frame.left, frame.top, frame.width, frame.height),
        (238., MARGIN, 123., 616.)
    );
}

// 画面の倍率が2倍のとき、比を保つ枠は、画面の画素にそろう。枠の線も、絵の端も、となりの色と混ざらない。
#[test]
fn the_frame_that_keeps_its_ratio_lies_on_the_pixels_of_the_screen_at_a_scale_of_two() {
    let mut runner = show_scaled::<Sample>((WINDOW.0 * 2., WINDOW.1 * 2.), 2., None);

    retype(&mut runner, "数", "1");

    assert_eq!(painted_color(&mut runner, (474., 600.)), GROUND);
    assert_eq!(painted_color(&mut runner, (475., 600.)), FRAME_LINE);
    assert_eq!(painted_color(&mut runner, (476., 600.)), FRAME_LINE);
    assert_eq!(painted_color(&mut runner, (477., 600.)), RED);
    assert_eq!(painted_color(&mut runner, (599., 600.)), RED);
    assert_eq!(painted_color(&mut runner, (600., 600.)), WHITE);
    assert_eq!(painted_color(&mut runner, (722., 600.)), WHITE);
    assert_eq!(painted_color(&mut runner, (723., 600.)), FRAME_LINE);
    assert_eq!(painted_color(&mut runner, (725., 600.)), GROUND);
}

// 幅が高さの1兆倍のSVGでも、枠は、画面の1画素の高さで、場所の幅いっぱいに出る。描けないという文は、出ない。
#[test]
fn the_frame_of_a_very_wide_svg_is_one_pixel_high() {
    let mut runner = show_in::<Thin>(WINDOW);

    let frame = picture_area(&runner).expect("missing the picture");
    assert_eq!(
        (frame.left, frame.top, frame.width, frame.height),
        (MARGIN, 319., 576., 1.)
    );
    assert_eq!(painted_color(&mut runner, (300., 319.)), RED);
    assert!(label_areas(&runner, "The app cannot draw this SVG.").is_empty());
}

// 絵の場所が余白より小さいときは、枠も、描けないという文も、出ない。
#[test]
fn a_place_smaller_than_the_margins_shows_no_frame_and_no_message() {
    for window in [(COLUMN_WIDTH + 20., 300.), (WINDOW.0, 20.)] {
        let runner = show_in::<Sample>(window);

        assert!(picture_area(&runner).is_none(), "{window:?}");
        assert!(label_areas(&runner, "The app cannot draw this SVG.").is_empty());
    }
}

// 余白を引いた絵の場所が、画面の1画素だけあれば、枠は出る。
#[test]
fn a_place_with_one_pixel_between_the_margins_shows_the_frame() {
    let narrow = show_in::<Sample>((COLUMN_WIDTH + 25., 300.));
    let frame = picture_area(&narrow).expect("missing the picture");
    assert_eq!((frame.left, frame.width, frame.height), (MARGIN, 1., 1.));

    let low = show_in::<Sample>((WINDOW.0, 25.));
    let frame = picture_area(&low).expect("missing the picture");
    assert_eq!((frame.top, frame.width, frame.height), (MARGIN, 1., 1.));
}

// 縦長の窓では、比を保つ枠は、幅に合わせた大きさで、上下の中央にある。
#[test]
fn the_frame_that_keeps_its_ratio_fits_the_width_of_a_tall_place() {
    let runner = show_in::<Sample>((440., 700.));

    let frame = picture_area(&runner).expect("missing the picture");
    assert_near(frame.width, 176.);
    assert_near(frame.height, 176.);
    assert_near(frame.left, MARGIN);
    assert_near(frame.top, 262.);
}

// 「Free size」を押すと、枠は、余白と、下の大きさの文字の帯を引いた絵の場所いっぱいに伸び、絵は比を保たずに描かれる。「Keep the ratio」を押すと、戻る。
#[test]
fn pressing_free_size_fills_the_place_with_the_frame_and_pressing_keep_brings_the_ratio_back() {
    let mut runner = show();
    let (keep, free_size) = (
        label_area(&runner, "Keep the ratio"),
        label_area(&runner, "Free size"),
    );
    assert!(keep.left >= COLUMN_LEFT && keep.bottom() <= free_size.top);
    assert!(free_size.bottom() <= label_area(&runner, "数").top);
    assert_eq!(
        painted_color(&mut runner, (keep.left - 4., keep.center().1)),
        CURRENT_ROW
    );

    click(&mut runner, free_size.center());

    let frame = picture_area(&runner).expect("missing the picture");
    assert_near(frame.left, MARGIN);
    assert_near(frame.top, MARGIN);
    assert_near(frame.width, COLUMN_LEFT - 2. * MARGIN);
    assert_near(frame.height, WINDOW.1 - MARGIN - SIZE_BAND);
    let middle = frame.center().1;
    assert_eq!(painted_color(&mut runner, (295., middle - 5.)), RED);
    assert_eq!(painted_color(&mut runner, (295., middle + 5.)), WHITE);
    assert_eq!(
        painted_color(&mut runner, (500., frame.bottom())),
        FRAME_LINE
    );
    assert_eq!(
        painted_color(&mut runner, (free_size.left - 4., free_size.center().1)),
        CURRENT_ROW
    );
    assert_ne!(
        painted_color(&mut runner, (keep.left - 4., keep.center().1)),
        CURRENT_ROW
    );

    click(&mut runner, keep.center());

    assert_near(
        picture_area(&runner).expect("missing the picture").height,
        576.,
    );
}

// 「Free size」を選ぶと、枠は、縦長の窓でも、その形の場所いっぱいで始まり、絵は比を保たずに描かれる。
#[test]
fn the_free_size_frame_starts_with_the_shape_of_a_tall_place() {
    let mut runner = show_in::<Sample>((440., 700.));

    let at = label_area(&runner, "Free size").center();
    click(&mut runner, at);

    let frame = picture_area(&runner).expect("missing the picture");
    assert_near(frame.width, 176.);
    assert_near(frame.height, 700. - MARGIN - SIZE_BAND);
    let (x, y) = frame.center();
    assert_eq!(painted_color(&mut runner, (x - 5., y - 5.)), RED);
    assert_eq!(painted_color(&mut runner, (x + 5., y - 5.)), WHITE);
    assert_eq!(painted_color(&mut runner, (x - 5., y + 5.)), WHITE);
}

pub(super) fn halves_colors(runner: &mut TestingRunner) -> ([u8; 3], [u8; 3]) {
    let picture = picture_area(runner).expect("missing the picture");
    let middle = picture.top + picture.height / 2.;
    (
        painted_color(runner, (picture.left + picture.width / 4., middle)),
        painted_color(runner, (picture.left + picture.width * 3. / 4., middle)),
    )
}

pub(super) fn frame_colors_of_the_picture(runner: &TestingRunner) -> ([u8; 3], [u8; 3]) {
    let picture = picture_area(runner).expect("missing the picture");
    (
        length_color(hundredth(f64::from(picture.width))),
        length_color(hundredth(f64::from(picture.height))),
    )
}

pub(super) fn hundredth(length: f64) -> f64 {
    (length * 100.).round() / 100.
}

pub(super) fn choose_free_size(runner: &mut TestingRunner) {
    let at = label_area(runner, "Free size").center();
    click(runner, at);
}

pub(super) fn show_resizable<T>(window: (f32, f32)) -> (TestingRunner, State<(f32, f32)>)
where
    T: drawing_function_sdk::Arguments + drawing_function_sdk::Draw + 'static,
{
    let plugin = Plugin::of::<T>();
    let (mut runner, place) = TestingRunner::new(
        move || {
            let place = consume_context::<State<(f32, f32)>>();
            let (width, height) = place();
            rect()
                .width(Size::px(width))
                .height(Size::px(height))
                .child(screen(&plugin, None))
        },
        window.into(),
        move |runner| runner.provide_root_context(|| State::create(window)),
        1.,
    );
    runner.poll(Duration::from_millis(10), Duration::from_millis(300));
    (runner, place)
}

pub(super) fn resize(runner: &mut TestingRunner, mut place: State<(f32, f32)>, size: (f32, f32)) {
    runner.run_in(|| place.set(size));
    runner.poll(Duration::from_millis(10), Duration::from_millis(300));
}

// 比を保つ表示では、描画関数に、枠の大きさは渡らない。描画関数は、初期の形で描く。
#[test]
fn the_view_that_keeps_the_ratio_passes_no_frame_size() {
    let mut runner = show_in::<Framed>(WINDOW);

    assert_eq!(halves_colors(&mut runner), (BLUE, BLUE));
}

// 「Free size」では、描画関数に、絵を描く範囲の幅と高さが、枠の大きさとして渡る。
#[test]
fn the_free_size_view_passes_the_width_and_the_height_of_the_picture_as_the_frame_size() {
    let mut runner = show_in::<Framed>(WINDOW);

    choose_free_size(&mut runner);

    assert_eq!(
        halves_colors(&mut runner),
        frame_colors_of_the_picture(&runner)
    );
}

// 「Free size」では、絵の場所が枠より小さくなると、縮んだ幅と高さで描き直される。
#[test]
fn the_free_size_view_draws_again_in_the_smaller_size_when_its_place_shrinks() {
    let (mut runner, place) = show_resizable::<Framed>(WINDOW);
    choose_free_size(&mut runner);
    let before = halves_colors(&mut runner);
    let area_before = picture_area(&runner).expect("missing the picture");

    resize(&mut runner, place, (WINDOW.0 - 200., WINDOW.1 - 100.));

    let area_after = picture_area(&runner).expect("missing the picture");
    assert_ne!(
        (area_before.width, area_before.height),
        (area_after.width, area_after.height)
    );
    let after = halves_colors(&mut runner);
    assert_ne!(after, before);
    assert_eq!(after, frame_colors_of_the_picture(&runner));
}

// 「Free size」で渡る枠の大きさは、整数に丸めない。画面の倍率を2倍にし、画面の画素で奇数の幅と高さの絵にすると、論理の幅と高さの0.5が、そのまま渡る。
#[test]
fn the_frame_size_of_free_size_keeps_a_half_pixel() {
    let mut runner = show_scaled::<Framed>((WINDOW.0 * 2. + 1., WINDOW.1 * 2. + 1.), 2., None);
    choose_free_size(&mut runner);

    let picture = picture_area(&runner).expect("missing the picture");
    assert_eq!((picture.width % 2., picture.height % 2.), (1., 1.));
    let logical = |length: f32| length_color(f64::from(length) / 2.);
    assert_eq!(
        halves_colors(&mut runner),
        (logical(picture.width), logical(picture.height))
    );
}

// 画面の倍率が2倍でも、「Free size」で渡る枠の大きさは、画面の画素ではなく、論理の幅と高さである。
#[test]
fn the_frame_size_of_free_size_is_in_logical_pixels_at_a_display_scale_of_two() {
    let mut runner = show_scaled::<Framed>((WINDOW.0 * 2., WINDOW.1 * 2.), 2., None);
    choose_free_size(&mut runner);

    let picture = picture_area(&runner).expect("missing the picture");
    let logical = |length: f32| length_color(hundredth(f64::from(length / 2.)));
    assert_eq!(
        halves_colors(&mut runner),
        (logical(picture.width), logical(picture.height))
    );
}

// 「Keep the ratio」に戻すと、枠の大きさを渡さずに描き直される。
#[test]
fn pressing_keep_draws_again_without_a_frame_size() {
    let mut runner = show_in::<Framed>(WINDOW);
    choose_free_size(&mut runner);

    let keep = label_area(&runner, "Keep the ratio").center();
    click(&mut runner, keep);

    assert_eq!(halves_colors(&mut runner), (BLUE, BLUE));
}

// 入力欄の値を変えると、絵が描き直される。
#[test]
fn changing_an_entry_draws_the_picture_again() {
    let mut runner = show();

    retype(&mut runner, "色", "00ff00");

    assert_eq!(entry(&runner, "色").text, "00ff00");
    assert_eq!(painted_color(&mut runner, (40., 40.)), GREEN);
}

// 選択の項目は、ラベルで縦に並び、押すと、その値で描き直される。
#[test]
fn pressing_an_item_of_a_choice_draws_with_its_value() {
    let mut runner = show();
    retype(&mut runner, "数", "11");
    let field = field_area(&runner, "Line");
    let (solid, dashed) = (label_area(&runner, "実線"), label_area(&runner, "破線"));
    assert!(field.holds(&solid) && field.holds(&dashed));
    assert!(solid.bottom() <= dashed.top);

    click(&mut runner, dashed.center());

    let message = label_area(&runner, "破線は10個までです。");
    assert!(field_area(&runner, "数").holds(&message));
    assert!(picture_area(&runner).is_none());
}

// フィールドのバリデーションエラーは、そのフィールドの入力欄の下に出る。エラーが消えると、絵が戻る。
#[test]
fn a_validation_error_of_a_field_is_shown_under_its_entry_until_the_error_is_gone() {
    let mut runner = show();
    retype(&mut runner, "数", "11");
    let dashed = label_area(&runner, "破線").center();
    click(&mut runner, dashed);

    let message = label_area(&runner, "破線は10個までです。");
    assert!(entry(&runner, "数").area.bottom() <= message.top);
    assert!(message.left >= COLUMN_LEFT && message.right() <= WINDOW.0);

    retype(&mut runner, "数", "3");

    assert!(label_areas(&runner, "破線は10個までです。").is_empty());
    assert!(picture_area(&runner).is_some());
}

// フィールドに結びつかないバリデーションエラーは、絵の所に出る。
#[test]
fn a_validation_error_of_no_field_is_shown_in_the_place_of_the_picture() {
    let mut runner = show();

    retype(&mut runner, "倍率", "0");

    let message = label_area(&runner, "The scale cannot be 0.");
    assert!(message.left >= 0. && message.right() <= COLUMN_LEFT);
    assert!(picture_area(&runner).is_none());
}

// 値にならない文字の入力欄の下には、そのことが出る。絵の所には、何も描かれない。
#[test]
fn an_entry_whose_text_is_no_value_says_so_under_it() {
    let mut runner = show();

    retype(&mut runner, "数", "21");

    let message = label_area(&runner, "Not a value of this field.");
    assert!(field_area(&runner, "数").holds(&message));
    assert!(entry(&runner, "数").area.bottom() <= message.top);
    assert!(picture_area(&runner).is_none());
}

// 描画関数がpanicすると、panicのメッセージが絵の所に出る。その後も、値を変えれば描かれる。
#[test]
fn a_panic_shows_its_message_in_the_place_of_the_picture_and_the_preview_goes_on() {
    let mut runner = show();

    retype(&mut runner, "数", "13");

    let title = label_area(&runner, "The drawing function panicked:");
    let message = label_area(&runner, "thirteen is unlucky");
    assert!(title.right() <= COLUMN_LEFT && title.bottom() <= message.top);
    assert!(message.right() <= WINDOW.0);

    retype(&mut runner, "数", "4");

    assert!(picture_area(&runner).is_some());
}

// ホストが断るSVGは、そのことが絵の所に出る。
#[test]
fn an_svg_that_the_host_refuses_is_reported_in_the_place_of_the_picture() {
    let mut runner = show();

    retype(&mut runner, "数", "20");

    let message = label_area(
        &runner,
        "The app refuses this SVG: it cannot be read, or its root has no plain width and height.",
    );
    assert!(message.right() <= COLUMN_LEFT);
    assert!(picture_area(&runner).is_none());
}

// seedの入力欄の右に、ランダムな値を入れるボタンがある。押すと、欄の値が変わる。
#[test]
fn the_random_button_beside_the_seed_entry_puts_another_value_into_it() {
    let mut runner = show();
    let button = label_area(&runner, "Random");
    let seed = entry(&runner, "ゆらぎ");
    assert!(seed.area.right() <= button.left);
    assert!(button.left >= COLUMN_LEFT && button.right() <= WINDOW.0);
    assert!(field_area(&runner, "ゆらぎ").holds(&button));

    click(&mut runner, button.center());
    let first = entry(&runner, "ゆらぎ").text;
    click(&mut runner, button.center());
    let second = entry(&runner, "ゆらぎ").text;

    assert!(first.parse::<u32>().is_ok() && second.parse::<u32>().is_ok());
    assert_ne!(first, second);
    assert!(picture_area(&runner).is_some());
}

// フィールドの定義がAPIの決まりを破っていると、列の、解説の下に、そのことが出る。
#[test]
fn fields_that_break_a_rule_of_the_api_are_reported_in_the_column() {
    let runner = show_in::<Broken>(WINDOW);

    let message = label_area(
        &runner,
        "The app refuses these fields: a minimum is above its maximum.",
    );
    assert!(message.left >= COLUMN_LEFT && message.right() <= WINDOW.0);
    assert!(label_area(&runner, "こわれた描画関数です。").bottom() <= message.top);
    assert!(message.bottom() <= field_area(&runner, "数").top);
}

// 画面の倍率が2倍のとき、絵は、画面の画素の数で描かれる。画面の1画素の幅の線が、混ざらずに描かれる。
#[test]
fn the_picture_is_drawn_with_the_pixels_of_the_screen_at_a_display_scale_of_two() {
    let mut runner = show_scaled::<Sample>((864. * 2., WINDOW.1 * 2.), 2., None);

    let line = (924., 400.);
    assert_eq!(painted_color(&mut runner, line), BLUE);
    assert_ne!(painted_color(&mut runner, (line.0 - 1., line.1)), BLUE);
    assert_ne!(painted_color(&mut runner, (line.0 + 1., line.1)), BLUE);
}

// 色の入力欄の右に、色を選ぶ部品のボタンがある。ボタンは、欄の色で塗られる。欄の色を変えると、ボタンの色も変わる。
#[test]
fn the_button_of_the_color_picker_beside_the_color_entry_shows_the_color_of_the_entry() {
    let mut runner = show();
    let button = picker_button(&runner);
    assert!(button.0 <= WINDOW.0);
    assert_eq!(painted_color(&mut runner, button), RED);

    retype(&mut runner, "色", "00ff00");

    assert_eq!(painted_color(&mut runner, button), GREEN);
}

// 色を選ぶ部品のボタンを押すと、窓の中に、アプリと同じ色を選ぶパネルが開く。色相の帯を押すと、欄の色が、その色相の6桁になり、パネルは開いたままである。
#[test]
fn picking_a_hue_in_the_color_panel_changes_the_entry_to_six_digits_of_that_hue() {
    let mut runner = show();
    assert!(panel_part(&runner, PANEL).is_none());

    let button = picker_button(&runner);
    click(&mut runner, button);
    let panel = panel_part(&runner, PANEL).expect("missing the panel");
    assert!(panel.left >= 0. && panel.right() <= WINDOW.0 && panel.bottom() <= WINDOW.1);
    pick_a_third_of_the_hues(&mut runner);

    assert_eq!(entry(&runner, "色").text, "00ff00");
    assert!(panel_part(&runner, PANEL).is_some());
}

// 欄に色を打ち込んだ後に、色を選ぶパネルを開くと、打ち込んだ色の色相から始まる。
#[test]
fn the_color_panel_starts_from_the_color_typed_into_the_entry() {
    let mut runner = show();
    retype(&mut runner, "色", "0000ff");

    let button = picker_button(&runner);
    click(&mut runner, button);
    let shades = panel_part(&runner, SHADES).expect("missing the shades");
    click(&mut runner, (shades.right() - 2., shades.top + 2.));

    let text = entry(&runner, "色").text;
    let channel = |at: usize| u8::from_str_radix(&text[at..at + 2], 16).unwrap();
    assert!(channel(4) >= 0xf0 && channel(0) <= 0x20, "{text}");
    assert_eq!(text.len(), 6, "{text}");
}

// 色にならない文字の欄でも、色を選べる。欄は、16進数の6桁になる。
#[test]
fn picking_a_color_over_a_text_that_is_no_color_gives_six_hex_digits() {
    let mut runner = show();
    retype(&mut runner, "色", "abc");

    let button = picker_button(&runner);
    click(&mut runner, button);
    pick_a_third_of_the_hues(&mut runner);

    let text = entry(&runner, "色").text;
    assert_eq!(text.len(), 6, "{text}");
    assert!(text.bytes().all(|byte| byte.is_ascii_hexdigit()), "{text}");
}

// 色を選んでから、パネルの外を押して閉じると、選んだ色が色の履歴に入る。開き直したパネルで履歴の色を押すと、欄はその色になる。
#[test]
fn a_color_picked_in_the_preview_enters_the_history_of_the_panel() {
    let mut runner = show();
    let button = picker_button(&runner);
    click(&mut runner, button);
    assert!(panel_part(&runner, HISTORY).is_none());
    pick_a_third_of_the_hues(&mut runner);
    close_the_panel(&mut runner);
    retype(&mut runner, "色", "0000ff");

    click(&mut runner, button);

    assert_eq!(history_codes(&runner), ["#00ff00"]);
    let swatch = named_area(
        &runner,
        AccessibilityRole::Button,
        &format!("{HISTORY_COLOR}#00ff00"),
    )
    .expect("missing the swatch");
    click(&mut runner, swatch.center());
    assert_eq!(entry(&runner, "色").text, "00ff00");
}

// 履歴にある色をもう一度選ぶと、その色は履歴に1つだけ残り、先頭に来る。
#[test]
fn a_color_picked_again_moves_to_the_front_of_the_history_once() {
    let mut runner = show();
    let button = picker_button(&runner);
    pick_and_close(&mut runner, button, 1. / 3.);
    pick_and_close(&mut runner, button, 2. / 3.);
    pick_and_close(&mut runner, button, 1. / 3.);

    click(&mut runner, button);

    assert_eq!(history_codes(&runner), ["#00ff00", "#0000ff"]);
}

// 色相の帯のまん中は、シアンに塗られる。
#[test]
fn the_middle_of_the_hue_bar_is_cyan() {
    let mut runner = show();
    let button = picker_button(&runner);
    click(&mut runner, button);
    let hue = panel_part(&runner, HUE).expect("missing the hue bar");

    let [red, green, blue] = painted_color(&mut runner, hue.center());

    assert!(
        red < 40 && green > 215 && blue > 215,
        "{red} {green} {blue}"
    );
}

// プレビューの色を選ぶパネルには、スポイトのボタンがない。HEXの欄はある。
#[test]
fn the_color_panel_of_the_preview_has_no_eyedropper_button() {
    let mut runner = show();
    let button = picker_button(&runner);

    click(&mut runner, button);

    assert!(panel_part(&runner, "HEX").is_some());
    assert!(named_area(&runner, AccessibilityRole::Button, "Eyedropper").is_none());
}

// 色の履歴は、プレビューの窓の中だけにある。新しく開いたプレビューの履歴は、空である。
#[test]
fn a_new_preview_starts_with_an_empty_history() {
    let mut runner = show();
    let button = picker_button(&runner);
    click(&mut runner, button);
    pick_a_third_of_the_hues(&mut runner);
    close_the_panel(&mut runner);
    click(&mut runner, button);
    assert_eq!(history_codes(&runner), ["#00ff00"]);

    let mut next = show();
    click(&mut next, button);

    assert!(panel_part(&next, PANEL).is_some());
    assert!(history_codes(&next).is_empty());
}

// 選択の一覧では、今の項目だけに、色が付く。
#[test]
fn only_the_current_item_of_a_choice_is_marked() {
    let mut runner = show();
    let beside = |area: Area| (area.left - 4., area.center().1);
    let (solid, dashed) = (label_area(&runner, "実線"), label_area(&runner, "破線"));
    assert_eq!(painted_color(&mut runner, beside(solid)), CURRENT_ROW);
    assert_ne!(painted_color(&mut runner, beside(dashed)), CURRENT_ROW);

    click(&mut runner, dashed.center());

    assert_ne!(painted_color(&mut runner, beside(solid)), CURRENT_ROW);
    assert_eq!(painted_color(&mut runner, beside(dashed)), CURRENT_ROW);
}

// APIの確かめは通るが、アプリが描けないSVGは、そのことが絵の所に出る。ほかのときには出ない。
#[test]
fn an_svg_that_the_app_cannot_draw_is_reported_in_the_place_of_the_picture() {
    const MESSAGE: &str = "The app cannot draw this SVG.";
    let mut runner = show();
    assert!(label_areas(&runner, MESSAGE).is_empty());

    retype(&mut runner, "数", "19");

    assert!(label_area(&runner, MESSAGE).right() <= COLUMN_LEFT);
    assert!(picture_area(&runner).is_none());
    assert_eq!(painted_color(&mut runner, (MARGIN - 1., 500.)), FRAME_LINE);
    assert_eq!(
        painted_color(&mut runner, (MARGIN + 576., 500.)),
        FRAME_LINE
    );

    retype(&mut runner, "数", "13");

    assert!(label_areas(&runner, MESSAGE).is_empty());
}

// どのフィールドの名前にも合わないバリデーションエラーは、名前と文が、絵の所に出る。
#[test]
fn a_validation_error_of_an_unknown_field_is_shown_with_its_name_in_the_place_of_the_picture() {
    let mut runner = show();

    retype(&mut runner, "倍率", "4");

    let message = label_area(&runner, "cuont: 名前の違うエラーです。");
    assert!(message.left >= 0. && message.right() <= COLUMN_LEFT);
    assert!(picture_area(&runner).is_none());
}

// ホストが受け取らないバリデーションエラーの並びは、そのことが絵の所に出る。
#[test]
fn validation_errors_that_the_host_refuses_are_reported_in_the_place_of_the_picture() {
    let mut runner = show();

    retype(&mut runner, "数", "11");

    let message = label_area(
        &runner,
        "The app refuses these validation errors: there is none, there are more than 64, or a text is longer than 1024 bytes.",
    );
    assert!(message.right() <= COLUMN_LEFT);
    assert!(label_areas(&runner, "多すぎます。").is_empty());
}

// 文字のないpanicは、その代わりの文が絵の所に出る。
#[test]
fn a_panic_without_a_text_says_so_in_the_place_of_the_picture() {
    let mut runner = show();

    retype(&mut runner, "数", "12");

    let title = label_area(&runner, "The drawing function panicked:");
    assert!(title.bottom() <= label_area(&runner, "(no message)").top);
}

// 長すぎるSVG、入れ子が深すぎるSVG、描く量が多すぎるSVGは、それぞれの文が絵の所に出る。
#[test]
fn an_svg_over_a_limit_of_the_host_is_reported_in_the_place_of_the_picture() {
    let mut runner = show();

    retype(&mut runner, "数", "17");
    let long = label_area(
        &runner,
        "The app refuses this SVG: it is longer than the limit.",
    );
    retype(&mut runner, "数", "18");
    let deep = label_area(
        &runner,
        "The app refuses this SVG: its elements are nested deeper than the limit.",
    );

    retype(&mut runner, "数", "16");
    let heavy = label_area(
        &runner,
        "The app refuses this SVG: it has more to draw than the limit.",
    );

    assert!(
        long.right() <= COLUMN_LEFT && deep.right() <= COLUMN_LEFT && heavy.right() <= COLUMN_LEFT
    );
}

const EXPORT_WINDOW: (f32, f32) = (WINDOW.0, WINDOW.1 * 2.);
const REFUSED: &str = "Do not start with \"/\" or \"-\". Do not use \"..\", \"\\\" or \":\".";
const BUILDING: &str = "Building. The first build can take minutes.";
const WAIT: Duration = Duration::from_secs(10);

struct Fake {
    calls: Receiver<String>,
    results: Sender<Result<PathBuf, String>>,
}

fn plugins() -> PathBuf {
    Path::new("home")
        .join(".sss-zine")
        .join("drawing-functions")
}

fn show_export() -> (TestingRunner, Fake) {
    let (called, calls) = channel();
    let (results, waiting) = channel::<Result<PathBuf, String>>();
    let waiting = Mutex::new(waiting);
    let exporter = Exporter::new(plugins(), move |subfolder| {
        let _ = called.send(subfolder.to_owned());
        let result = waiting.lock().unwrap().recv();
        result.unwrap_or_else(|_| Err("the test ended".to_owned()))
    });
    let runner = show_scaled::<Sample>(EXPORT_WINDOW, 1., Some(exporter));
    (runner, Fake { calls, results })
}

fn export_area(runner: &TestingRunner) -> Area {
    field_area(runner, "Export")
}

fn press_export(runner: &mut TestingRunner) {
    let at = label_area(runner, "Export").center();
    click(runner, at);
}

fn wait_for_label(runner: &mut TestingRunner, text: &str) -> Area {
    let started = Instant::now();
    while label_areas(runner, text).is_empty() && started.elapsed() < WAIT {
        runner.poll(Duration::from_millis(10), Duration::from_millis(50));
    }
    label_area(runner, text)
}

fn assert_no_call(runner: &mut TestingRunner, fake: &Fake) {
    runner.poll(Duration::from_millis(10), Duration::from_millis(100));
    let call = fake.calls.recv_timeout(Duration::from_millis(200));
    assert!(call.is_err(), "the exporter was called with {call:?}");
}

fn in_column(area: &Area) -> bool {
    area.left >= COLUMN_LEFT && area.right() <= WINDOW.0 && area.width > 0. && area.height > 0.
}

// エクスポートの行は、右の列の中で、表示名より上にある。入力欄は空で、「Subfolder」という案内を出し、「Export」のボタンは入力欄の右にある。
#[test]
fn the_export_row_is_above_the_name_inside_the_column_with_the_button_right_of_the_entry() {
    let (runner, _fake) = show_export();

    let row = export_area(&runner);
    let entry = entry(&runner, "Export");
    let button = label_area(&runner, "Export");
    assert!(in_column(&row), "{row:?}");
    assert!(row.bottom() <= label_area(&runner, "Sample").top, "{row:?}");
    assert_eq!(entry.text, "Subfolder");
    assert!(
        in_column(&entry.area) && row.holds(&entry.area),
        "{entry:?}",
        entry = entry.area
    );
    assert!(row.holds(&button), "{button:?}");
    assert!(entry.area.right() <= button.left, "{button:?}");
    assert!(entry.area.width >= 100., "{entry:?}", entry = entry.area);
}

// エクスポートのない画面には、エクスポートの行がない。
#[test]
fn the_screen_without_an_exporter_has_no_export_row() {
    let runner = show();

    assert!(named_area(&runner, AccessibilityRole::Group, "Export").is_none());
    assert!(label_areas(&runner, "Export").is_empty());
}

// 入力欄の下に、コピー先のフォルダーの全体のパスが出る。初めはプラグインのフォルダーで、入力に合わせて変わる。
#[test]
fn the_full_path_of_the_destination_is_under_the_entry_and_follows_the_typed_subfolder() {
    let (mut runner, _fake) = show_export();
    let first = label_area(&runner, &plugins().display().to_string());
    assert!(
        in_column(&first) && export_area(&runner).holds(&first),
        "{first:?}"
    );
    assert!(
        entry(&runner, "Export").area.bottom() <= first.top,
        "{first:?}"
    );

    retype(&mut runner, "Export", "shapes/stars");

    let folder = plugins().join("shapes").join("stars");
    let shown = label_area(&runner, &folder.display().to_string());
    assert!(
        in_column(&shown) && export_area(&runner).holds(&shown),
        "{shown:?}"
    );
    assert!(
        entry(&runner, "Export").area.bottom() <= shown.top,
        "{shown:?}"
    );
    assert!(label_areas(&runner, &plugins().display().to_string()).is_empty());
}

// 断られるエクスポート先では、パスの代わりにエラーの文が出て、ボタンを押しても、エクスポートは呼ばれない。直すと、パスに戻り、ボタンが効く。
#[test]
fn a_refused_destination_shows_an_error_and_its_button_does_not_call_the_exporter() {
    let (mut runner, fake) = show_export();

    retype(&mut runner, "Export", "../stars");

    let error = label_area(&runner, REFUSED);
    assert!(
        in_column(&error) && export_area(&runner).holds(&error),
        "{error:?}"
    );
    assert!(
        entry(&runner, "Export").area.bottom() <= error.top,
        "{error:?}"
    );
    assert!(export_area(&runner).bottom() <= label_area(&runner, "Sample").top);
    press_export(&mut runner);
    assert_no_call(&mut runner, &fake);
    assert!(label_areas(&runner, BUILDING).is_empty());

    retype(&mut runner, "Export", "stars");

    assert!(label_areas(&runner, REFUSED).is_empty());
    label_area(&runner, &plugins().join("stars").display().to_string());
    press_export(&mut runner);
    assert_eq!(fake.calls.recv_timeout(WAIT).unwrap(), "stars");
}

// 「Export」を押すと、入力したサブフォルダーでエクスポートが1回呼ばれ、終わるまでビルド中の文が出る。その間は、ボタンを押しても2回目は始まらない。成功すると、コピーしたファイルの全体のパスが出て、ボタンがまた効く。
#[test]
fn pressing_export_calls_the_exporter_once_and_shows_building_and_then_the_copied_file() {
    let (mut runner, fake) = show_export();
    retype(&mut runner, "Export", "shapes/stars");

    press_export(&mut runner);

    assert_eq!(fake.calls.recv_timeout(WAIT).unwrap(), "shapes/stars");
    let building = wait_for_label(&mut runner, BUILDING);
    assert!(
        in_column(&building) && export_area(&runner).holds(&building),
        "{building:?}"
    );
    press_export(&mut runner);
    assert_no_call(&mut runner, &fake);

    let file = plugins().join("shapes").join("stars").join("sample.wasm");
    fake.results.send(Ok(file.clone())).unwrap();

    let done = wait_for_label(&mut runner, &format!("Exported to {}", file.display()));
    assert!(
        in_column(&done) && export_area(&runner).holds(&done),
        "{done:?}"
    );
    assert!(label_areas(&runner, BUILDING).is_empty());
    assert!(export_area(&runner).bottom() <= label_area(&runner, "Sample").top);
    assert_no_call(&mut runner, &fake);
    press_export(&mut runner);
    assert_eq!(fake.calls.recv_timeout(WAIT).unwrap(), "shapes/stars");
}

// エクスポートが失敗すると、その理由が出る。長い理由は、列の幅の中で折り返す。ボタンは、また効く。
#[test]
fn a_failed_export_shows_its_reason_wrapped_inside_the_column() {
    let (mut runner, fake) = show_export();
    let reason = format!(
        "cargo wasm failed.\n{}",
        "error: could not compile ".repeat(8)
    );

    press_export(&mut runner);
    assert_eq!(fake.calls.recv_timeout(WAIT).unwrap(), "");
    let building = wait_for_label(&mut runner, BUILDING);
    fake.results.send(Err(reason.clone())).unwrap();

    let failed = wait_for_label(&mut runner, &reason);
    assert!(
        in_column(&failed) && export_area(&runner).holds(&failed),
        "{failed:?}"
    );
    assert!(
        failed.height > building.height * 3.,
        "{failed:?} {building:?}"
    );
    assert!(label_areas(&runner, BUILDING).is_empty());
    assert!(export_area(&runner).bottom() <= label_area(&runner, "Sample").top);
    press_export(&mut runner);
    assert_eq!(fake.calls.recv_timeout(WAIT).unwrap(), "");
}

// 画面が描き直される前に「Export」を2回押しても、エクスポートは1回しか始まらない。
#[test]
fn two_presses_before_the_screen_is_drawn_again_start_one_export() {
    let (mut runner, fake) = show_export();
    let at = label_area(&runner, "Export").center();
    let at = (f64::from(at.0), f64::from(at.1));

    for _ in 0..2 {
        runner.press_cursor(at);
        runner.release_cursor(at);
    }
    runner.poll(Duration::from_millis(10), Duration::from_millis(100));

    assert_eq!(fake.calls.recv_timeout(WAIT).unwrap(), "");
    assert_no_call(&mut runner, &fake);
}

// 言語の欄は、始めは英語で、プラグインの欄の名前と確かめのメッセージは英語の文字である。英語の文字のない欄（「数」）は、リストの最初の文字で出る。「Japanese」を押すと、その場で日本語の文字になる。
#[test]
fn the_language_choice_starts_in_english_and_switches_the_texts_of_the_plugin() {
    let mut runner = show();
    retype(&mut runner, "倍率", "0");
    assert!(named_area(&runner, AccessibilityRole::Group, "Language").is_some());
    assert_eq!(label_areas(&runner, "Line").len(), 1);
    assert_eq!(label_areas(&runner, "The scale cannot be 0.").len(), 1);
    assert!(label_areas(&runner, "線").is_empty());
    assert_eq!(label_areas(&runner, "数").len(), 1);

    let japanese = label_area(&runner, "Japanese").center();
    click(&mut runner, japanese);

    assert_eq!(label_areas(&runner, "線").len(), 1);
    assert_eq!(label_areas(&runner, "倍率が0では描けません。").len(), 1);
    assert!(label_areas(&runner, "Line").is_empty());
    assert!(label_areas(&runner, "The scale cannot be 0.").is_empty());

    let english = label_area(&runner, "English").center();
    click(&mut runner, english);

    assert_eq!(label_areas(&runner, "Line").len(), 1);
}

// 言語の欄で「Japanese」を押すと、その場で、描画関数の表示名と解説が日本語の文字になる。「English」を押すと、英語の文字に戻る。
#[test]
fn the_language_choice_switches_the_name_and_the_description_of_the_plugin() {
    let mut runner = show();
    assert_eq!(label_areas(&runner, "Sample").len(), 1);
    assert_eq!(
        label_areas(&runner, "A drawing function for the tests.").len(),
        1
    );
    assert!(label_areas(&runner, "見本").is_empty());

    let japanese = label_area(&runner, "Japanese").center();
    click(&mut runner, japanese);

    assert_eq!(label_areas(&runner, "見本").len(), 1);
    assert_eq!(
        label_areas(&runner, "テストのための描画関数です。").len(),
        1
    );
    assert!(label_areas(&runner, "Sample").is_empty());
    assert!(label_areas(&runner, "A drawing function for the tests.").is_empty());

    let english = label_area(&runner, "English").center();
    click(&mut runner, english);

    assert_eq!(label_areas(&runner, "Sample").len(), 1);
    assert!(label_areas(&runner, "見本").is_empty());
}

// どの入力欄でも、取り消しのキーは、その欄に打った文字を戻し、やり直しのキーは、また進める。やり直しは、Shiftを加えたZでも、Yでも、同じである。
#[test]
fn every_entry_undoes_and_redoes_its_own_characters() {
    let (mut runner, _fake) = show_export();
    for (label, text) in [
        ("数", "7"),
        ("倍率", "2"),
        ("色", "00ff00"),
        ("ゆらぎ", "42"),
        ("Export", "shapes"),
    ] {
        let read = |runner: &TestingRunner| entry_above(runner, label, EXPORT_WINDOW.1).text;
        let before = read(&runner);
        retype_above(&mut runner, label, EXPORT_WINDOW.1, text);
        let after = read(&runner);
        assert_ne!(after, before, "{label}");

        for (letter, shift, expected) in [
            ("z", Modifiers::empty(), &before),
            ("Z", Modifiers::SHIFT, &after),
            ("z", Modifiers::empty(), &before),
            ("y", Modifiers::empty(), &after),
        ] {
            runner.send_event(PlatformEvent::Keyboard {
                name: KeyboardEventName::KeyDown,
                key: Key::Character(letter.to_owned()),
                code: Code::Unidentified,
                modifiers: SHORTCUT_KEY | shift,
            });
            runner.poll(Duration::from_millis(10), Duration::from_millis(100));
            assert_eq!(&read(&runner), expected, "{label} {letter}");
        }
    }
}
