use std::path::PathBuf;

use freya_testing::prelude::*;
use tempfile::TempDir;

use super::dragging::{drag, point};
use super::format_dialog::close_dialog;
use super::object_opacity::{BACK, Color, Kind, near, opened, rendered};
use super::rotated_objects::{lines_file, text_file, two_color_file};
use super::saving::FakeDialog;
use super::selection::{click_item, frame_areas, show_caret};
use super::sheet_view::{Area, assert_near, painted_color, sheet_area};
use super::text::labelled_areas;
use super::typing::{press, shown_texts};
use super::waiting::wait_for_the_text_focus;
use super::zooming::press_with_shortcut_key;

const SHEET_WIDTH: f32 = 600.;
// The frame is 200x40 with its center at (300, 170). Turned by 90 degrees, it covers x 280..320
// and y 70..270.
pub(super) const FRAME: (i32, i32, u32, u32) = (200, 150, 200, 40);
// The text frame is 300x60 with its center at (300, 200). Turned by 90 degrees, it covers x 270..330
// and y 50..350.
const TEXT_FRAME: (i32, i32, u32, u32) = (150, 170, 300, 60);
const TEXT_CENTER: (f32, f32) = (300., 200.);
const SELECTION: Color = [0, 120, 255];
const TURNED_ONLY: (f32, f32) = (300., 100.);
const UNTURNED_ONLY: (f32, f32) = (220., 170.);

pub(super) struct Screen {
    origin: (f32, f32),
    pub(super) scale: f32,
}

impl Screen {
    pub(super) fn of(runner: &TestingRunner) -> Self {
        let sheet = sheet_area(runner);
        Self {
            origin: (sheet.left, sheet.top),
            scale: sheet.width / SHEET_WIDTH,
        }
    }

    pub(super) fn at(&self, point: (f32, f32)) -> (f32, f32) {
        (
            self.origin.0 + point.0 * self.scale,
            self.origin.1 + point.1 * self.scale,
        )
    }
}

pub(super) fn selected(dir: &TempDir, file: PathBuf) -> TestingRunner {
    let mut runner = opened(dir, file, &FakeDialog::default());
    click_item(&mut runner, 0);
    runner
}

fn dragged_frame(runner: &mut TestingRunner, from: (f32, f32), by: (f32, f32)) -> (Area, Area) {
    let screen = Screen::of(runner);
    let before = frame_areas(runner)[0];
    let from = screen.at(from);
    drag(
        runner,
        from,
        (from.0 + by.0 * screen.scale, from.1 + by.1 * screen.scale),
    );
    click_item(runner, 0);
    (before, frame_areas(runner)[0])
}

