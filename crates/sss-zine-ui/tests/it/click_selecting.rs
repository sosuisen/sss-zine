use freya::prelude::*;
use freya_testing::prelude::*;
use tempfile::TempDir;

use super::SHORTCUT_KEY;
use super::deselecting::button;
use super::dragging::{drag, point, send_right_button};
use super::drawing_menu::{open_menu, role_areas};
use super::exporting::{is_export_menu_open, open_export_menu};
use super::number_sliders::{open_slider, slider_values};
use super::object_opacity::opened;
use super::rotated_objects::text_file;
use super::saving::FakeDialog;
use super::selection::frame_areas;
use super::selection::{click_item, show_caret};
use super::sheet_view::{
    Area, area_of, drop_files, image_areas, label_area, plain_png, scale_label, sheet_area,
    show_sheet, show_sheet_with_dialogs,
};
use super::text::{add_sample_text, add_sample_text_without_its_dialog};
use super::typing::{shown_texts, type_characters};
use super::waiting::settle;
use super::zooming::{press_with_shortcut_key, release_shortcut_key};

const RED: [u8; 3] = [255, 0, 0];
const BLUE: [u8; 3] = [0, 0, 255];
const OBJECTS: &str = "オブジェクト";
const OPACITY: &str = "不透明度";

fn show_two_images(dir: &TempDir) -> TestingRunner {
    let mut runner = show_sheet(dir.path(), (1024., 768.), (600, 400));
    let sheet = sheet_area(&runner);
    let files = [
        plain_png(dir.path(), "red.png", 60, RED),
        plain_png(dir.path(), "blue.png", 60, BLUE),
    ];
    drop_files(
        &mut runner,
        &files[..1],
        (sheet.left + 100., sheet.top + 100.),
    );
    drop_files(
        &mut runner,
        &files[1..],
        (sheet.left + 300., sheet.top + 100.),
    );
    settle(&mut runner);
    runner
}

fn click(runner: &mut TestingRunner, (x, y): (f32, f32)) {
    runner.click_cursor((f64::from(x), f64::from(y)));
    settle(runner);
}

fn assert_selected(runner: &TestingRunner, object: Area) {
    let frames = frame_areas(runner);
    assert_eq!(frames.len(), 1, "{frames:?}");
    let frame = frames[0];
    assert!(
        (frame.center().0 - object.center().0).abs() <= 1.
            && (frame.center().1 - object.center().1).abs() <= 1.,
        "{frame:?} {object:?}"
    );
}

// 台紙の上で、選ばれていないオブジェクトをクリックすると、そのオブジェクトが選ばれる。2枚目が選ばれているときに、1枚目をクリックして確かめる。
#[test]
fn clicking_an_object_on_the_sheet_selects_it() {
    let dir = TempDir::new().unwrap();
    let mut runner = show_two_images(&dir);
    let images = image_areas(&runner);
    assert_selected(&runner, images[1]);

    click(&mut runner, images[0].center());

    assert_selected(&runner, images[0]);
}

// オブジェクトのない台紙の上をクリックすると、選択が外れる。
#[test]
fn clicking_the_sheet_where_no_object_is_clears_the_selection() {
    let dir = TempDir::new().unwrap();
    let mut runner = show_two_images(&dir);
    let sheet = sheet_area(&runner);

    click(&mut runner, (sheet.left + 200., sheet.bottom() - 20.));

    assert!(frame_areas(&runner).is_empty());
    assert!(!button(&runner, "選択解除").is_enabled);
}

// 台紙の外の、台紙のまわりの表示の範囲をクリックすると、選択が外れる。
#[test]
fn clicking_around_the_sheet_clears_the_selection() {
    let dir = TempDir::new().unwrap();
    let mut runner = show_two_images(&dir);
    let sheet = sheet_area(&runner);
    assert!(sheet.left > 20., "{sheet:?}");

    click(&mut runner, (sheet.left / 2., sheet.center().1));

    assert!(frame_areas(&runner).is_empty());
}

