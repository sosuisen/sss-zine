use freya::prelude::*;
use freya_testing::prelude::*;
use tempfile::TempDir;

use super::dragging::{drag, point, send_right_button};
use super::selection::frame_areas;
use super::sheet_view::{Area, assert_near, show_sheet};
use super::text::add_sample_text;
use super::typing::{press, shown_texts, type_characters};

fn sheet_with_two_lines(dir: &TempDir, sheet: (u32, u32)) -> TestingRunner {
    let mut runner = show_sheet(dir.path(), (1024., 768.), sheet);
    add_sample_text(&mut runner);
    press(&mut runner, NamedKey::Enter);
    type_characters(&mut runner, "2行目");
    runner
}

fn text_area(runner: &TestingRunner) -> Area {
    shown_texts(runner)[0].area
}

fn first_line_start(runner: &TestingRunner) -> (f32, f32) {
    let area = text_area(runner);
    (area.left + 1., area.top + area.height / 4.)
}

fn second_line_start(runner: &TestingRunner) -> (f32, f32) {
    let area = text_area(runner);
    (area.left + 1., area.top + area.height * 9. / 10.)
}

fn click_at(runner: &mut TestingRunner, at: (f32, f32)) {
    runner.press_cursor(point(at));
    runner.sync_and_update();
    runner.release_cursor(point(at));
    runner.sync_and_update();
}

fn shift_key(runner: &mut TestingRunner, name: KeyboardEventName) {
    runner.send_event(PlatformEvent::Keyboard {
        name,
        key: Key::Named(NamedKey::Shift),
        code: Code::ShiftLeft,
        modifiers: Modifiers::SHIFT,
    });
    runner.sync_and_update();
}

fn assert_same_area(actual: Area, expected: Area) {
    assert_near(actual.left, expected.left);
    assert_near(actual.top, expected.top);
    assert_near(actual.width, expected.width);
    assert_near(actual.height, expected.height);
}

fn grab_point(frame: Area) -> (f32, f32) {
    (frame.left + frame.width / 4., frame.top - 4.)
}

// 選択されているテキストオブジェクトの文字をクリックすると、カーソルが、クリックした所に動く。行の文字より右をクリックすると、その行の末尾に動く。テキストオブジェクトは動かない。
#[test]
fn click_on_the_selected_text_object_places_the_caret_there() {
    let dir = TempDir::new().unwrap();
    let mut runner = sheet_with_two_lines(&dir, (600, 400));
    let frame = frame_areas(&runner)[0];
    let first = first_line_start(&runner);
    let area = text_area(&runner);

    click_at(&mut runner, (area.left + area.width - 2., first.1));
    assert_eq!(shown_texts(&runner)[0].cursor, Some(4));

    let second = second_line_start(&runner);
    click_at(&mut runner, second);
    assert_eq!(shown_texts(&runner)[0].cursor, Some(5));

    click_at(&mut runner, first);
    assert_eq!(shown_texts(&runner)[0].cursor, Some(0));
    assert_same_area(frame_areas(&runner)[0], frame);
}

// 縮めて表示された台紙でも、クリックした所にカーソルが動く。
#[test]
fn click_places_the_caret_on_a_shrunk_sheet() {
    let dir = TempDir::new().unwrap();
    let mut runner = sheet_with_two_lines(&dir, (2400, 1600));

    let second = second_line_start(&runner);
    click_at(&mut runner, second);
    assert_eq!(shown_texts(&runner)[0].cursor, Some(5));

    let first = first_line_start(&runner);
    click_at(&mut runner, first);
    assert_eq!(shown_texts(&runner)[0].cursor, Some(0));
}

// 文字の上でドラッグすると、ドラッグした範囲の文字が選ばれる。テキストオブジェクトは動かない。
#[test]
fn drag_over_the_characters_selects_a_range() {
    let dir = TempDir::new().unwrap();
    let mut runner = sheet_with_two_lines(&dir, (600, 400));
    let frame = frame_areas(&runner)[0];

    let (from, to) = (first_line_start(&runner), second_line_start(&runner));
    drag(&mut runner, from, to);

    assert_eq!(shown_texts(&runner)[0].highlights, [(0, 5)]);
    assert_same_area(frame_areas(&runner)[0], frame);
}

// 枠の中の、文字のない所でドラッグしても、テキストオブジェクトは動かない。
#[test]
fn drag_in_the_empty_part_of_the_frame_moves_nothing() {
    let dir = TempDir::new().unwrap();
    let mut runner = show_sheet(dir.path(), (1024., 768.), (600, 400));
    add_sample_text(&mut runner);
    let frame = frame_areas(&runner)[0];
    let from = (
        frame.left + frame.width - 20.,
        frame.top + frame.height - 10.,
    );

    drag(&mut runner, from, (from.0 + 25., from.1 + 15.));

    assert_same_area(frame_areas(&runner)[0], frame);
}

// 単語をダブルクリックすると、その単語が選ばれる。
#[test]
fn double_click_selects_a_word() {
    let dir = TempDir::new().unwrap();
    let mut runner = show_sheet(dir.path(), (1024., 768.), (600, 400));
    add_sample_text(&mut runner);
    for _ in 0..4 {
        press(&mut runner, NamedKey::Backspace);
    }
    type_characters(&mut runner, "one two");
    let area = text_area(&runner);
    let at = (area.left + 2., area.top + area.height / 2.);

    click_at(&mut runner, at);
    click_at(&mut runner, at);

    assert_eq!(shown_texts(&runner)[0].highlights, [(0, 3)]);
}

