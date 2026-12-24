use std::path::PathBuf;

use image::RgbImage;

use freya::prelude::*;
use freya_testing::prelude::*;
use tempfile::TempDir;

use super::SHORTCUT_KEY;
use super::format_dialog::close_dialog;
use super::object_opacity::{opened, png_bytes, rendered, zine};
use super::opening::press_open;
use super::saving::FakeDialog;
use super::sheet_view::{area_of, assert_near, send_shift, sheet_area, show_sheet_with_dialogs};
use super::text::{click, text_areas};
use super::typing::{compose, compose_with_focus, press, type_characters};
use super::vertical_text::{
    FONT_SIZE, FRAME, Ink, PITCH, WINDOW, cell_rows, column_end, editing_at, editing_with,
    first_column, frame_right, frame_top, ink_in, inked, is_highlight, on_screen, press_with_shift,
    screen_box, screen_ink, screen_inked, second_column, sheet_picture, text_of,
    upper_part_of_cell, vertical_file,
};
use super::waiting::settle;
use super::zooming::press_with_shortcut_key;

const DISPLAY: f32 = 1.5;
const EIGHT: &str = "一二三四五六七八";

fn opened_on_display(text: &str, extra: &str, display: f32) -> (TempDir, TestingRunner) {
    let dir = TempDir::new().unwrap();
    let dialog = FakeDialog::opening(vertical_file(&dir, text, extra));
    let mut runner = show_sheet_with_dialogs(
        dir.path(),
        (WINDOW.0 * display, WINDOW.1 * display),
        (600, 400),
        f64::from(display),
        dialog.dialogs(),
    );
    press_open(&mut runner);
    (dir, runner)
}

fn scaled(text: &str, extra: &str) -> (TempDir, TestingRunner) {
    let (dir, mut runner) = opened_on_display(text, extra, DISPLAY);
    press_with_shortcut_key(&mut runner, "-");
    (dir, runner)
}

fn scaled_editing(text: &str, point: (f32, f32)) -> (TempDir, TestingRunner) {
    let (dir, mut runner) = scaled(text, "");
    let at = on_screen(&runner, point);
    click(&mut runner, at);
    close_dialog(&mut runner);
    (dir, runner)
}

fn is_red([red, green, blue]: [u8; 3]) -> bool {
    red > 200 && green < 80 && blue < 80
}

fn is_blue([red, green, blue]: [u8; 3]) -> bool {
    blue > 200 && red < 80 && green < 80
}

fn is_blue_tinted([_, _, blue]: [u8; 3]) -> bool {
    blue > 70
}

fn around_the_frame() -> (f32, f32, f32, f32) {
    (
        FRAME.0 as f32 - 40.,
        frame_top() - 20.,
        frame_right() + 40.,
        frame_top() + FRAME.3 as f32 + 20.,
    )
}

fn input_area(runner: &TestingRunner) -> super::sheet_view::Area {
    runner.find_many(|node, element| {
        (element.accessibility().builder.role() == AccessibilityRole::MultilineTextInput)
            .then(|| area_of(&node))
    })[0]
}

// 画面の倍率が1.5で、台紙を75%で表示していても、折り返した列の字をクリックすると、その字の前にカーソルが置かれる。
#[test]
fn clicking_a_wrapped_character_of_a_vertical_text_works_on_a_scaled_display() {
    let (_dir, mut runner) = scaled_editing(EIGHT, upper_part_of_cell(second_column(), 1.));

    type_characters(&mut runner, "〇");

    assert_eq!(text_of(&runner), "一二三四五六七〇八");
}

// 画面の倍率が1.5で、台紙を75%で表示していても、最初の列の左の端の近くをクリックすると、その列の字の前にカーソルが置かれる。
#[test]
fn clicking_near_the_left_edge_of_the_first_column_works_on_a_scaled_display() {
    let point = (
        FRAME.0 as f32 + 76.,
        upper_part_of_cell(first_column(), 1.).1,
    );
    let (_dir, mut runner) = scaled_editing(EIGHT, point);

    type_characters(&mut runner, "〇");

    assert_eq!(text_of(&runner), "一〇二三四五六七八");
}