// ツールバーとオブジェクトパネルの、ボタンのない所をクリックしても、選択は変わらない。
#[test]
fn clicking_the_toolbar_or_the_panel_keeps_the_selection() {
    let dir = TempDir::new().unwrap();
    let mut runner = show_two_images(&dir);
    let selected = image_areas(&runner)[1];

    let scale = scale_label(&runner).0.center();
    let title = label_area(&runner, |text| text == OBJECTS)
        .unwrap()
        .center();

    click(&mut runner, scale);
    click(&mut runner, title);

    assert_selected(&runner, selected);
}

// 台紙の上に出たダイアログの、欄のない所をクリックしても、選択は変わらない。テキストオブジェクトの書式のダイアログで確かめる。
#[test]
fn clicking_a_dialog_keeps_the_selection() {
    let dir = TempDir::new().unwrap();
    let mut runner = show_sheet(dir.path(), (1024., 768.), (600, 400));
    add_sample_text(&mut runner);
    let selected = frame_areas(&runner)[0];
    let dialog = runner
        .find(|node, element| {
            (element.accessibility().builder.role() == AccessibilityRole::Dialog)
                .then(|| area_of(&node))
        })
        .expect("missing the dialog");

    click(&mut runner, (dialog.left + 3., dialog.bottom() - 3.));

    assert_selected(&runner, selected);
}

fn click_slowly(runner: &mut TestingRunner, at: (f32, f32)) {
    runner.press_cursor(point(at));
    runner.sync_and_update();
    runner.release_cursor(point(at));
    runner.sync_and_update();
}

fn assert_moved(after: Area, before: Area, by: (f32, f32)) {
    assert!(
        (after.left - before.left - by.0).abs() <= 1.
            && (after.top - before.top - by.1).abs() <= 1.,
        "{before:?} {after:?}"
    );
}

fn show_unselected_text(dir: &TempDir) -> TestingRunner {
    let mut runner = show_sheet(dir.path(), (1024., 768.), (600, 400));
    add_sample_text_without_its_dialog(&mut runner);
    let sheet = sheet_area(&runner);
    click(&mut runner, (sheet.left + 5., sheet.bottom() - 5.));
    assert!(frame_areas(&runner).is_empty());
    runner
}

// 選ばれていないオブジェクトを押して、そのままドラッグすると、そのオブジェクトが選ばれ、ドラッグした分だけ動く。選ばれていたオブジェクトは動かない。
#[test]
fn dragging_an_unselected_object_selects_and_moves_it() {
    let dir = TempDir::new().unwrap();
    let mut runner = show_two_images(&dir);
    let [before, other] = [image_areas(&runner)[0], image_areas(&runner)[1]];

    let from = before.center();
    drag(&mut runner, from, (from.0 + 30., from.1 + 20.));

    let after = image_areas(&runner)[0];
    assert_moved(after, before, (30., 20.));
    assert_moved(image_areas(&runner)[1], other, (0., 0.));
    assert_selected(&runner, after);
}

// 選ばれていないテキストオブジェクトをクリックすると、そのテキストオブジェクトが選ばれ、クリックした所にカーソルが置かれる。続けて打った文字は、そこに入る。
#[test]
fn clicking_an_unselected_text_selects_it_and_puts_the_caret_where_clicked() {
    let dir = TempDir::new().unwrap();
    let mut runner = show_unselected_text(&dir);
    let area = shown_texts(&runner)[0].area;

    click_slowly(&mut runner, (area.left + 1., area.center().1));
    type_characters(&mut runner, "a");

    assert_eq!(frame_areas(&runner).len(), 1);
    let text = &shown_texts(&runner)[0];
    assert_eq!(text.characters, "aテキスト");
    assert_eq!(text.cursor, Some(1));
}