// Shiftを押しながらクリックすると、カーソルから、クリックした所までが選ばれる。Shiftを離した後のクリックは、カーソルを動かすだけである。
#[test]
fn shift_click_extends_the_range_until_shift_is_released() {
    let dir = TempDir::new().unwrap();
    let mut runner = sheet_with_two_lines(&dir, (600, 400));

    shift_key(&mut runner, KeyboardEventName::KeyDown);
    let second = second_line_start(&runner);
    click_at(&mut runner, second);
    assert_eq!(shown_texts(&runner)[0].highlights, [(5, 8)]);

    shift_key(&mut runner, KeyboardEventName::KeyUp);
    let first = first_line_start(&runner);
    click_at(&mut runner, first);
    let text = &shown_texts(&runner)[0];
    assert!(text.highlights.is_empty());
    assert_eq!(text.cursor, Some(0));
}

// 選択されているテキストオブジェクトは、選択の枠の線の外側8pxまでをつかんでドラッグすると動く。選択の枠も一緒に動く。
#[test]
fn text_object_moves_when_its_frame_line_is_grabbed() {
    let dir = TempDir::new().unwrap();
    let mut runner = show_sheet(dir.path(), (1024., 768.), (600, 400));
    add_sample_text(&mut runner);
    let frame = frame_areas(&runner)[0];
    let from = grab_point(frame);

    drag(&mut runner, from, (from.0 + 40., from.1 - 30.));

    let after = frame_areas(&runner)[0];
    assert_near(after.left, frame.left + 40.);
    assert_near(after.top, frame.top - 30.);
    assert_near(text_area(&runner).left, after.left);
}

// 縮めて表示された台紙でも、枠の線をつかむと、テキストオブジェクトはカーソルに付いて動く。
#[test]
fn grabbed_text_object_follows_the_cursor_on_a_shrunk_sheet() {
    let dir = TempDir::new().unwrap();
    let mut runner = show_sheet(dir.path(), (1024., 768.), (2400, 1600));
    add_sample_text(&mut runner);
    let frame = frame_areas(&runner)[0];
    let from = grab_point(frame);

    drag(&mut runner, from, (from.0 + 40., from.1 + 30.));

    let after = frame_areas(&runner)[0];
    assert!((after.left - (frame.left + 40.)).abs() <= 1.);
    assert!((after.top - (frame.top + 30.)).abs() <= 1.);
}

// 枠の線の外側8pxまでの上では、カーソルが移動の形になる。その外では、ふつうの形である。文字の上では、文字の入力の形になる。
#[test]
fn cursor_shows_where_the_text_object_can_be_grabbed() {
    let dir = TempDir::new().unwrap();
    let mut runner = show_sheet(dir.path(), (1024., 768.), (600, 400));
    add_sample_text(&mut runner);
    let frame = frame_areas(&runner)[0];
    let x = frame.left + frame.width / 4.;
    let cursor_at = |runner: &mut TestingRunner, at: (f32, f32)| {
        runner.move_cursor(point(at));
        runner.cursor_icon()
    };

    assert_eq!(
        cursor_at(&mut runner, (x, frame.top - 7.)),
        CursorIcon::Move
    );
    assert_eq!(
        cursor_at(&mut runner, (x, frame.top - 11.)),
        CursorIcon::Default
    );
    assert_eq!(
        cursor_at(
            &mut runner,
            (frame.left + frame.width + 4., frame.top + 20.)
        ),
        CursorIcon::Move
    );
    assert_eq!(
        cursor_at(&mut runner, (x, frame.top + 10.)),
        CursorIcon::Text
    );
}

// 右のボタンで枠の線を押してカーソルを動かしても、テキストオブジェクトは動かない。
#[test]
fn right_button_on_the_frame_line_does_not_move_the_text_object() {
    let dir = TempDir::new().unwrap();
    let mut runner = show_sheet(dir.path(), (1024., 768.), (600, 400));
    add_sample_text(&mut runner);
    let frame = frame_areas(&runner)[0];
    let from = grab_point(frame);
    let to = (from.0 + 40., from.1 + 30.);

    send_right_button(&mut runner, MouseEventName::MouseDown, from);
    runner.move_cursor(point(to));
    runner.sync_and_update();
    send_right_button(&mut runner, MouseEventName::MouseUp, to);

    assert_same_area(frame_areas(&runner)[0], frame);
}

// 縮めて表示された台紙でも、つかめる所は、枠の線の外側8pxまでである。四隅の外側も、つかめる。
#[test]
fn grab_area_is_8px_around_the_frame_on_a_shrunk_sheet() {
    let dir = TempDir::new().unwrap();
    let mut runner = show_sheet(dir.path(), (1024., 768.), (2400, 1600));
    add_sample_text(&mut runner);
    let frame = frame_areas(&runner)[0];
    let (right, bottom) = (frame.right(), frame.bottom());
    let mut cursor_at = |at: (f32, f32)| {
        runner.move_cursor(point(at));
        runner.cursor_icon()
    };

    for at in [
        (frame.left - 6., frame.top - 4.),
        (right + 6., frame.top - 4.),
        (frame.left - 6., bottom + 4.),
        (frame.left + frame.width / 4., bottom + 4.),
        (frame.left - 4., frame.top + frame.height / 4.),
        (right + 4., frame.top + frame.height / 4.),
    ] {
        assert_eq!(cursor_at(at), CursorIcon::Move, "{at:?}");
    }
    for at in [
        (right + 12., frame.top - 4.),
        (frame.left + frame.width / 4., bottom + 12.),
    ] {
        assert_eq!(cursor_at(at), CursorIcon::Default, "{at:?}");
    }
}