// 画面の倍率が1.5で、台紙を75%で表示していても、縦書きのテキストの枠は、同じ倍率で縮んで、台紙の上の同じ所に置かれる。
#[test]
fn frame_of_a_vertical_text_shrinks_with_the_sheet_on_a_scaled_display() {
    let (_dir, runner) = scaled(EIGHT, "");
    let sheet = sheet_area(&runner);
    let scale = sheet.width / 600.;

    let frame = text_areas(&runner)[0];

    assert_near(scale, DISPLAY * 0.75);
    assert_near(frame.left, sheet.left + FRAME.0 as f32 * scale);
    assert_near(frame.top, sheet.top + FRAME.1 as f32 * scale);
    assert_near(frame.width, FRAME.2 as f32 * scale);
    assert_near(frame.height, FRAME.3 as f32 * scale);
}

// 画面の倍率が2のとき、カーソルの横棒は、字の境目を中心に、上と下へ同じ太さで描かれる。
#[test]
fn caret_of_a_vertical_text_is_centered_on_the_boundary_of_characters() {
    let (_dir, mut runner) = opened_on_display(EIGHT, "", 2.);
    let at = on_screen(&runner, upper_part_of_cell(second_column(), 3.));
    click(&mut runner, at);
    close_dialog(&mut runner);
    let end = frame_top() + FONT_SIZE * 2.;
    let boundary = on_screen(&runner, (second_column(), end)).1;
    let from = on_screen(&runner, (second_column(), end - 4.));

    let picture = rendered(&mut runner);
    let paper = paper_red(&runner, &picture);

    let (thickness, center) = weighted_center(&picture, paper, from, (0, 1), 16);

    assert!((thickness - 4.).abs() <= 0.25, "{thickness}");
    assert!((center - boundary).abs() <= 0.5, "{center} {boundary}");
}

// 画面の倍率が1.5で、台紙を75%で表示していても、カーソルは、挿入する位置に、細い横棒で描かれる。
#[test]
fn caret_of_a_vertical_text_is_a_thin_bar_on_a_scaled_display() {
    let (_dir, mut runner) = scaled_editing(EIGHT, upper_part_of_cell(second_column(), 3.));
    let end = frame_top() + FONT_SIZE * 2.;

    let (left, right) = second_column_box();

    let caret = screen_ink(&mut runner, (left, end - 0.5, right, end + 1.)).expect("no caret");
    let below = screen_ink(&mut runner, (left, end + 2.5, right, end + FONT_SIZE / 4.));

    assert!(caret.width() > FONT_SIZE * 0.9, "{caret:?}");
    assert!(below.is_none(), "{below:?}");
}

// 画面の倍率が1.5で、台紙を75%で表示していても、2つの列にまたがる選択は、選んだ字のところに、列ごとの四角で描かれる。
#[test]
fn selection_of_a_vertical_text_is_drawn_in_place_on_a_scaled_display() {
    let (_dir, mut runner) = scaled_editing(EIGHT, upper_part_of_cell(first_column(), 4.));
    for _ in 0..3 {
        press_with_shift(&mut runner, NamedKey::ArrowDown);
    }
    let column = |(left, right): (f32, f32)| (left, frame_top() + 2., right, column_end() - 2.);

    let first = screen_box(
        &mut runner,
        column((frame_right() - PITCH + 2., frame_right() - 2.)),
        is_highlight,
    )
    .expect("no box in the first column");
    let second = screen_box(&mut runner, column(second_column_box()), is_highlight)
        .expect("no box in the second column");

    assert!(
        (first.top - (frame_top() + FONT_SIZE * 4.)).abs() <= 1.5,
        "{first:?}"
    );
    assert!(
        first.bottom >= frame_top() + FONT_SIZE * 6. - 3.,
        "{first:?}"
    );
    assert!(second.bottom <= frame_top() + FONT_SIZE + 1., "{second:?}");
}

fn second_column_box() -> (f32, f32) {
    (frame_right() - PITCH * 2. + 2., frame_right() - PITCH - 2.)
}