// 開いたファイルの、まだ一度も選ばれていないテキストオブジェクトを、押してすぐ離すクリックでも、押した所にカーソルが置かれる。押すと離すが、画面の描き直しの前に、続けて届く場合である。
#[test]
fn quick_click_on_a_text_never_selected_puts_the_caret_where_clicked() {
    let dir = TempDir::new().unwrap();
    let file = text_file(&dir, (40, 40, 400, 80), "");
    let mut runner = opened(&dir, file, &FakeDialog::default());
    assert!(frame_areas(&runner).is_empty());
    let area = shown_texts(&runner)[0].area;

    send_quick_click(&mut runner, (area.left + 1., area.center().1));
    runner.sync_and_update();
    settle(&mut runner);
    type_characters(&mut runner, "a");

    assert_eq!(shown_texts(&runner)[0].characters, "aHHHH");
}

// 選ばれていないテキストオブジェクトを押したあと、カーソルが同じ所で動いたと伝えられても、離せばクリックと同じく、押した所にカーソルが置かれる。
#[test]
fn moving_to_the_pressed_point_still_puts_the_caret_on_release() {
    let dir = TempDir::new().unwrap();
    let mut runner = show_unselected_text(&dir);
    let area = shown_texts(&runner)[0].area;
    let at = (area.left + 1., area.center().1);

    runner.press_cursor(point(at));
    runner.sync_and_update();
    runner.move_cursor(point(at));
    runner.sync_and_update();
    runner.release_cursor(point(at));
    runner.sync_and_update();
    type_characters(&mut runner, "a");

    let text = &shown_texts(&runner)[0];
    assert_eq!(text.characters, "aテキスト");
    assert_moved(text.area, area, (0., 0.));
}

// 選ばれていないテキストオブジェクトを押して、そのままドラッグすると、文字は選ばれずに、テキストオブジェクトが選ばれて、ドラッグした分だけ動く。
#[test]
fn dragging_an_unselected_text_moves_its_frame_without_selecting_characters() {
    let dir = TempDir::new().unwrap();
    let mut runner = show_unselected_text(&dir);
    let before = shown_texts(&runner)[0].area;

    let from = before.center();
    drag(&mut runner, from, (from.0 + 30., from.1 + 20.));

    let text = &shown_texts(&runner)[0];
    assert_moved(text.area, before, (30., 20.));
    assert!(text.highlights.is_empty(), "{:?}", text.highlights);
    assert_eq!(frame_areas(&runner).len(), 1);
}

// 選んでいるオブジェクトの上に、別のオブジェクトが重なっている所を押してドラッグすると、選んでいる下のオブジェクトが動く。上のオブジェクトは動かない。
#[test]
fn dragging_where_another_object_covers_the_selected_one_moves_the_selected_one() {
    let dir = TempDir::new().unwrap();
    let mut runner = show_sheet(dir.path(), (1024., 768.), (600, 400));
    let sheet = sheet_area(&runner);
    let files = [
        plain_png(dir.path(), "red.png", 60, RED),
        plain_png(dir.path(), "blue.png", 60, BLUE),
    ];
    drop_files(
        &mut runner,
        &files[..1],
        (sheet.left + 100., sheet.top + 100.),
    );
    drop_files(
        &mut runner,
        &files[1..],
        (sheet.left + 120., sheet.top + 120.),
    );
    click_item(&mut runner, 1);
    let [lower, upper] = [image_areas(&runner)[0], image_areas(&runner)[1]];
    let overlap = (
        (lower.right() + upper.left) / 2.,
        (lower.bottom() + upper.top) / 2.,
    );
    assert!(lower.contains(overlap) && upper.contains(overlap));

    drag(&mut runner, overlap, (overlap.0 + 30., overlap.1 + 20.));

    assert_moved(image_areas(&runner)[0], lower, (30., 20.));
    assert_moved(image_areas(&runner)[1], upper, (0., 0.));
    assert_selected(&runner, image_areas(&runner)[0]);
}

// 「図形を追加」のメニューが開いているときに、台紙のオブジェクトのない所をクリックすると、メニューが閉じるだけで、選択は変わらない。
#[test]
fn clicking_the_sheet_while_a_menu_is_open_only_closes_the_menu() {
    let dir = TempDir::new().unwrap();
    let mut runner = show_two_images(&dir);
    let selected = image_areas(&runner)[1];
    open_menu(&mut runner);
    assert!(!role_areas(&runner, AccessibilityRole::Menu).is_empty());
    let sheet = sheet_area(&runner);

    click(&mut runner, (sheet.left + 200., sheet.bottom() - 20.));

    assert!(role_areas(&runner, AccessibilityRole::Menu).is_empty());
    assert_selected(&runner, selected);
}

