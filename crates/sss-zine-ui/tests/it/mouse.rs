use freya::prelude::*;
use freya_testing::prelude::*;
use tempfile::TempDir;

use super::dragging::{drag, point, send_right_button};
use super::font_size::{file_with_objects, focus_field};
use super::leaving::press_discard;
use super::saving::{FakeDialog, show};
use super::selection::{click_item, frame_areas};
use super::sheet_view::{Area, assert_near, label_area, send_shift, show_sheet};
use super::text::{
    add_sample_text, add_sample_text_without_its_dialog, click, items, press_add_text,
};
use super::typing::{press, shown_texts, type_characters};

fn sheet_with_two_lines(dir: &TempDir, sheet: (u32, u32)) -> TestingRunner {
    let mut runner = show_sheet(dir.path(), (1024., 768.), sheet);
    add_sample_text_without_its_dialog(&mut runner);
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
    add_sample_text_without_its_dialog(&mut runner);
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
    add_sample_text_without_its_dialog(&mut runner);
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

    send_shift(&mut runner, KeyboardEventName::KeyDown, Modifiers::SHIFT);
    let second = second_line_start(&runner);
    click_at(&mut runner, second);
    assert_eq!(shown_texts(&runner)[0].highlights, [(5, 8)]);

    send_shift(&mut runner, KeyboardEventName::KeyUp, Modifiers::SHIFT);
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
    add_sample_text_without_its_dialog(&mut runner);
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
    add_sample_text_without_its_dialog(&mut runner);
    let frame = frame_areas(&runner)[0];
    let from = grab_point(frame);

    drag(&mut runner, from, (from.0 + 40., from.1 + 30.));

    let after = frame_areas(&runner)[0];
    assert!((after.left - (frame.left + 40.)).abs() <= 1.);
    assert!((after.top - (frame.top + 30.)).abs() <= 1.);
}