// 画面の倍率が1.5で、台紙を75%で表示していても、IMEの位置になる入力の部品は、カーソルのある列の左の端のすぐ外に、カーソルの高さで置かれる。
#[test]
fn input_part_for_the_ime_sits_left_of_the_caret_column_on_a_scaled_display() {
    let (_dir, mut runner) = scaled_editing(EIGHT, upper_part_of_cell(first_column(), 1.));
    let sheet = sheet_area(&runner);
    let scale = sheet.width / 600.;
    let boundary = frame_top() + FONT_SIZE;
    let caret = screen_ink(
        &mut runner,
        (
            frame_right() - FONT_SIZE * 2.,
            boundary - 1.,
            frame_right(),
            boundary + 1.,
        ),
    )
    .expect("no caret");

    let input = input_area(&runner);

    let caret_left = sheet.left + caret.left * scale;
    assert!(input.right() <= caret_left + 0.5, "{input:?} {caret_left}");
    assert!(input.right() >= caret_left - 2.5, "{input:?} {caret_left}");
    assert_near(input.top, sheet.top + boundary * scale);
    assert_near(input.height, FONT_SIZE * scale);
}

// 画面の倍率が1.5で、台紙を75%で表示していても、カーソルの横棒の太さは、画面の3pxになる。
#[test]
fn caret_of_a_vertical_text_is_three_pixels_thick_on_a_scaled_display() {
    let (_dir, mut runner) = scaled_editing(EIGHT, upper_part_of_cell(second_column(), 3.));
    let end = frame_top() + FONT_SIZE * 2.;
    let from = on_screen(&runner, (second_column(), end - 3.));

    let picture = rendered(&mut runner);
    let paper = paper_red(&runner, &picture);

    let thickness = weighted_center(&picture, paper, from, (0, 1), 12).0;

    assert!((thickness - 3.).abs() <= 0.25, "{thickness}");
}

// 画面の倍率が1.5で、台紙を75%で表示していても、変換中の字の線は、列の中心から半字ぶん右に、画面の1.5pxの太さで引かれる。
#[test]
fn composing_line_is_thin_and_sits_right_of_its_cell_on_a_scaled_display() {
    let (_dir, mut runner) = scaled_editing(EIGHT, upper_part_of_cell(first_column(), 1.));
    compose(&mut runner, "・");
    let edge = on_screen(&runner, (first_column() + FONT_SIZE / 2., 0.)).0;

    let line = line_right_of_cell(&mut runner, 1.);

    assert!((line.0 - 1.5).abs() <= 0.25, "{line:?}");
    assert!((line.1 - (edge + 0.75)).abs() <= 1., "{line:?} {edge}");
}

// 画面の倍率が1.5で、台紙を75%で表示していても、変換中の字のうち、注目している文節の線は画面の3px、残りの線は1.5pxの太さで、字の右に引かれる。
#[test]
fn line_of_the_focused_clause_is_thick_in_a_vertical_text_on_a_scaled_display() {
    let (_dir, mut runner) = scaled_editing(EIGHT, upper_part_of_cell(first_column(), 1.));
    let edge = on_screen(&runner, (first_column() + FONT_SIZE / 2., 0.)).0;

    compose_with_focus(&mut runner, "・・・", Some((3, 6)));

    let before = line_right_of_cell(&mut runner, 1.);
    let focused = line_right_of_cell(&mut runner, 2.);
    let after = line_right_of_cell(&mut runner, 3.);
    assert!((before.0 - 1.5).abs() <= 0.25, "{before:?}");
    assert!((focused.0 - 3.).abs() <= 0.25, "{focused:?}");
    assert!((focused.1 - (edge + 1.5)).abs() <= 1., "{focused:?} {edge}");
    assert!((after.0 - 1.5).abs() <= 0.25, "{after:?}");
}

fn line_right_of_cell(runner: &mut TestingRunner, index: f32) -> (f32, f32) {
    let picture = rendered(runner);
    let paper = paper_red(runner, &picture);
    let y = frame_top() + FONT_SIZE * index + 6.;
    let from = on_screen(runner, (first_column() + 10., y));
    let to = on_screen(runner, (frame_right() - 2., y));
    weighted_center(&picture, paper, from, (1, 0), (to.0 - from.0) as u32)
}