// 書き出しのメニューが開いているときに、台紙の上の選ばれていないオブジェクトをクリックすると、メニューが閉じるだけで、選択は変わらない。台紙のオブジェクトのない所と、台紙のまわりの表示の範囲をクリックしても、同じである。
#[test]
fn clicking_the_sheet_or_around_it_while_the_export_menu_is_open_only_closes_the_menu() {
    let dir = TempDir::new().unwrap();
    let mut runner = show_two_images(&dir);
    let images = image_areas(&runner);
    let sheet = sheet_area(&runner);
    for place in [
        images[0].center(),
        (sheet.left + 200., sheet.bottom() - 20.),
        (sheet.left / 2., sheet.center().1),
    ] {
        open_export_menu(&mut runner);
        assert!(is_export_menu_open(&runner));

        click(&mut runner, place);

        assert!(!is_export_menu_open(&runner), "{place:?}");
        assert_selected(&runner, images[1]);
    }
}

// 不透明度のスライダーが開いているときに、台紙のオブジェクトのない所をクリックすると、スライダーが閉じるだけで、選択は変わらない。
#[test]
fn clicking_the_sheet_while_a_slider_is_open_only_closes_the_slider() {
    let dir = TempDir::new().unwrap();
    let mut runner = show_two_images(&dir);
    let selected = image_areas(&runner)[1];
    open_slider(&mut runner, OPACITY);
    assert!(slider_values(&runner, OPACITY).is_some());
    let sheet = sheet_area(&runner);

    click(&mut runner, (sheet.left + 200., sheet.bottom() - 20.));

    assert!(slider_values(&runner, OPACITY).is_none());
    assert_selected(&runner, selected);
}

// 不透明度のスライダーが開いているときに、台紙のまわりの表示の範囲をクリックすると、スライダーが閉じるだけで、選択は変わらない。
#[test]
fn clicking_around_the_sheet_while_a_slider_is_open_only_closes_the_slider() {
    let dir = TempDir::new().unwrap();
    let mut runner = show_two_images(&dir);
    let selected = image_areas(&runner)[1];
    open_slider(&mut runner, OPACITY);
    assert!(slider_values(&runner, OPACITY).is_some());
    let sheet = sheet_area(&runner);

    click(&mut runner, (sheet.left / 2., sheet.center().1));

    assert!(slider_values(&runner, OPACITY).is_none());
    assert_selected(&runner, selected);
}

fn press_move_release(runner: &mut TestingRunner, from: (f32, f32), by: (f32, f32)) {
    let to = (from.0 + by.0, from.1 + by.1);
    runner.press_cursor(point(from));
    runner.move_cursor(point(to));
    runner.release_cursor(point(to));
    settle(runner);
}

// 画像を押して、画面で4px以内だけ動かして離すと、クリックと同じで、画像は動かない。選ばれていない画像は選ばれ、選ばれている画像は選ばれたままである。
#[test]
fn moving_an_image_by_four_pixels_or_less_does_not_drag_it() {
    let dir = TempDir::new().unwrap();
    let mut runner = show_two_images(&dir);
    let before = image_areas(&runner);

    press_move_release(&mut runner, before[0].center(), (3., 2.));
    press_move_release(&mut runner, before[0].center(), (0., 4.));

    let after = image_areas(&runner);
    assert_moved(after[0], before[0], (0., 0.));
    assert_moved(after[1], before[1], (0., 0.));
    assert_selected(&runner, after[0]);
}