// 90度回した画像と描画オブジェクトは、回った形の中を押してドラッグすると、ドラッグした分だけ動く。回す前の枠にだけある所を押しても、動かない。動いたかは、パネルで選び直した枠で確かめる。
#[test]
fn turned_picture_moves_when_dragged_inside_its_turned_shape() {
    for kind in [Kind::Image, Kind::Drawing] {
        let dir = TempDir::new().unwrap();
        let file = two_color_file(&dir, kind, FRAME, r#", "rotation": 90"#);
        let mut runner = selected(&dir, file);
        let scale = Screen::of(&runner).scale;

        let (before, after) = dragged_frame(&mut runner, UNTURNED_ONLY, (20., 30.));
        assert_near(after.left, before.left);
        assert_near(after.top, before.top);

        let (before, after) = dragged_frame(&mut runner, TURNED_ONLY, (20., 30.));
        assert_near(after.left, before.left + 20. * scale);
        assert_near(after.top, before.top + 30. * scale);
    }
}

fn assert_color_at(runner: &mut TestingRunner, at: (f32, f32), expected: Color, case: &str) {
    let actual = painted_color(runner, at);
    assert!(
        near(actual, expected),
        "{case} at {at:?}: {actual:?} is not {expected:?}"
    );
}

// 90度回した画像の選択の枠は、回った枠に沿って描かれ、回す前の枠の線は描かれない。枠の要素は、回った枠を囲む箱に置かれる。
#[test]
fn selection_frame_of_a_turned_image_is_drawn_along_the_turned_frame() {
    let dir = TempDir::new().unwrap();
    let file = two_color_file(&dir, Kind::Image, FRAME, r#", "rotation": 90"#);
    let mut runner = selected(&dir, file);
    let screen = Screen::of(&runner);

    let frame = frame_areas(&runner)[0];
    let (left, top) = screen.at((280., 70.));
    let (right, bottom) = screen.at((320., 270.));
    assert_near(frame.left, left);
    assert_near(frame.top, top);
    assert_near(frame.right(), right);
    assert_near(frame.bottom(), bottom);

    let above_the_top = screen.at((310., 70.));
    let left_of_the_left = screen.at((280., 120.));
    let above_the_unturned_top = screen.at((240., 150.));
    for (at, expected, case) in [
        (
            (above_the_top.0, above_the_top.1 - 1.),
            SELECTION,
            "turned top",
        ),
        (
            (left_of_the_left.0 - 1., left_of_the_left.1),
            SELECTION,
            "turned left",
        ),
        (
            (above_the_unturned_top.0, above_the_unturned_top.1 - 1.),
            BACK,
            "unturned top",
        ),
    ] {
        assert_color_at(&mut runner, at, expected, case);
    }
}

pub(super) fn handle_area(runner: &TestingRunner, name: &str) -> Area {
    labelled_areas(runner, name)
        .into_iter()
        .next()
        .unwrap_or_else(|| panic!("missing the {name}"))
}

// 90度回した画像の8つのハンドルは、回った枠の角と辺の真ん中に置かれる。ハンドルは回らず、8pxの四角のままである。右のハンドルは回った枠の下の辺の真ん中に、左上のハンドルは右上の角に来る。
#[test]
fn handles_of_a_turned_image_are_on_the_turned_frame() {
    let dir = TempDir::new().unwrap();
    let file = two_color_file(&dir, Kind::Image, FRAME, r#", "rotation": 90"#);
    let runner = selected(&dir, file);
    let screen = Screen::of(&runner);

    for (name, expected) in [
        ("左上のハンドル", (320., 70.)),
        ("上のハンドル", (320., 170.)),
        ("右上のハンドル", (320., 270.)),
        ("右のハンドル", (300., 270.)),
        ("右下のハンドル", (280., 270.)),
        ("下のハンドル", (280., 170.)),
        ("左下のハンドル", (280., 70.)),
        ("左のハンドル", (300., 70.)),
    ] {
        let area = handle_area(&runner, name);
        let (x, y) = screen.at(expected);
        assert!(
            (area.center().0 - x).abs() <= 1. && (area.center().1 - y).abs() <= 1.,
            "{name}: {:?} is not {:?}",
            area.center(),
            (x, y)
        );
        assert_near(area.width, 8.);
        assert_near(area.height, 8.);
    }
}

// 回したオブジェクトのハンドルの上のカーソルは、ハンドルを引く向きにいちばん近い形になる。90度では、右のハンドルは上下の形、上のハンドルは左右の形、左上のハンドルは右上と左下の形になる。45度では、右のハンドルは左上と右下の形、上のハンドルは右上と左下の形、左上のハンドルは上下の形、左下のハンドルは左右の形になる。30度では、右のハンドルは、近いほうの左上と右下の形になる。
#[test]
fn cursor_on_a_handle_of_a_turned_image_points_the_nearest_way_it_pulls() {
    for (degrees, name, expected) in [
        (90, "右のハンドル", CursorIcon::NsResize),
        (90, "上のハンドル", CursorIcon::EwResize),
        (90, "左上のハンドル", CursorIcon::NeswResize),
        (45, "右のハンドル", CursorIcon::NwseResize),
        (45, "上のハンドル", CursorIcon::NeswResize),
        (45, "左上のハンドル", CursorIcon::NsResize),
        (45, "左下のハンドル", CursorIcon::EwResize),
        (30, "右のハンドル", CursorIcon::NwseResize),
    ] {
        let dir = TempDir::new().unwrap();
        let extra = format!(r#", "rotation": {degrees}"#);
        let file = two_color_file(&dir, Kind::Image, FRAME, &extra);
        let mut runner = selected(&dir, file);

        runner.move_cursor(point(handle_area(&runner, name).center()));

        assert_eq!(runner.cursor_icon(), expected, "{degrees} {name}");
    }
}

// 90度回した画像の右のハンドルをドラッグしている間は、カーソルがハンドルから外れても、上下の形のままである。
#[test]
fn cursor_keeps_the_turned_resize_shape_while_a_handle_is_dragged() {
    let dir = TempDir::new().unwrap();
    let file = two_color_file(&dir, Kind::Image, FRAME, r#", "rotation": 90"#);
    let mut runner = selected(&dir, file);
    let from = handle_area(&runner, "右のハンドル").center();
    let to = (from.0 + 45., from.1 + 30.);

    runner.press_cursor(point(from));
    runner.move_cursor(point(to));

    assert_eq!(runner.cursor_icon(), CursorIcon::NsResize);
}

pub(super) fn turned(point: (f32, f32), center: (f32, f32), degrees: f32) -> (f32, f32) {
    let (sin, cos) = degrees.to_radians().sin_cos();
    let (dx, dy) = (point.0 - center.0, point.1 - center.1);
    (
        center.0 + dx * cos - dy * sin,
        center.1 + dx * sin + dy * cos,
    )
}

fn selected_text(dir: &TempDir, degrees: i32) -> TestingRunner {
    let file = text_file(dir, TEXT_FRAME, &format!(r#", "rotation": {degrees}"#));
    let mut runner = selected(dir, file);
    show_caret(&mut runner);
    wait_for_the_text_focus(&mut runner);
    runner
}

fn click_on_sheet(runner: &mut TestingRunner, at: (f32, f32)) {
    let at = Screen::of(runner).at(at);
    runner.press_cursor(point(at));
    runner.sync_and_update();
    runner.release_cursor(point(at));
    runner.sync_and_update();
}

// 90度回したテキストオブジェクトの文字を押すと、カーソルが、押した文字の所に動く。カーソルが先頭にあるとき、文字より右に当たる所を押すと末尾に、回す前の枠の左の端に当たる所を押すと先頭に動く。
#[test]
fn click_on_a_turned_text_places_the_caret_where_it_is_pressed() {
    let dir = TempDir::new().unwrap();
    let mut runner = selected_text(&dir, 90);
    press(&mut runner, NamedKey::Home);
    assert_eq!(shown_texts(&runner)[0].cursor, Some(0));

    click_on_sheet(&mut runner, turned((440., 200.), TEXT_CENTER, 90.));
    assert_eq!(shown_texts(&runner)[0].cursor, Some(4));

    click_on_sheet(&mut runner, turned((152., 185.), TEXT_CENTER, 90.));
    assert_eq!(shown_texts(&runner)[0].cursor, Some(0));
}

fn cursor_on_sheet(runner: &mut TestingRunner, at: (f32, f32)) -> CursorIcon {
    let at = Screen::of(runner).at(at);
    runner.move_cursor(point(at));
    runner.cursor_icon()
}

// 90度回したテキストオブジェクトの外側の帯は、回った形にある。回った帯の4つの辺の上では、カーソルが移動の形になる。回す前の帯にだけある所では、ふつうの形である。回った帯をドラッグすると、テキストオブジェクトは、ドラッグした分だけ動く。
#[test]
fn turned_text_is_grabbed_on_its_turned_strips() {
    let dir = TempDir::new().unwrap();
    let mut runner = selected_text(&dir, 90);
    let height = shown_texts(&runner)[0].area.width / Screen::of(&runner).scale;
    let bottom = TEXT_FRAME.1 as f32 + height + 4.;

    for unturned in [(250., 166.), (250., bottom), (146., 220.), (454., 220.)] {
        let at = turned(unturned, TEXT_CENTER, 90.);
        assert_eq!(
            cursor_on_sheet(&mut runner, at),
            CursorIcon::Move,
            "{unturned:?}"
        );
    }
    for at in [(250., 166.), (430., bottom)] {
        assert_eq!(
            cursor_on_sheet(&mut runner, at),
            CursorIcon::Default,
            "{at:?}"
        );
    }

    let scale = Screen::of(&runner).scale;
    let from = turned((250., 166.), TEXT_CENTER, 90.);
    let (before, after) = dragged_frame(&mut runner, from, (20., 30.));
    assert_near(after.left, before.left + 20. * scale);
    assert_near(after.top, before.top + 30. * scale);
}

// 90度回したテキストオブジェクトの行が枠の下にはみ出すとき、帯の下の辺は、はみ出した行の下にある。回した形を囲む箱の高さの所ではない。
#[test]
fn turned_text_is_grabbed_below_its_overflowing_lines() {
    let dir = TempDir::new().unwrap();
    let file = lines_file(&dir, TEXT_FRAME, r#", "rotation": 90"#);
    let mut runner = selected(&dir, file);
    show_caret(&mut runner);
    wait_for_the_text_focus(&mut runner);
    let screen = Screen::of(&runner);
    let text = shown_texts(&runner)[0].area;
    let (height, box_height) = (text.width / screen.scale, text.height / screen.scale);
    assert!(height > TEXT_FRAME.3 as f32 * 2., "{height}");

    let top = TEXT_FRAME.1 as f32;
    let below_the_lines = turned((250., top + height + 4.), TEXT_CENTER, 90.);
    let below_the_box = turned((250., top + box_height + 4.), TEXT_CENTER, 90.);
    assert_eq!(
        cursor_on_sheet(&mut runner, below_the_lines),
        CursorIcon::Move
    );
    assert_eq!(
        cursor_on_sheet(&mut runner, below_the_box),
        CursorIcon::Default
    );
}

// The text frame is 300x60 with its center at (210, 90).
const ANGLED_TEXT_FRAME: (i32, i32, u32, u32) = (60, 60, 300, 60);
const ANGLED_TEXT_CENTER: (f32, f32) = (210., 90.);

fn lines_height(runner: &TestingRunner) -> f32 {
    shown_texts(runner)[0].area.height / Screen::of(runner).scale
}

fn selected_lines(dir: &TempDir, degrees: i32) -> TestingRunner {
    let file = lines_file(
        dir,
        ANGLED_TEXT_FRAME,
        &format!(r#", "rotation": {degrees}"#),
    );
    let mut runner = selected(dir, file);
    show_caret(&mut runner);
    wait_for_the_text_focus(&mut runner);
    runner
}

fn turned_45(unturned: (f32, f32)) -> (f32, f32) {
    turned(unturned, ANGLED_TEXT_CENTER, 45.)
}

fn assert_grabbed_only_on_the_turned_strips(runner: &mut TestingRunner, height: f32) {
    let (left, top) = (ANGLED_TEXT_FRAME.0 as f32, ANGLED_TEXT_FRAME.1 as f32);
    let (right, bottom) = (left + ANGLED_TEXT_FRAME.2 as f32, top + height);
    for unturned in [
        (160., top - 4.),
        (160., bottom + 4.),
        (left - 4., 180.),
        (right + 4., 110.),
    ] {
        assert_eq!(
            cursor_on_sheet(runner, turned_45(unturned)),
            CursorIcon::Move,
            "{unturned:?}"
        );
    }
    for unturned in [(290., 0.), (160., bottom + 20.)] {
        assert_eq!(
            cursor_on_sheet(runner, turned_45(unturned)),
            CursorIcon::Default,
            "{unturned:?}"
        );
    }
}

// 45度回したテキストオブジェクトの行が枠の下にはみ出すとき、回った帯の4つの辺の上では、カーソルが移動の形になる。帯の上の辺と枠を、回った形で囲む箱の中でも、帯の外では、ふつうの形である。下の辺は、はみ出した行の下にある。
#[test]
fn text_turned_at_an_angle_is_grabbed_only_on_its_turned_strips() {
    let upright = TempDir::new().unwrap();
    let height = lines_height(&selected_lines(&upright, 0));
    assert!(height > ANGLED_TEXT_FRAME.3 as f32 * 2., "{height}");
    let dir = TempDir::new().unwrap();
    let mut runner = selected_lines(&dir, 45);

    assert_grabbed_only_on_the_turned_strips(&mut runner, height);
}

// 台紙を縮めて表示しても、45度回したテキストオブジェクトの回った帯は、台紙の上の同じ所にある。
#[test]
fn turned_strips_stay_in_place_on_a_zoomed_sheet() {
    let upright = TempDir::new().unwrap();
    let height = lines_height(&selected_lines(&upright, 0));
    let dir = TempDir::new().unwrap();
    let mut runner = selected_lines(&dir, 45);
    let unzoomed = Screen::of(&runner).scale;

    press_with_shortcut_key(&mut runner, "-");
    runner.sync_and_update();
    assert!(Screen::of(&runner).scale < unzoomed * 0.9);

    assert_grabbed_only_on_the_turned_strips(&mut runner, height);
}

// 45度回したテキストオブジェクトの、枠の下にはみ出した3行目の文字を押すと、カーソルが、3行目の先頭に動く。
#[test]
fn press_on_an_overflowing_line_of_a_turned_text_places_the_caret_there() {
    let upright = TempDir::new().unwrap();
    let height = lines_height(&selected_lines(&upright, 0));
    let dir = TempDir::new().unwrap();
    let mut runner = selected_lines(&dir, 45);
    press(&mut runner, NamedKey::End);
    assert_eq!(shown_texts(&runner)[0].cursor, Some(5));

    let third_line = ANGLED_TEXT_FRAME.1 as f32 + height * 5. / 6.;
    click_on_sheet(&mut runner, turned_45((62., third_line)));

    assert_eq!(shown_texts(&runner)[0].cursor, Some(4));
}

fn color_on_sheet(runner: &mut TestingRunner, at: (f32, f32)) -> Color {
    let at = Screen::of(runner).at(at);
    painted_color(runner, at)
}

fn brightness(color: Color) -> u32 {
    color.iter().map(|&channel| u32::from(channel)).sum()
}

fn darkest_around(runner: &mut TestingRunner, at: (f32, f32)) -> u32 {
    let around: Vec<(f32, f32)> = [-1., 0., 1.]
        .into_iter()
        .flat_map(|dx| [-1., 0., 1.].map(|dy| (at.0 + dx, at.1 + dy)))
        .collect();
    colors_on_sheet(runner, &around)
        .into_iter()
        .map(brightness)
        .min()
        .expect("there are points around")
}

fn is_dark(color: Color) -> bool {
    color.iter().all(|&channel| channel < 100)
}

fn colors_on_sheet(runner: &mut TestingRunner, points: &[(f32, f32)]) -> Vec<Color> {
    let screen = Screen::of(runner);
    let picture = rendered(runner);
    points
        .iter()
        .map(|&at| {
            let at = screen.at(at);
            picture.get_pixel(at.0 as u32, at.1 as u32).0
        })
        .collect()
}

fn caret_point_at_the_head() -> (f32, f32) {
    let dir = TempDir::new().unwrap();
    let mut runner = selected_text(&dir, 0);
    let (left, top) = (TEXT_FRAME.0 as f32, TEXT_FRAME.1 as f32);
    let column: Vec<(f32, f32)> = (0..TEXT_FRAME.3)
        .flat_map(|y| [0.5, 1.5].map(|x| (left + x, top + y as f32 + 0.5)))
        .collect();
    press(&mut runner, NamedKey::End);
    let without = colors_on_sheet(&mut runner, &column);
    press(&mut runner, NamedKey::Home);
    let with = colors_on_sheet(&mut runner, &column);
    column
        .iter()
        .zip(without.iter().zip(with))
        .find(|(_, (without, with))| !is_dark(**without) && is_dark(*with))
        .map(|(&at, _)| at)
        .expect("the caret at the head is drawn on the left edge of the frame")
}

// 回したテキストオブジェクトのカーソルは、文字と一緒に回って描かれる。回さないテキストで先頭のカーソルが描かれる所を、90度でも-30度でも回した所が、先頭のカーソルで暗くなり、カーソルを末尾に動かすと明るくなる。
#[test]
fn caret_of_a_turned_text_is_drawn_turned() {
    let on_the_caret = caret_point_at_the_head();
    for degrees in [90, -30] {
        let dir = TempDir::new().unwrap();
        let mut runner = selected_text(&dir, degrees);
        let turned_caret = turned(on_the_caret, TEXT_CENTER, degrees as f32);

        press(&mut runner, NamedKey::Home);
        let with = darkest_around(&mut runner, turned_caret);
        press(&mut runner, NamedKey::End);
        let without = darkest_around(&mut runner, turned_caret);

        assert!(with + 150 < without, "{degrees}: {with} {without}");
    }
}

// 90度回したテキストオブジェクトの選択の範囲は、文字と一緒に回って描かれる。すべてを選ぶと、回した行の中の、文字のない所の色が変わる。回す前の行にだけある所の色は、変わらない。
#[test]
fn selection_of_a_turned_text_is_drawn_turned() {
    let dir = TempDir::new().unwrap();
    let mut runner = selected_text(&dir, 90);
    press(&mut runner, NamedKey::End);
    let in_the_line = turned((220., 174.), TEXT_CENTER, 90.);
    let unturned_line = (220., 174.);
    let before = (
        color_on_sheet(&mut runner, in_the_line),
        color_on_sheet(&mut runner, unturned_line),
    );

    press_with_shortcut_key(&mut runner, "a");
    runner.sync_and_update();

    assert_eq!(shown_texts(&runner)[0].highlights, vec![(0, 4)]);
    assert_ne!(color_on_sheet(&mut runner, in_the_line), before.0);
    assert_eq!(color_on_sheet(&mut runner, unturned_line), before.1);
}

fn drag_on_sheet(runner: &mut TestingRunner, from: (f32, f32), to: (f32, f32)) {
    let screen = Screen::of(runner);
    let (from, to) = (point(screen.at(from)), point(screen.at(to)));
    runner.press_cursor(from);
    runner.sync_and_update();
    runner.move_cursor(to);
    runner.sync_and_update();
    runner.release_cursor(to);
    runner.sync_and_update();
}

// 回したテキストオブジェクトの文字をドラッグすると、ドラッグした所の文字が選ばれる。-30度で、縮めた台紙でも、回さないテキストを同じ所でドラッグしたときと、同じ文字が選ばれる。
#[test]
fn drag_on_a_turned_text_selects_the_characters_it_passes() {
    let (from, to) = ((160., 200.), (226., 200.));
    let upright = TempDir::new().unwrap();
    let mut runner = selected_text(&upright, 0);
    press(&mut runner, NamedKey::End);
    drag_on_sheet(&mut runner, from, to);
    let expected = shown_texts(&runner)[0].highlights.clone();
    assert!(
        matches!(expected[..], [(0, end)] if 0 < end && end < 4),
        "{expected:?}"
    );

    let dir = TempDir::new().unwrap();
    let mut runner = selected_text(&dir, -30);
    press(&mut runner, NamedKey::End);
    let unzoomed = Screen::of(&runner).scale;
    press_with_shortcut_key(&mut runner, "-");
    runner.sync_and_update();
    assert!(Screen::of(&runner).scale < unzoomed * 0.9);
    drag_on_sheet(
        &mut runner,
        turned(from, TEXT_CENTER, -30.),
        turned(to, TEXT_CENTER, -30.),
    );

    assert_eq!(shown_texts(&runner)[0].highlights, expected);
}

fn selected_text_with(dir: &TempDir, file: PathBuf) -> TestingRunner {
    let mut runner = selected(dir, file);
    show_caret(&mut runner);
    wait_for_the_text_focus(&mut runner);
    close_dialog(&mut runner);
    runner
}

// 左右反転したテキストオブジェクトを押すと、カーソルが、押した所に描かれた文字の所に動く。鏡に映った先頭の文字がある、枠の右の端の近くを押すと先頭に、枠の左の端の近くを押すと末尾に動く。
#[test]
fn click_on_a_text_flipped_horizontally_places_the_caret_where_it_is_pressed() {
    let dir = TempDir::new().unwrap();
    let file = text_file(&dir, TEXT_FRAME, r#", "flip_horizontal": true"#);
    let mut runner = selected_text_with(&dir, file);
    press(&mut runner, NamedKey::End);

    click_on_sheet(&mut runner, (440., 200.));
    assert_eq!(shown_texts(&runner)[0].cursor, Some(0));

    click_on_sheet(&mut runner, (160., 200.));
    assert_eq!(shown_texts(&runner)[0].cursor, Some(4));
}

// 上下反転したテキストオブジェクトを押すと、カーソルが、押した所に描かれた行に動く。3行のテキストで、鏡に映った1行目がある、枠の下の端の近くを押すと先頭に、枠の上の端の近くを押すと3行目の頭に動く。
#[test]
fn click_on_a_text_flipped_vertically_places_the_caret_in_the_line_pressed() {
    let dir = TempDir::new().unwrap();
    let file = lines_file(&dir, (150, 100, 300, 200), r#", "flip_vertical": true"#);
    let mut runner = selected_text_with(&dir, file);
    press(&mut runner, NamedKey::End);

    click_on_sheet(&mut runner, (160., 290.));
    assert_eq!(shown_texts(&runner)[0].cursor, Some(0));

    click_on_sheet(&mut runner, (160., 135.));
    assert_eq!(shown_texts(&runner)[0].cursor, Some(4));
}

// 左右反転したテキストオブジェクトの文字をドラッグすると、ドラッグした所に描かれた文字が選ばれる。鏡に映った先頭の文字がある枠の右の端の近くから、少し左までドラッグすると、先頭からの文字が選ばれる。末尾までは選ばれない。
#[test]
fn drag_on_a_text_flipped_horizontally_selects_the_characters_it_passes() {
    let dir = TempDir::new().unwrap();
    let file = text_file(&dir, TEXT_FRAME, r#", "flip_horizontal": true"#);
    let mut runner = selected_text_with(&dir, file);
    press(&mut runner, NamedKey::End);

    drag_on_sheet(&mut runner, (440., 200.), (400., 200.));

    let highlights = shown_texts(&runner)[0].highlights.clone();
    assert!(
        matches!(highlights.as_slice(), [(0, end)] if (1..4).contains(end)),
        "{highlights:?}"
    );
}