pub(super) fn paper_red(runner: &TestingRunner, picture: &RgbImage) -> f32 {
    let at = on_screen(runner, (50., 50.));
    f32::from(picture.get_pixel(at.0 as u32, at.1 as u32).0[0])
}

pub(super) fn weighted_center(
    picture: &RgbImage,
    background: f32,
    from: (f32, f32),
    step: (i32, i32),
    count: u32,
) -> (f32, f32) {
    let (total, weighted) = (1..=count)
        .map(|n| {
            let at = (
                from.0 + (step.0 * n as i32) as f32,
                from.1 + (step.1 * n as i32) as f32,
            );
            let red = picture.get_pixel(at.0 as u32, at.1 as u32).0[0] as f32;
            let place = if step.0 == 0 { at.1 } else { at.0 };
            (
                ((background - red) / background).max(0.),
                place.floor() + 0.5,
            )
        })
        .fold((0., 0.), |(total, weighted), (dark, place)| {
            (total + dark, weighted + dark * place)
        });
    (total, weighted / total)
}

// 画面の倍率が1.5で、台紙を75%で表示していても、縦書きのテキストの影は、フォントサイズに対する割合だけずれて描かれる。
#[test]
fn shadow_of_a_vertical_text_is_offset_by_its_share_on_a_scaled_display() {
    let (_dir, mut runner) = scaled(
        "口",
        r##", "color": "#ff0000", "shadow": true, "shadow_x": 20, "shadow_y": 20, "shadow_blur": 0, "shadow_color": "#0000ff""##,
    );

    let letter = screen_box(&mut runner, around_the_frame(), is_red).expect("no red letter");
    let shadow = screen_box(&mut runner, around_the_frame(), is_blue).expect("no blue shadow");

    let offset = FONT_SIZE * 0.2;
    assert!(
        (shadow.right - letter.right - offset).abs() <= 1.5,
        "{letter:?} {shadow:?}"
    );
    assert!(
        (shadow.bottom - letter.bottom - offset).abs() <= 1.5,
        "{letter:?} {shadow:?}"
    );
}

fn blurred_width(runner: &mut TestingRunner) -> f32 {
    screen_box(runner, around_the_frame(), is_blue_tinted)
        .expect("no shadow")
        .width()
}

// 画面の倍率が1.5で、台紙を75%で表示していても、影のぼかしの広がりは、台紙の上で同じ長さである。
#[test]
fn shadow_blur_of_a_vertical_text_keeps_its_spread_on_a_scaled_display() {
    let extra = r##", "shadow": true, "shadow_x": 0, "shadow_y": 0, "shadow_blur": 20, "shadow_color": "#0000ff""##;
    let dir = TempDir::new().unwrap();
    let mut plain = opened(
        &dir,
        vertical_file(&dir, "口", extra),
        &FakeDialog::default(),
    );
    let (_dir, mut scaled_runner) = scaled("口", extra);

    let expected = blurred_width(&mut plain);
    let width = blurred_width(&mut scaled_runner);

    assert!((width - expected).abs() <= 3., "{expected} {width}");
}