// 画像を押して、画面で4pxを超えて動かすと、ドラッグになり、押した所から動いた分だけ動く。横に動かしても、縦に動かしても、同じである。
#[test]
fn moving_an_image_by_more_than_four_pixels_drags_it_by_the_whole_movement() {
    let dir = TempDir::new().unwrap();
    let mut runner = show_two_images(&dir);
    let before = image_areas(&runner)[1];

    press_move_release(&mut runner, before.center(), (5., 0.));
    let moved = image_areas(&runner)[1].center();
    press_move_release(&mut runner, moved, (0., 5.));

    assert_moved(image_areas(&runner)[1], before, (5., 5.));
}

// 選ばれていないテキストオブジェクトを押して、画面で4px以内だけ動かして離すと、クリックと同じで、枠は動かず、押した所にカーソルが置かれる。
#[test]
fn small_movement_on_an_unselected_text_still_puts_the_caret() {
    let dir = TempDir::new().unwrap();
    let mut runner = show_unselected_text(&dir);
    let area = shown_texts(&runner)[0].area;

    press_move_release(&mut runner, (area.left + 1., area.center().1), (3., 2.));
    type_characters(&mut runner, "a");

    let text = &shown_texts(&runner)[0];
    assert_eq!(text.characters, "aテキスト");
    assert_moved(text.area, area, (0., 0.));
}

// 選ばれているテキストオブジェクトの枠の縁のつかむ所を押して、画面で4px以内だけ動かして離しても、枠は動かず、カーソルも動かない。
#[test]
fn small_movement_on_the_grab_area_of_a_text_moves_nothing() {
    let dir = TempDir::new().unwrap();
    let mut runner = show_sheet(dir.path(), (1024., 768.), (600, 400));
    add_sample_text_without_its_dialog(&mut runner);
    let frame = frame_areas(&runner)[0];
    let cursor = shown_texts(&runner)[0].cursor;

    press_move_release(
        &mut runner,
        (frame.left + frame.width / 4., frame.top - 4.),
        (3., 2.),
    );

    assert_moved(frame_areas(&runner)[0], frame, (0., 0.));
    assert_eq!(shown_texts(&runner)[0].cursor, cursor);
}

fn hanging_off_point(runner: &mut TestingRunner, image: usize) -> (f32, f32) {
    let sheet = sheet_area(runner);
    let from = image_areas(runner)[image].center();
    drag(runner, from, (sheet.left, from.1));
    let area = image_areas(runner)[image];
    assert!(area.left + 10. < sheet.left, "{area:?} {sheet:?}");
    (area.left + 5., area.center().1)
}

// 選んでいる画像の、台紙からはみ出した所をクリックしても、選択は外れない。そこを押してドラッグすると、画像が動く。
#[test]
fn pressing_the_selected_image_outside_the_sheet_keeps_and_drags_it() {
    let dir = TempDir::new().unwrap();
    let mut runner = show_two_images(&dir);
    let outside = hanging_off_point(&mut runner, 1);

    click(&mut runner, outside);
    let before = image_areas(&runner)[1];
    assert_selected(&runner, before);
    drag(&mut runner, outside, (outside.0 + 30., outside.1 + 20.));

    assert_moved(image_areas(&runner)[1], before, (30., 20.));
}

// 選ばれていない画像の、台紙からはみ出した所をクリックすると、その画像は選ばれず、選択が外れる。
#[test]
fn clicking_an_unselected_image_outside_the_sheet_clears_the_selection() {
    let dir = TempDir::new().unwrap();
    let mut runner = show_two_images(&dir);
    let outside = hanging_off_point(&mut runner, 1);
    click_item(&mut runner, 1);
    assert_selected(&runner, image_areas(&runner)[0]);

    click(&mut runner, outside);

    assert!(frame_areas(&runner).is_empty());
}

// 縮めて表示された台紙でも、クリックとみなす4pxは、画面の上の距離である。台紙の上では4pxより長く動いても、画面で4px以内なら、画像は動かない。
#[test]
fn click_slop_is_measured_on_the_screen_on_a_shrunk_sheet() {
    let dir = TempDir::new().unwrap();
    let mut runner = show_sheet(dir.path(), (1024., 768.), (2400, 1600));
    let sheet = sheet_area(&runner);
    let file = plain_png(dir.path(), "red.png", 200, RED);
    drop_files(&mut runner, &[file], sheet.center());
    let before = image_areas(&runner)[0];
    assert!(before.width < 150., "{before:?}");

    press_move_release(&mut runner, before.center(), (3., 2.));

    assert_moved(image_areas(&runner)[0], before, (0., 0.));
}