// 枠の線の外側8pxまでの上では、カーソルが移動の形になる。8pxを少しでも越えると、ふつうの形である。文字の上では、文字の入力の形になる。
#[test]
fn cursor_shows_where_the_text_object_can_be_grabbed() {
    let dir = TempDir::new().unwrap();
    let mut runner = show_sheet(dir.path(), (1024., 768.), (600, 400));
    add_sample_text_without_its_dialog(&mut runner);
    let frame = frame_areas(&runner)[0];
    let x = frame.left + frame.width / 4.;
    let cursor_at = |runner: &mut TestingRunner, at: (f32, f32)| {
        runner.move_cursor(point(at));
        runner.cursor_icon()
    };

    assert_eq!(
        cursor_at(&mut runner, (x, frame.top - 7.5)),
        CursorIcon::Move
    );
    assert_eq!(
        cursor_at(&mut runner, (x, frame.top - 8.5)),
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
    add_sample_text_without_its_dialog(&mut runner);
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
    add_sample_text_without_its_dialog(&mut runner);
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

const OPEN: &str = "開く";

pub(super) fn open_text_object(
    dir: &TempDir,
    frame: (u32, u32, u32, u32),
    text: &str,
) -> TestingRunner {
    let (x, y, width, height) = frame;
    let object = format!(
        r#"{{"type": "text", "x": {x}, "y": {y}, "width": {width}, "height": {height}, "font_size": 32, "text": "{text}"}}"#
    );
    let dialog = FakeDialog::opening(file_with_objects(dir.path(), &object));
    let mut runner = show(dir, &dialog);
    let open = label_area(&runner, |label| label == OPEN).expect("missing the open button");
    click(&mut runner, open.center());
    press_discard(&mut runner);
    runner.sync_and_update();
    runner
}

fn first_line_end(runner: &TestingRunner) -> (f32, f32) {
    let area = text_area(runner);
    (area.left + area.width - 2., area.top + 10.)
}

fn queue_key(runner: &mut TestingRunner, key: NamedKey) {
    runner.send_event(PlatformEvent::Keyboard {
        name: KeyboardEventName::KeyDown,
        key: Key::Named(key),
        code: Code::Unidentified,
        modifiers: Modifiers::default(),
    });
}

fn queue_mouse(runner: &mut TestingRunner, name: MouseEventName, at: (f32, f32)) {
    runner.send_event(PlatformEvent::Mouse {
        name,
        cursor: point(at).into(),
        button: Some(MouseButton::Left),
    });
}

pub(super) fn cursor_at(runner: &mut TestingRunner, at: (f32, f32)) -> CursorIcon {
    runner.move_cursor(point(at));
    runner.cursor_icon()
}

pub(super) fn assert_frame_moved(runner: &mut TestingRunner, from: (f32, f32)) {
    let before = frame_areas(runner)[0];
    drag(runner, from, (from.0 + 20., from.1 + 30.));
    let after = frame_areas(runner)[0];
    assert_near(after.left, before.left + 20.);
    assert_near(after.top, before.top + 30.);
}

// 文字を消すキーと、クリックが同じ回に届いても、クリックは、消す前の文字の位置を使わない。その後に打った文字は、残った文字の後に入る。
#[test]
fn click_in_the_same_batch_as_a_deletion_keeps_the_caret_inside_the_characters() {
    let dir = TempDir::new().unwrap();
    let mut runner = show_sheet(dir.path(), (1024., 768.), (600, 400));
    add_sample_text_without_its_dialog(&mut runner);
    let end = first_line_end(&runner);

    for _ in 0..3 {
        queue_key(&mut runner, NamedKey::Backspace);
    }
    queue_mouse(&mut runner, MouseEventName::MouseDown, end);
    runner.sync_and_update();
    queue_mouse(&mut runner, MouseEventName::MouseUp, end);
    runner.sync_and_update();
    type_characters(&mut runner, "a");

    assert_eq!(shown_texts(&runner)[0].characters, "テa");
}

// 文字を消すキーと、ダブルクリックの2回目が同じ回に届いても、アプリは止まらない。その後に打った文字は、残った文字の後に入る。
#[test]
fn double_click_in_the_same_batch_as_a_deletion_does_not_stop_the_app() {
    let dir = TempDir::new().unwrap();
    let mut runner = show_sheet(dir.path(), (1024., 768.), (600, 400));
    add_sample_text_without_its_dialog(&mut runner);
    let end = first_line_end(&runner);
    click_at(&mut runner, end);

    for _ in 0..3 {
        queue_key(&mut runner, NamedKey::Backspace);
    }
    queue_mouse(&mut runner, MouseEventName::MouseDown, end);
    runner.sync_and_update();
    queue_mouse(&mut runner, MouseEventName::MouseUp, end);
    runner.sync_and_update();
    type_characters(&mut runner, "a");

    assert_eq!(shown_texts(&runner)[0].characters, "テa");
}

// ドラッグの途中で、文字を消すキーと、カーソルの移動が同じ回に届いても、範囲は、消す前の文字の位置を使わない。その後に打った文字は、カーソルの位置に入る。
#[test]
fn drag_in_the_same_batch_as_a_deletion_keeps_the_range_inside_the_characters() {
    let dir = TempDir::new().unwrap();
    let mut runner = show_sheet(dir.path(), (1024., 768.), (600, 400));
    add_sample_text_without_its_dialog(&mut runner);
    let start = first_line_start(&runner);
    let end = first_line_end(&runner);
    runner.press_cursor(point(start));
    runner.sync_and_update();

    for _ in 0..3 {
        queue_key(&mut runner, NamedKey::Delete);
    }
    queue_mouse(&mut runner, MouseEventName::MouseMove, end);
    runner.sync_and_update();
    runner.release_cursor(point(end));
    runner.sync_and_update();
    type_characters(&mut runner, "a");

    assert_eq!(shown_texts(&runner)[0].characters, "aト");
}

// パネルで別のテキストオブジェクトを選んだのと同じ回に、台紙でクリックしても、クリックは、前に選択されていたテキストオブジェクトの文字の位置を使わない。カーソルは、選んだテキストオブジェクトの文字の中にある。
#[test]
fn click_in_the_same_batch_as_selecting_another_text_object_uses_its_own_characters() {
    let dir = TempDir::new().unwrap();
    let mut runner = show_sheet(dir.path(), (1024., 768.), (600, 400));
    add_sample_text_without_its_dialog(&mut runner);
    press_add_text(&mut runner);
    type_characters(&mut runner, "テ");
    click_item(&mut runner, 1);
    let end = first_line_end(&runner);
    let item = items(&runner)[0].area.center();

    queue_mouse(&mut runner, MouseEventName::MouseDown, item);
    runner.sync_and_update();
    queue_mouse(&mut runner, MouseEventName::MouseUp, item);
    queue_mouse(&mut runner, MouseEventName::MouseDown, end);
    runner.sync_and_update();
    queue_mouse(&mut runner, MouseEventName::MouseUp, end);
    runner.sync_and_update();

    let cursors: Vec<_> = shown_texts(&runner)
        .iter()
        .filter_map(|text| text.cursor)
        .collect();
    assert_eq!(cursors, [1]);
}

// 開いたファイルのテキストオブジェクトを、パネルで初めて選んだのと同じ回に、台紙でクリックしても、アプリは止まらない。カーソルは、配置ができるのを待って、クリックした所（文字の前）に置かれる。
#[test]
fn click_in_the_same_batch_as_the_first_selection_does_not_stop_the_app() {
    let dir = TempDir::new().unwrap();
    let mut runner = open_text_object(&dir, (0, 0, 400, 100), "大");
    let at = (text_area(&runner).left + 2., text_area(&runner).top + 10.);
    let item = items(&runner)[0].area.center();

    queue_mouse(&mut runner, MouseEventName::MouseDown, item);
    runner.sync_and_update();
    queue_mouse(&mut runner, MouseEventName::MouseUp, item);
    queue_mouse(&mut runner, MouseEventName::MouseDown, at);
    runner.sync_and_update();
    queue_mouse(&mut runner, MouseEventName::MouseUp, at);
    runner.sync_and_update();

    assert_eq!(shown_texts(&runner)[0].cursor, Some(0));
}

// 枠の下にはみ出した文字をクリックしても、カーソルが、クリックした所に動く。
#[test]
fn click_on_the_characters_below_the_frame_places_the_caret_there() {
    let dir = TempDir::new().unwrap();
    let mut runner = open_text_object(&dir, (100, 100, 300, 40), "一\\n二\\n三");
    click_item(&mut runner, 0);
    let frame = frame_areas(&runner)[0];
    let area = text_area(&runner);
    assert!(area.bottom() > frame.bottom() + 40., "{area:?}");

    click_at(&mut runner, (area.left + 1., area.bottom() - 5.));

    assert_eq!(shown_texts(&runner)[0].cursor, Some(4));
}

// 枠の下に文字がはみ出しているときは、つかめる所は、はみ出した文字の下から8pxまでである。はみ出した文字の上では、カーソルは文字の入力の形である。
#[test]
fn grab_area_below_the_frame_starts_under_the_characters_that_overflow() {
    let dir = TempDir::new().unwrap();
    let mut runner = open_text_object(&dir, (100, 100, 300, 40), "一\\n二\\n三");
    click_item(&mut runner, 0);
    runner.sync_and_update();
    let frame = frame_areas(&runner)[0];
    let area = text_area(&runner);
    let x = frame.left + 20.;

    assert_eq!(
        cursor_at(&mut runner, (x, frame.bottom() + 4.)),
        CursorIcon::Text
    );
    assert_eq!(
        cursor_at(&mut runner, (frame.left - 4., area.bottom() - 4.)),
        CursorIcon::Move
    );
    assert_eq!(
        cursor_at(&mut runner, (x, area.bottom() + 4.)),
        CursorIcon::Move
    );
    assert_frame_moved(&mut runner, (x, area.bottom() + 4.));
}

// 台紙の端にあるテキストオブジェクトも、台紙の外にはみ出した、つかめる所でつかんで動かせる。
#[test]
fn text_object_at_the_sheet_edge_moves_when_grabbed_outside_the_sheet() {
    let dir = TempDir::new().unwrap();
    let mut runner = open_text_object(&dir, (0, 0, 300, 100), "大");
    click_item(&mut runner, 0);
    let frame = frame_areas(&runner)[0];

    assert_frame_moved(&mut runner, (frame.left + 50., frame.top - 4.));
}

// 台紙と同じ大きさのテキストオブジェクトも、台紙の外にはみ出した、つかめる所でつかんで動かせる。
#[test]
fn text_object_as_big_as_the_sheet_moves_when_grabbed_outside_the_sheet() {
    let dir = TempDir::new().unwrap();
    let mut runner = open_text_object(&dir, (0, 0, 600, 400), "大");
    click_item(&mut runner, 0);
    let frame = frame_areas(&runner)[0];
    let at = (frame.left - 4., frame.top + 50.);

    assert_eq!(cursor_at(&mut runner, at), CursorIcon::Move);
    assert_frame_moved(&mut runner, at);
}

// 枠の中で文字のない所の上でも、カーソルは文字の入力の形である。
#[test]
fn cursor_is_the_text_shape_over_the_empty_part_of_the_frame() {
    let dir = TempDir::new().unwrap();
    let mut runner = open_text_object(&dir, (0, 0, 400, 100), "大");
    click_item(&mut runner, 0);
    let frame = frame_areas(&runner)[0];

    assert_eq!(
        cursor_at(&mut runner, (frame.left + 20., frame.top + 80.)),
        CursorIcon::Text
    );
}

// 入力欄にフォーカスがあるときに、枠の中で文字のない所を押しても、フォーカスはテキストオブジェクトに移る。打った文字は、テキストオブジェクトに入る。
#[test]
fn pressing_the_empty_part_of_the_frame_moves_the_focus_to_the_text_object() {
    let dir = TempDir::new().unwrap();
    let mut runner = open_text_object(&dir, (0, 0, 400, 100), "大");
    click_item(&mut runner, 0);
    focus_field(&mut runner);
    let frame = frame_areas(&runner)[0];

    click_at(&mut runner, (frame.left + 20., frame.top + 80.));
    type_characters(&mut runner, "a");

    assert_eq!(shown_texts(&runner)[0].characters, "大a");
}

// テキストオブジェクトでShiftを押し、入力欄に移ってから離すと、その後のクリックは、範囲を伸ばさない。カーソルが、クリックした所に動く。
#[test]
fn shift_released_outside_the_text_object_does_not_extend_the_next_click() {
    let dir = TempDir::new().unwrap();
    let mut runner = show_sheet(dir.path(), (1024., 768.), (600, 400));
    add_sample_text(&mut runner);
    send_shift(&mut runner, KeyboardEventName::KeyDown, Modifiers::SHIFT);
    focus_field(&mut runner);
    send_shift(&mut runner, KeyboardEventName::KeyUp, Modifiers::SHIFT);

    let start = first_line_start(&runner);
    click_at(&mut runner, start);

    let shown = &shown_texts(&runner)[0];
    assert_eq!(shown.cursor, Some(0));
    assert!(shown.highlights.is_empty(), "{:?}", shown.highlights);
}

// 縮めて表示された台紙で、枠の右の、つかめる所より外を、文字の行の高さでクリックすると、テキストオブジェクトをつかまずに、選択が外れる。
#[test]
fn click_right_of_the_grab_area_clears_the_selection_on_a_shrunk_sheet() {
    let dir = TempDir::new().unwrap();
    let mut runner = sheet_with_two_lines(&dir, (2400, 1600));
    let first = first_line_start(&runner);
    click_at(&mut runner, first);
    let frame = frame_areas(&runner)[0];

    click_at(&mut runner, (frame.right() + 12., first.1));

    assert!(frame_areas(&runner).is_empty());
}