// 画面の倍率が1.5で、台紙を75%で表示していても、字間を50%にした縦書きのテキストの2字目は、1字目からフォントサイズの1.5倍だけ下に描かれる。
#[test]
fn letter_spacing_of_a_vertical_text_keeps_its_length_on_a_scaled_display() {
    let (_dir, mut runner) = scaled("一一", r#", "letter_spacing": 50"#);
    let column = (frame_right() - FONT_SIZE * 2., frame_right());

    let first = screen_inked(
        &mut runner,
        (column.0, frame_top(), column.1, frame_top() + FONT_SIZE),
        "no first character",
    );
    let second = screen_inked(
        &mut runner,
        (
            column.0,
            frame_top() + FONT_SIZE,
            column.1,
            frame_top() + FONT_SIZE * 2.5,
        ),
        "no second character",
    );

    assert!(
        (second.top - first.top - FONT_SIZE * 1.5).abs() <= 1.5,
        "{first:?} {second:?}"
    );
}

fn stacked(dir: &TempDir, text_on_top: bool) -> PathBuf {
    let text = format!(
        r#"{{"type": "text", "x": {}, "y": {}, "width": {}, "height": {}, "font_size": {FONT_SIZE}, "writing_mode": "vertical-rl", "text": "一二三"}}"#,
        FRAME.0, FRAME.1, FRAME.2, FRAME.3
    );
    let image = r#"{"type": "image", "x": 360, "y": 20, "width": 160, "height": 360, "file": "images/1.png", "name": "white.png"}"#.to_owned();
    let objects = if text_on_top {
        [image, text]
    } else {
        [text, image]
    };
    zine(
        dir.path(),
        "",
        &objects,
        &[("images/1.png", png_bytes([255, 255, 255]))],
    )
}

// 縦書きのテキストは、重ねる順のとおりに描かれる。上にあれば画像の上に見え、下にあれば画像に隠れる。
#[test]
fn vertical_text_is_drawn_in_its_stacking_order() {
    for (text_on_top, is_seen) in [(true, true), (false, false)] {
        let dir = TempDir::new().unwrap();
        let mut runner = opened(&dir, stacked(&dir, text_on_top), &FakeDialog::default());

        let ink = screen_ink(&mut runner, cell_rows(0.));

        assert_eq!(ink.is_some(), is_seen, "text on top: {text_on_top}");
    }
}

// 選ばれていない縦書きのテキストの字を、押してすぐ離すと、テキストが選ばれて、その字の前にカーソルが置かれる。
#[test]
fn quick_click_on_a_vertical_text_places_the_caret_before_the_character() {
    let dir = TempDir::new().unwrap();
    let mut runner = opened(
        &dir,
        vertical_file(&dir, "一二三", ""),
        &FakeDialog::default(),
    );
    let at = on_screen(&runner, upper_part_of_cell(first_column(), 2.));
    let at = (f64::from(at.0), f64::from(at.1));

    runner.press_cursor(at);
    runner.release_cursor(at);
    settle(&mut runner);
    close_dialog(&mut runner);
    type_characters(&mut runner, "〇");

    assert_eq!(text_of(&runner), "一二〇三");
}

// 選んだ縦書きのテキストの上にポインターを乗せると、カーソルの形は文字の入力の形になる。
#[test]
fn pointer_over_a_selected_vertical_text_shows_the_text_cursor() {
    let (_dir, mut runner) = editing_at("一二三", upper_part_of_cell(first_column(), 0.));
    let over = on_screen(&runner, upper_part_of_cell(first_column(), 1.));

    runner.move_cursor((f64::from(over.0), f64::from(over.1)));
    settle(&mut runner);

    assert_eq!(runner.cursor_icon(), CursorIcon::Text);
}

// 上のキーを1回押すと、カーソルは1字だけ前へ動く。
#[test]
fn up_key_moves_the_caret_back_by_one_character() {
    let (_dir, mut runner) = editing_at("一二三", upper_part_of_cell(first_column(), 2.));

    press(&mut runner, NamedKey::ArrowUp);
    type_characters(&mut runner, "〇");

    assert_eq!(text_of(&runner), "一〇二三");
}

fn press_with_shortcut(runner: &mut TestingRunner, key: NamedKey) {
    runner.send_event(PlatformEvent::Keyboard {
        name: KeyboardEventName::KeyDown,
        key: Key::Named(key),
        code: Code::Unidentified,
        modifiers: SHORTCUT_KEY,
    });
    runner.sync_and_update();
}

// 字数で折り返した列でHomeを押すと、カーソルは、テキストの先頭ではなく、その列の先頭へ動く。
#[test]
fn home_key_moves_the_caret_to_the_top_of_a_wrapped_column() {
    let (_dir, mut runner) = editing_at(EIGHT, upper_part_of_cell(second_column(), 1.));

    press(&mut runner, NamedKey::Home);
    type_characters(&mut runner, "〇");

    assert_eq!(text_of(&runner), "一二三四五六〇七八");
}

// ショートカットのキーと一緒にEndを押すと、カーソルは列の末尾ではなくテキストの末尾へ、Homeを押すとテキストの先頭へ動く。
#[test]
fn shortcut_key_with_home_and_end_moves_the_caret_to_the_ends_of_the_whole_text() {
    let (_dir, mut runner) = editing_at(EIGHT, upper_part_of_cell(second_column(), 0.));

    press_with_shortcut(&mut runner, NamedKey::Home);
    type_characters(&mut runner, "〇");
    press(&mut runner, NamedKey::ArrowDown);
    press_with_shortcut(&mut runner, NamedKey::End);
    type_characters(&mut runner, "＊");

    assert_eq!(text_of(&runner), format!("〇{EIGHT}＊"));
}

fn drag_after_a_click(runner: &mut TestingRunner, from: (f32, f32), to: (f32, f32)) {
    click(runner, from);
    runner.press_cursor((f64::from(from.0), f64::from(from.1)));
    runner.move_cursor((f64::from(to.0), f64::from(to.1)));
    runner.sync_and_update();
    runner.release_cursor((f64::from(to.0), f64::from(to.1)));
    runner.sync_and_update();
}

// ダブルクリックのあと、語の終わりの境目までドラッグしても、選択はその語のままである。
#[test]
fn dragging_to_the_end_of_a_double_clicked_word_keeps_the_word() {
    let (_dir, mut runner) = editing_at("一アイウ一エオ", upper_part_of_cell(first_column(), 0.));
    let word = on_screen(&runner, upper_part_of_cell(first_column(), 2.));
    let word_end = on_screen(&runner, upper_part_of_cell(first_column(), 4.));

    drag_after_a_click(&mut runner, word, word_end);
    type_characters(&mut runner, "〇");

    assert_eq!(text_of(&runner), "一〇一エオ");
}

// 字のちょうど真ん中の高さをクリックすると、カーソルはその字の後ろに置かれる。
#[test]
fn clicking_the_exact_middle_of_a_character_places_the_caret_after_it() {
    let (_dir, mut runner) = editing_at("一二三", upper_part_of_cell(first_column(), 0.));
    let middle = on_screen(&runner, (first_column(), frame_top() + FONT_SIZE * 1.5));

    click(&mut runner, middle);
    type_characters(&mut runner, "〇");

    assert_eq!(text_of(&runner), "一二〇三");
}

fn ink_right_in_cell(runner: &mut TestingRunner, index: f32) -> f32 {
    let region = (
        frame_right() - FONT_SIZE * 2.,
        frame_top() + FONT_SIZE * index + 4.,
        frame_right(),
        frame_top() + FONT_SIZE * (index + 1.) - 4.,
    );
    screen_inked(runner, region, "no ink in the cell").right
}

// 字の間で変換している字にだけ、右に線が引かれる。前と後ろの字には引かれない。
#[test]
fn line_marks_only_the_composing_characters_between_others() {
    let (_dir, mut runner) = editing_at("一二三", upper_part_of_cell(first_column(), 1.));

    compose(&mut runner, "か");

    let before = ink_right_in_cell(&mut runner, 0.);
    let composing = ink_right_in_cell(&mut runner, 1.);
    let after = ink_right_in_cell(&mut runner, 2.);
    assert!(composing > before + 1., "{before} {composing}");
    assert!(composing > after + 1., "{after} {composing}");
}

fn framed_file(dir: &TempDir, height: u32, text: &str) -> PathBuf {
    let object = format!(
        r#"{{"type": "text", "x": {}, "y": {}, "width": {}, "height": {height}, "font_size": {FONT_SIZE}, "writing_mode": "vertical-rl", "text": "{text}"}}"#,
        FRAME.0, FRAME.1, FRAME.2
    );
    zine(dir.path(), "", &[object], &[])
}

fn framed_picture(height: u32, text: &str) -> super::rotated_objects::Picture {
    let dir = TempDir::new().unwrap();
    let file = framed_file(&dir, height, text);
    super::rotated_objects::Picture::of_sheet(&dir, file)
}

fn first_column_ink(picture: &super::rotated_objects::Picture, index: f32) -> Option<Ink> {
    ink_in(
        picture,
        (
            frame_right() - FONT_SIZE,
            frame_top() + FONT_SIZE * index + 4.,
            frame_right(),
            frame_top() + FONT_SIZE * (index + 1.) - 4.,
        ),
    )
}

// 枠の高さが字より低くても、最初の字は、枠の右の端の列に描かれる。
#[test]
fn first_character_stays_in_the_right_column_of_a_low_frame() {
    let picture = framed_picture(40, "一二");

    assert!(first_column_ink(&picture, 0.).is_some());
}

// 枠の高さがちょうど6字分なら、6字目までが最初の列に入る。
#[test]
fn column_exactly_as_high_as_six_characters_holds_six() {
    let picture = framed_picture(FONT_SIZE as u32 * 6, "一二三四五六七");

    assert!(first_column_ink(&picture, 5.).is_some());
}

// 字数で折り返した列は、改行のあとの列と同じ位置に描かれる。
#[test]
fn wrapped_column_sits_where_a_column_after_a_line_break_sits() {
    let region = (
        0.,
        frame_top(),
        frame_right() - PITCH,
        frame_top() + FONT_SIZE - 4.,
    );
    let wrapped = inked(&framed_picture(FRAME.3, "一二三四五六七"), region, "no ink");
    let broken = inked(
        &framed_picture(FRAME.3, "一二三四五六\\n七"),
        region,
        "no ink",
    );

    assert!(
        (wrapped.left - broken.left).abs() <= 1.,
        "{wrapped:?} {broken:?}"
    );
    assert!(
        (wrapped.right - broken.right).abs() <= 1.,
        "{wrapped:?} {broken:?}"
    );
}

// 寝かせた英字は、縦に置いた和字と同じ列の中央に描かれる。
#[test]
fn sideways_letter_is_centered_in_the_column_like_an_upright_character() {
    let upright = inked(&sheet_picture("口", ""), cell_rows(0.), "no upright ink");
    let sideways = inked(&sheet_picture("H", ""), cell_rows(0.), "no sideways ink");

    let gap = (upright.center().0 - sideways.center().0).abs();
    assert!(gap <= FONT_SIZE / 6., "{upright:?} {sideways:?}");
}

// 和字のあとの1字だけの英字も、自分の枠を取って、和字の下に描かれる。
#[test]
fn single_letter_after_a_kanji_takes_its_own_cell() {
    let picture = sheet_picture("一H", "");

    let letter = ink_in(&picture, cell_rows(1.));

    assert!(letter.is_some());
}

fn first_three_cells() -> (f32, f32, f32, f32) {
    (0., frame_top(), 600., frame_top() + FONT_SIZE * 3.)
}

// 寝かせた英字に付けた結合文字は、その英字のそばに描かれる。
#[test]
fn combining_mark_on_a_sideways_letter_is_drawn_beside_it() {
    let plain = inked(&sheet_picture("aq", ""), first_three_cells(), "no ink");
    let marked = inked(
        &sheet_picture("aq\u{0301}", ""),
        first_three_cells(),
        "no ink",
    );

    let changed = (marked.left - plain.left).abs()
        + (marked.right - plain.right).abs()
        + (marked.top - plain.top).abs()
        + (marked.bottom - plain.bottom).abs();
    assert!(changed >= 1., "{plain:?} {marked:?}");
    let reach = FONT_SIZE / 2.;
    assert!(marked.left >= plain.left - reach && marked.right <= plain.right + reach);
    assert!(marked.top >= plain.top - reach && marked.bottom <= plain.bottom + reach);
}

fn editing_flipped(text: &str, flip: &str, point: (f32, f32)) -> (TempDir, TestingRunner) {
    editing_with(text, &format!(r#", "{flip}": true"#), point)
}

// 左右反転した縦書きのテキストを押すと、押した所に描かれた列にカーソルが置かれる。2列のテキストで、鏡に映った1列目がある左の列の一番上を押して打つと、1列目の先頭に入る。
#[test]
fn click_on_a_vertical_text_flipped_horizontally_places_the_caret_in_the_column_pressed() {
    let (_dir, mut runner) = editing_flipped(
        "一\n二",
        "flip_horizontal",
        upper_part_of_cell(second_column(), 0.),
    );

    type_characters(&mut runner, "〇");

    assert_eq!(text_of(&runner), "〇一\n二");
}

// 上下反転した縦書きのテキストを押すと、押した所に描かれた字の前にカーソルが置かれる。鏡に映った2字目の下の端の近くは、2字目の上の端の近くが描かれる所である。そこを押して打つと、2字目の前に入る。
#[test]
fn click_on_a_vertical_text_flipped_vertically_places_the_caret_before_the_character_pressed() {
    let mirrored = 2. * (frame_top() + FRAME.3 as f32 / 2.) - upper_part_of_cell(0., 1.).1;
    let (_dir, mut runner) = editing_flipped("一二三", "flip_vertical", (first_column(), mirrored));

    type_characters(&mut runner, "〇");

    assert_eq!(text_of(&runner), "一〇二三");
}

// 縦書きでも、Shiftを押しながらクリックすると、カーソルから、クリックした所までが選ばれる。打った字は、選んだ字と入れ替わる。
#[test]
fn shift_click_extends_the_selection_of_a_vertical_text() {
    let (_dir, mut runner) = editing_at("一二三四五", upper_part_of_cell(first_column(), 1.));

    send_shift(&mut runner, KeyboardEventName::KeyDown, Modifiers::SHIFT);
    let at = on_screen(&runner, upper_part_of_cell(first_column(), 3.));
    click(&mut runner, at);
    send_shift(&mut runner, KeyboardEventName::KeyUp, Modifiers::empty());
    type_characters(&mut runner, "〇");

    assert_eq!(text_of(&runner), "一〇四五");
}

// 縦書きのテキストの頭に、右から左へ書くヘブライ語を打ち込んでも、アプリは落ちない。打ち込んだあと、矢印のキーでカーソルを動かし、Shiftを押しながら1字を選んで消すことができる。
#[test]
fn hebrew_typed_into_a_vertical_text_can_be_edited() {
    let (_dir, mut runner) = editing_at("一二三", upper_part_of_cell(first_column(), 0.));

    type_characters(&mut runner, "שלום");
    settle(&mut runner);
    for _ in 0..4 {
        press(&mut runner, NamedKey::ArrowUp);
    }
    press(&mut runner, NamedKey::ArrowDown);
    press_with_shift(&mut runner, NamedKey::ArrowDown);
    settle(&mut runner);
    press(&mut runner, NamedKey::Backspace);
    settle(&mut runner);

    assert_eq!(text_of(&runner), "שום一二三");
}

// 縦書きで、右から左へ書く字が列を折り返しても、最後の列で次の列へ移るキーを押すと、カーソルは最後の列の末尾にとどまり、前の列へ戻らない。
#[test]
fn next_column_key_stays_on_the_last_column_of_wrapped_hebrew() {
    let texts: Vec<String> = [3, 6]
        .into_iter()
        .map(|presses| {
            let (_dir, mut runner) = editing_at("一", upper_part_of_cell(first_column(), 1.));
            type_characters(&mut runner, &"שלום".repeat(10));
            settle(&mut runner);
            for _ in 0..presses {
                press(&mut runner, NamedKey::ArrowLeft);
            }
            type_characters(&mut runner, "〇");
            text_of(&runner)
        })
        .collect();

    assert_eq!(texts[0], texts[1]);
}

// 縦書きのテキストでも、字の範囲を選んで日本語入力で確定すると、選んだ範囲が置き換わる。
#[test]
fn composing_over_a_selected_range_of_a_vertical_text_replaces_it() {
    let (_dir, mut runner) = editing_at("一二三四", (first_column(), frame_top() + 2.));
    press_with_shift(&mut runner, NamedKey::ArrowDown);
    press_with_shift(&mut runner, NamedKey::ArrowDown);

    compose(&mut runner, "に");
    compose(&mut runner, "");
    type_characters(&mut runner, "日");

    assert_eq!(text_of(&runner), "日三四");
}