// 台紙のまわりの表示の範囲を、右のボタンで押しても、選択は外れない。
#[test]
fn right_button_around_the_sheet_keeps_the_selection() {
    let dir = TempDir::new().unwrap();
    let mut runner = show_two_images(&dir);
    let selected = image_areas(&runner)[1];
    let sheet = sheet_area(&runner);
    let around = (sheet.left / 2., sheet.center().1);

    send_right_button(&mut runner, MouseEventName::MouseDown, around);
    send_right_button(&mut runner, MouseEventName::MouseUp, around);
    settle(&mut runner);

    assert_selected(&runner, selected);
}

// 縮めて表示された台紙で、画像の8か所を押して、それぞれ画面でちょうど4px横と縦に動かして離しても、クリックと同じで画像は動かない。台紙の上の距離に直すときの小数の誤差で、ドラッグにならない。
#[test]
fn moving_exactly_four_pixels_on_a_shrunk_sheet_does_not_drag() {
    let dir = TempDir::new().unwrap();
    let mut runner = show_sheet(dir.path(), (1024., 768.), (2400, 1600));
    let sheet = sheet_area(&runner);
    let file = plain_png(dir.path(), "red.png", 200, RED);
    drop_files(&mut runner, &[file], sheet.center());
    let before = image_areas(&runner)[0];

    for step in 0..8u8 {
        let shift = f32::from(step) * 0.37;
        let from = (before.left + 20. + shift, before.top + 20. + shift);
        press_move_release(&mut runner, from, (4., 0.));
        press_move_release(&mut runner, from, (0., 4.));
    }

    assert_moved(image_areas(&runner)[0], before, (0., 0.));
}

fn send_quick_click(runner: &mut TestingRunner, at: (f32, f32)) {
    for name in [MouseEventName::MouseDown, MouseEventName::MouseUp] {
        runner.send_event(PlatformEvent::Mouse {
            name,
            cursor: point(at).into(),
            button: Some(MouseButton::Left),
        });
    }
}

// まだ一度も選ばれていないテキストを押してすぐ離し、画面が描き直される前に台紙の何もない所をクリックして選択を外すと、あとでそのテキストをパネルで選び、ハンドルをクリックしたとき、カーソルは前に押した所ではなく、文字の終わりにある。
#[test]
fn caret_waiting_for_a_text_is_dropped_when_the_selection_is_cleared() {
    let dir = TempDir::new().unwrap();
    let file = text_file(&dir, (40, 40, 400, 80), "");
    let mut runner = opened(&dir, file, &FakeDialog::default());
    let area = shown_texts(&runner)[0].area;
    let sheet = sheet_area(&runner);

    send_quick_click(&mut runner, (area.left + 1., area.center().1));
    send_quick_click(&mut runner, (sheet.left + 5., sheet.bottom() - 5.));
    runner.sync_and_update();
    settle(&mut runner);
    assert!(frame_areas(&runner).is_empty());
    click_item(&mut runner, 0);
    show_caret(&mut runner);

    assert_eq!(shown_texts(&runner)[0].cursor, Some(4));
}

fn zoomed_out_after_selecting_a_text(dir: &TempDir) -> (TestingRunner, (f32, f32)) {
    let file = text_file(dir, (40, 40, 400, 80), "");
    let mut runner = opened(dir, file, &FakeDialog::default());
    let area = shown_texts(&runner)[0].area;
    click_slowly(&mut runner, (area.left + 1., area.center().1));
    let sheet = sheet_area(&runner);
    click(&mut runner, (sheet.left + 5., sheet.bottom() - 5.));
    assert!(frame_areas(&runner).is_empty());
    for _ in 0..2 {
        press_with_shortcut_key(&mut runner, "-");
        release_shortcut_key(&mut runner);
    }
    settle(&mut runner);
    let area = shown_texts(&runner)[0].area;
    (runner, (area.left + area.width * 0.25, area.center().1))
}

// 一度選んだテキストの選択を外し、表示を小さくしてから、そのテキストを押してすぐ離すと、カーソルは、今の表示で押した所に置かれ、続けて打った文字はそこに入る。同じ所をゆっくりクリックしたときと同じ位置である。
#[test]
fn quick_click_after_a_zoom_puts_the_caret_where_a_slow_click_does() {
    let slow_dir = TempDir::new().unwrap();
    let (mut slow, at) = zoomed_out_after_selecting_a_text(&slow_dir);
    click_slowly(&mut slow, at);
    settle(&mut slow);
    let expected = shown_texts(&slow)[0].cursor;
    drop(slow);
    let dir = TempDir::new().unwrap();
    let (mut runner, _) = zoomed_out_after_selecting_a_text(&dir);

    send_quick_click(&mut runner, at);
    runner.sync_and_update();
    settle(&mut runner);
    let cursor = shown_texts(&runner)[0].cursor;
    type_characters(&mut runner, "a");

    let Some(index @ 1..=3) = expected else {
        panic!("{expected:?}");
    };
    assert_eq!(cursor, expected);
    let mut typed = "HHHH".to_owned();
    typed.insert(index, 'a');
    assert_eq!(shown_texts(&runner)[0].characters, typed);
}

// 画面の拡大率が125%と150%のとき、画像を押して、ちょうど4px（125%では5物理px、150%では6物理px）横に動かして離すと、クリックと同じで画像は動かない。押す所は、拡大率で割った値の小数の誤差で、差が4より少し大きくなる所である。
#[test]
fn moving_exactly_four_pixels_on_a_scaled_display_does_not_drag() {
    for (display_scale, from_x, physical) in [(1.25, 638., 5.), (1.5, 763., 6.)] {
        let dir = TempDir::new().unwrap();
        let mut runner = show_sheet_with_dialogs(
            dir.path(),
            (1024. * display_scale, 768. * display_scale),
            (600, 400),
            f64::from(display_scale),
            FakeDialog::default().dialogs(),
        );
        let file = plain_png(dir.path(), "red.png", 300, RED);
        let middle = sheet_area(&runner).center().1;
        drop_files(&mut runner, &[file], (from_x, middle));
        let before = image_areas(&runner)[0];
        assert!(
            before.left < from_x && from_x + physical < before.right(),
            "{before:?}"
        );

        press_move_release(
            &mut runner,
            (from_x, before.center().1.round()),
            (physical, 0.),
        );

        assert_moved(image_areas(&runner)[0], before, (0., 0.));
    }
}

// 選んでいるテキストの先頭にカーソルを置き、表示を小さくするキーと、テキストの中のクリックが、画面の描き直しの前に続けて届いても、クリックは捨てられず、新しい配置ができたあとにカーソルが動く。
#[test]
fn click_on_the_selected_text_right_after_a_zoom_moves_the_caret() {
    let dir = TempDir::new().unwrap();
    let file = text_file(&dir, (40, 40, 400, 80), "");
    let mut runner = opened(&dir, file, &FakeDialog::default());
    let area = shown_texts(&runner)[0].area;
    click_slowly(&mut runner, (area.left + 1., area.center().1));
    settle(&mut runner);
    assert_eq!(shown_texts(&runner)[0].cursor, Some(0));

    runner.send_event(PlatformEvent::Keyboard {
        name: KeyboardEventName::KeyDown,
        key: Key::Character("-".to_owned()),
        code: Code::Unidentified,
        modifiers: SHORTCUT_KEY,
    });
    send_quick_click(&mut runner, area.center());
    runner.sync_and_update();
    release_shortcut_key(&mut runner);
    settle(&mut runner);

    assert_eq!(frame_areas(&runner).len(), 1);
    assert_ne!(shown_texts(&runner)[0].cursor, Some(0));
}
