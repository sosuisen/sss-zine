use std::path::PathBuf;

use freya_testing::prelude::*;
use tempfile::TempDir;

use super::caret::ONE_CHARACTER_EACH;
use super::format_dialog::{choice, close_dialog, press_choice, press_deselect};
use super::language::{in_each_language, tr};
use super::object_opacity::{BACK, Color, opened, rendered, zine};
use super::rotated_objects::Picture;
use super::saving::FakeDialog;
use super::selection::{click_item, frame_areas};
use super::sheet_view::{
    Area, area_of, assert_near, label_area, sheet_area, show_sheet, toolbar_area,
};
use super::text::{click, items, labelled_areas, text_areas};
use super::typing::{press, type_characters};
use super::waiting::{shown_label_area, wait_until};

pub(super) const WINDOW: (f32, f32) = (1024., 768.);

fn named(runner: &TestingRunner, japanese: &'static str, english: &'static str) -> Area {
    let name = tr(japanese, english);
    label_area(runner, |text| text == name).unwrap_or_else(|| panic!("missing {name}"))
}

// ツールバーの「テキストを追加」の右に「テキストを追加（縦書き）」のボタンがあり、その右に「図形を追加」がある。日本語でも英語でも、ツールバーの右端の「上下反転」までが、ツールバーの中に収まる。
#[test]
fn add_vertical_text_button_sits_right_of_the_add_text_button_in_each_language() {
    in_each_language(|| {
        let dir = TempDir::new().unwrap();
        let runner = show_sheet(dir.path(), WINDOW, (600, 400));

        let toolbar = toolbar_area(&runner);
        let horizontal = named(&runner, "テキストを追加", "Add text");
        let vertical = named(&runner, "テキストを追加（縦書き）", "Add text (vertical)");
        let shape = named(&runner, "図形を追加", "Add a shape");
        let last = labelled_areas(&runner, tr("上下反転", "Flip vertically"))[0];

        assert!(
            horizontal.right() < vertical.left,
            "{horizontal:?} {vertical:?}"
        );
        assert!(vertical.right() < shape.left, "{vertical:?} {shape:?}");
        assert!((vertical.center().1 - horizontal.center().1).abs() < 1.);
        assert!(toolbar.top <= vertical.top && vertical.bottom() <= toolbar.bottom());
        assert!(last.right() <= toolbar.right(), "{last:?} {toolbar:?}");
    });
}

pub(super) const FRAME: (i32, i32, u32, u32) = (380, 40, 120, 320);
pub(super) const FONT_SIZE: f32 = 48.;
pub(super) const LINE_HEIGHT: u32 = 125;
pub(super) const PITCH: f32 = FONT_SIZE * LINE_HEIGHT as f32 / 100.;

pub(super) fn frame_right() -> f32 {
    (FRAME.0 + FRAME.2 as i32) as f32
}

pub(super) fn frame_top() -> f32 {
    FRAME.1 as f32
}

pub(super) fn vertical_file(dir: &TempDir, text: &str, extra: &str) -> PathBuf {
    let (x, y, width, height) = FRAME;
    let line_height = if extra.contains("line_height") {
        String::new()
    } else {
        format!(r#", "line_height": {LINE_HEIGHT}"#)
    };
    let object = format!(
        r##"{{"type": "text", "x": {x}, "y": {y}, "width": {width}, "height": {height}, "font_size": {FONT_SIZE}, "bold": true, "writing_mode": "vertical-rl", "text": {}{line_height}{extra}}}"##,
        json_string(text)
    );
    zine(dir.path(), "", &[object], &[])
}

fn json_string(text: &str) -> String {
    let escaped: String = text
        .chars()
        .map(|character| match character {
            '\\' | '"' => format!("\\{character}"),
            _ if character.is_control() => format!("\\u{:04x}", u32::from(character)),
            _ => character.to_string(),
        })
        .collect();
    format!("\"{escaped}\"")
}

#[derive(Debug, Clone, Copy)]
pub(super) struct Ink {
    pub(super) left: f32,
    pub(super) top: f32,
    pub(super) right: f32,
    pub(super) bottom: f32,
}

impl Ink {
    pub(super) fn width(self) -> f32 {
        self.right - self.left
    }

    pub(super) fn height(self) -> f32 {
        self.bottom - self.top
    }

    pub(super) fn center(self) -> (f32, f32) {
        ((self.left + self.right) / 2., (self.top + self.bottom) / 2.)
    }
}

fn rows(top: f32, bottom: f32) -> (f32, f32, f32, f32) {
    (0., top, 600., bottom)
}

pub(super) fn cell_rows(index: f32) -> (f32, f32, f32, f32) {
    rows(
        frame_top() + FONT_SIZE * index,
        frame_top() + FONT_SIZE * (index + 1.),
    )
}

pub(super) fn is_dark(color: [u8; 3]) -> bool {
    color.iter().all(|channel| *channel < 128)
}

pub(super) fn ink_in(
    picture: &Picture,
    (left, top, right, bottom): (f32, f32, f32, f32),
) -> Option<Ink> {
    let points: Vec<(f32, f32)> = (top.max(0.) as u32..bottom.min(400.) as u32)
        .flat_map(|y| {
            (left.max(0.) as u32..right.min(600.) as u32).map(move |x| (x as f32, y as f32))
        })
        .filter(|point| is_dark(picture.at(*point)))
        .collect();
    (!points.is_empty()).then(|| Ink {
        left: points.iter().map(|point| point.0).fold(f32::MAX, f32::min),
        top: points.iter().map(|point| point.1).fold(f32::MAX, f32::min),
        right: points.iter().map(|point| point.0).fold(f32::MIN, f32::max),
        bottom: points.iter().map(|point| point.1).fold(f32::MIN, f32::max),
    })
}

pub(super) fn inked(picture: &Picture, region: (f32, f32, f32, f32), what: &str) -> Ink {
    ink_in(picture, region)
        .unwrap_or_else(|| panic!("{what}; marks: {:?}", marks_in(picture, region)))
}

fn marks_in(picture: &Picture, (left, top, right, bottom): (f32, f32, f32, f32)) -> Option<Ink> {
    let points: Vec<(f32, f32)> = (top.max(0.) as u32..bottom.min(400.) as u32)
        .flat_map(|y| {
            (left.max(0.) as u32..right.min(600.) as u32).map(move |x| (x as f32, y as f32))
        })
        .filter(|point| is_not_paper(picture.at(*point)))
        .collect();
    (!points.is_empty()).then(|| Ink {
        left: points.iter().map(|point| point.0).fold(f32::MAX, f32::min),
        top: points.iter().map(|point| point.1).fold(f32::MAX, f32::min),
        right: points.iter().map(|point| point.0).fold(f32::MIN, f32::max),
        bottom: points.iter().map(|point| point.1).fold(f32::MIN, f32::max),
    })
}

pub(super) fn is_not_paper(color: [u8; 3]) -> bool {
    color
        .iter()
        .zip(BACK)
        .any(|(channel, paper)| channel.abs_diff(paper) > 40)
}

pub(super) fn screen_inked(
    runner: &mut TestingRunner,
    region: (f32, f32, f32, f32),
    what: &str,
) -> Ink {
    screen_ink(runner, region).unwrap_or_else(|| {
        panic!(
            "{what}; marks: {:?}",
            screen_box(runner, region, is_not_paper)
        )
    })
}

pub(super) fn whole_sheet() -> (f32, f32, f32, f32) {
    (0., 0., 600., 400.)
}

pub(super) fn sheet_picture(text: &str, extra: &str) -> Picture {
    let dir = TempDir::new().unwrap();
    let file = vertical_file(&dir, text, extra);
    Picture::of_sheet(&dir, file)
}

// 縦書きのテキストの2字目は、1字目の下に描かれる。2字とも、枠の右の端に沿った1つの列に入る。
#[test]
fn second_character_of_a_vertical_text_is_drawn_below_the_first() {
    let picture = sheet_picture("一二", "");

    let first = inked(
        &picture,
        (0., 0., 600., frame_top() + FONT_SIZE),
        "no ink in the first cell",
    );
    let second = inked(
        &picture,
        (
            0.,
            frame_top() + FONT_SIZE,
            600.,
            frame_top() + FONT_SIZE * 2.,
        ),
        "no ink in the second cell",
    );
    let whole = ink_in(&picture, whole_sheet()).unwrap();
    assert!(second.top > first.bottom, "{first:?} {second:?}");
    assert!(whole.left > frame_right() - FONT_SIZE * 1.7, "{whole:?}");
    assert!(whole.right <= frame_right(), "{whole:?}");
}

// 「一」だけの縦書きのテキストも、macOSの英語の環境の代わりのフォント（.PingFang UI SC）で描かれる。
#[test]
fn lone_vertical_one_is_drawn_in_the_fallback_font_of_macos() {
    let picture = sheet_picture("一", r#", "font_family": ".PingFang UI SC""#);

    inked(&picture, cell_rows(0.), "no ink in the first cell");
}

// 改行のあとの字は、1字目の左の列の一番上に描かれる。
#[test]
fn character_after_a_line_break_is_drawn_at_the_top_of_the_column_on_the_left() {
    let picture = sheet_picture("一\n一", "");

    let top_row = inked(&picture, cell_rows(0.), "no ink in the top row");
    assert!(ink_in(&picture, cell_rows(1.)).is_none());
    assert!(top_row.width() > FONT_SIZE * 1.5, "{top_row:?}");
    assert!(top_row.right <= frame_right(), "{top_row:?}");
}

// 枠の高さに入りきらない字は、左の列の一番上へ折り返して描かれる。高さ320pxの枠に48pxの字は6字まで入る。
#[test]
fn characters_beyond_the_frame_height_wrap_to_the_column_on_the_left() {
    let picture = sheet_picture("一一一一一一一一", "");

    let top_row = inked(&picture, cell_rows(0.), "no ink in the top row");
    assert!(top_row.width() > FONT_SIZE * 1.5, "{top_row:?}");
    assert!(ink_in(&picture, cell_rows(5.)).is_some());
    assert!(ink_in(&picture, rows(frame_top() + FONT_SIZE * 6., 400.)).is_none());
}

// 読点は、縦書き用の字形で、字の枠の右上に描かれる。
#[test]
fn comma_is_drawn_in_the_upper_right_of_its_cell() {
    let picture = sheet_picture("口、", "");

    let box_character = inked(&picture, cell_rows(0.), "no ink in the first cell");
    let comma = inked(&picture, cell_rows(1.), "no ink in the second cell");
    assert!(
        comma.left > box_character.center().0,
        "{box_character:?} {comma:?}"
    );
    assert!(
        comma.center().1 < frame_top() + FONT_SIZE * 1.5,
        "{comma:?}"
    );
}

// 英数字の並びは、時計回りに90度寝かせて描かれる。「I」は横に長く描かれ、「HHHH」は1字ごとにem幅ではなく字の幅だけ下へ進む。
#[test]
fn latin_letters_are_laid_on_their_side() {
    let letter = inked(&sheet_picture("I", ""), whole_sheet(), "no ink");
    let letters = inked(&sheet_picture("HHHH", ""), whole_sheet(), "no ink");

    assert!(letter.width() > letter.height() * 2., "{letter:?}");
    assert!(letter.right <= frame_right(), "{letter:?}");
    assert!(letters.height() < FONT_SIZE * 3.5, "{letters:?}");
    assert!(letters.height() > letters.width() * 2., "{letters:?}");
}

// 字間を50%にすると、字の間が縦に広がる。2字目は、字間0のときよりフォントサイズの半分だけ下に描かれる。
#[test]
fn letter_spacing_widens_the_gap_down_the_column() {
    let plain = inked(&sheet_picture("一一", ""), whole_sheet(), "no ink");
    let spaced = inked(
        &sheet_picture("一一", r#", "letter_spacing": 50"#),
        whole_sheet(),
        "no ink",
    );

    let widened = spaced.height() - plain.height();
    assert!(
        (widened - FONT_SIZE / 2.).abs() < 3.,
        "{plain:?} {spaced:?}"
    );
}

// 行の高さを200%にすると、列の間は、フォントサイズの2倍になる。
#[test]
fn line_height_sets_the_distance_between_the_columns() {
    let single = inked(&sheet_picture("一", ""), whole_sheet(), "no ink");
    let columns = inked(
        &sheet_picture("一\n一", r#", "line_height": 200"#),
        whole_sheet(),
        "no ink",
    );

    let distance = columns.width() - single.width();
    assert!(
        (distance - FONT_SIZE * 2.).abs() < 3.,
        "{single:?} {columns:?}"
    );
}

const RED: Color = [255, 0, 0];
const BLUE: Color = [0, 0, 255];

// 文字の色が描かれ、影は、文字から右下へずれた所に、影の色で描かれる。
#[test]
fn color_and_shadow_of_a_vertical_text_are_drawn() {
    let picture = sheet_picture(
        "口",
        r##", "color": "#ff0000", "shadow": true, "shadow_x": 20, "shadow_y": 20, "shadow_blur": 0, "shadow_color": "#0000ff""##,
    );

    let letter = picture.box_of(RED).expect("no red letter");
    let shadow = picture.box_of(BLUE).expect("no blue shadow");
    assert!(shadow.0 > letter.0 + 5., "{letter:?} {shadow:?}");
    assert!(shadow.1 > letter.1 + 5., "{letter:?} {shadow:?}");
}

// 書き出したPNGでも、縦書きのテキストの2字目は、1字目の下に描かれる。
#[test]
fn vertical_text_is_drawn_down_a_column_in_the_exported_png() {
    let dir = TempDir::new().unwrap();
    let file = vertical_file(&dir, "一二", "");

    let picture = Picture::of_png(&dir, file);

    let first = inked(&picture, cell_rows(0.), "no ink in the first cell");
    let second = inked(&picture, cell_rows(1.), "no ink in the second cell");
    assert!(second.top > first.bottom, "{first:?} {second:?}");
    assert!(first.right <= frame_right(), "{first:?}");
}

// 90度回した縦書きのテキストは、枠と一緒に回って描かれる。枠の中心は(440, 200)で、1字目は右の端に、2字目はその左に来る。
#[test]
fn vertical_text_turned_by_90_degrees_is_drawn_turned_with_its_frame() {
    let picture = sheet_picture("一二", r#", "rotation": 90"#);

    let first = inked(
        &picture,
        (552., 140., 600., 260.),
        "no ink at the right end",
    );
    let second = inked(&picture, (504., 140., 552., 260.), "no ink left of it");
    assert!(ink_in(&picture, rows(0., 130.)).is_none());
    assert!(second.right < first.left, "{first:?} {second:?}");
}

// 左右反転した縦書きのテキストは、枠の左の端に沿って描かれ、読点は字の枠の左上に来る。
#[test]
fn vertical_text_flipped_horizontally_is_drawn_mirrored() {
    let picture = sheet_picture("口、", r#", "flip_horizontal": true"#);

    let box_character = inked(&picture, cell_rows(0.), "no ink in the first cell");
    let comma = inked(&picture, cell_rows(1.), "no ink in the second cell");
    assert!(box_character.left >= FRAME.0 as f32, "{box_character:?}");
    assert!(
        box_character.right < FRAME.0 as f32 + FONT_SIZE * 1.7,
        "{box_character:?}"
    );
    assert!(
        comma.right < box_character.center().0,
        "{box_character:?} {comma:?}"
    );
}

// 縦書きのテキストの字をクリックすると、そのテキストが選択される。
#[test]
fn clicking_a_vertical_text_selects_it() {
    let dir = TempDir::new().unwrap();
    let mut runner = opened(
        &dir,
        vertical_file(&dir, "一二", ""),
        &FakeDialog::default(),
    );
    assert!(frame_areas(&runner).is_empty());
    let sheet = sheet_area(&runner);
    let scale = sheet.width / 600.;

    click(
        &mut runner,
        (
            sheet.left + (frame_right() - 30.) * scale,
            sheet.top + (frame_top() + 30.) * scale,
        ),
    );

    assert_eq!(frame_areas(&runner).len(), 1);
}

pub(super) fn screen_ink(runner: &mut TestingRunner, region: (f32, f32, f32, f32)) -> Option<Ink> {
    screen_box(runner, region, is_dark)
}

pub(super) fn screen_box(
    runner: &mut TestingRunner,
    region: (f32, f32, f32, f32),
    is_wanted: fn([u8; 3]) -> bool,
) -> Option<Ink> {
    let sheet = sheet_area(runner);
    let scale = sheet.width / 600.;
    let picture = rendered(runner);
    let (left, top, right, bottom) = region;
    let points: Vec<(f32, f32)> = (top as u32..bottom as u32)
        .flat_map(|y| (left as u32..right as u32).map(move |x| (x as f32, y as f32)))
        .filter(|(x, y)| {
            let at = (
                (sheet.left + x * scale) as u32,
                (sheet.top + y * scale) as u32,
            );
            picture
                .get_pixel_checked(at.0, at.1)
                .is_some_and(|pixel| is_wanted(pixel.0))
        })
        .collect();
    (!points.is_empty()).then(|| Ink {
        left: points.iter().map(|point| point.0).fold(f32::MAX, f32::min),
        top: points.iter().map(|point| point.1).fold(f32::MAX, f32::min),
        right: points.iter().map(|point| point.0).fold(f32::MIN, f32::max),
        bottom: points.iter().map(|point| point.1).fold(f32::MIN, f32::max),
    })
}

// 「テキストを追加（縦書き）」を押すと、幅100px、高さ400pxの枠のテキストが、台紙の中央に足される。
#[test]
fn pressing_the_add_vertical_text_button_adds_a_tall_text_at_the_center() {
    let dir = TempDir::new().unwrap();
    let mut runner = show_sheet(dir.path(), WINDOW, (600, 400));
    let button = named(&runner, "テキストを追加（縦書き）", "Add text (vertical)");

    click(&mut runner, button.center());

    let sheet = sheet_area(&runner);
    let texts = text_areas(&runner);
    assert_eq!(texts.len(), 1);
    assert_near(texts[0].left, sheet.left + 250.);
    assert_near(texts[0].top, sheet.top);
    assert_near(texts[0].width, 100.);
    assert_near(texts[0].height, 400.);
}

// 縦書きのテキストに文字を打ってから選択を外すと、打った文字が縦書きで描かれる。足したテキストの字の大きさは32pxである。
#[test]
fn typed_characters_are_drawn_vertically_after_the_text_is_deselected() {
    let dir = TempDir::new().unwrap();
    let mut runner = show_sheet(dir.path(), WINDOW, (600, 400));
    let button = named(&runner, "テキストを追加（縦書き）", "Add text (vertical)");
    click(&mut runner, button.center());
    runner.write_text("一二");
    runner.sync_and_update();
    close_dialog(&mut runner);

    press_deselect(&mut runner);

    let first = screen_inked(
        &mut runner,
        (250., 0., 350., 32.),
        "no ink in the first cell",
    );
    let second = screen_inked(
        &mut runner,
        (250., 32., 350., 64.),
        "no ink in the second cell",
    );
    assert!(second.top > first.bottom, "{first:?} {second:?}");
}

fn selected(text: &str, extra: &str) -> (TempDir, TestingRunner) {
    let dir = TempDir::new().unwrap();
    let file = vertical_file(&dir, text, extra);
    let mut runner = opened(&dir, file, &FakeDialog::default());
    click_item(&mut runner, 0);
    (dir, runner)
}

fn sheet_cell(index: f32) -> (f32, f32, f32, f32) {
    (
        frame_right() - FONT_SIZE * 2.,
        frame_top() + FONT_SIZE * index,
        frame_right(),
        frame_top() + FONT_SIZE * (index + 1.),
    )
}

// 選択した縦書きのテキストも、縦書きで描かれる。2字目は1字目の下に来る。書式のダイアログは、文字に重なるので、閉じて確かめる。
#[test]
fn selected_vertical_text_is_drawn_vertically() {
    let (_dir, mut runner) = selected("一二", "");
    close_dialog(&mut runner);

    let first = screen_inked(&mut runner, sheet_cell(0.), "no ink in the first cell");
    let second = screen_inked(&mut runner, sheet_cell(1.), "no ink in the second cell");
    assert!(second.top > first.bottom, "{first:?} {second:?}");
}

pub(super) fn on_screen(runner: &TestingRunner, (x, y): (f32, f32)) -> (f32, f32) {
    let sheet = sheet_area(runner);
    let scale = sheet.width / 600.;
    (sheet.left + x * scale, sheet.top + y * scale)
}

pub(super) fn upper_part_of_cell(column_x: f32, index: f32) -> (f32, f32) {
    (column_x, frame_top() + FONT_SIZE * index + 8.)
}

pub(super) fn first_column() -> f32 {
    frame_right() - PITCH / 2.
}

pub(super) fn second_column() -> f32 {
    frame_right() - PITCH * 1.5
}

pub(super) fn editing_at(text: &str, point: (f32, f32)) -> (TempDir, TestingRunner) {
    editing_with(text, "", point)
}

pub(super) fn editing_with(text: &str, extra: &str, point: (f32, f32)) -> (TempDir, TestingRunner) {
    let dir = TempDir::new().unwrap();
    let file = vertical_file(&dir, text, extra);
    let mut runner = opened(&dir, file, &FakeDialog::default());
    let at = on_screen(&runner, point);
    click(&mut runner, at);
    close_dialog(&mut runner);
    (dir, runner)
}

pub(super) fn text_of(runner: &TestingRunner) -> String {
    items(runner)[0].name.clone()
}

pub(super) fn press_with_shift(runner: &mut TestingRunner, key: NamedKey) {
    runner.send_event(PlatformEvent::Keyboard {
        name: KeyboardEventName::KeyDown,
        key: Key::Named(key),
        code: Code::Unidentified,
        modifiers: Modifiers::SHIFT,
    });
    runner.sync_and_update();
}

pub(super) fn is_highlight([red, green, blue]: [u8; 3]) -> bool {
    (130..160).contains(&red) && (90..120).contains(&green) && (105..135).contains(&blue)
}

// 縦書きのテキストの字の上の方をクリックすると、その字の前にカーソルが置かれる。打った字は、そこに入る。
#[test]
fn clicking_a_character_of_a_vertical_text_places_the_caret_before_it() {
    let (_dir, mut runner) = editing_at("一二三", upper_part_of_cell(first_column(), 2.));

    type_characters(&mut runner, "〇");

    assert_eq!(text_of(&runner), "一二〇三");
}

// 縦書きのテキストのカーソルは、列を横切る横棒で、挿入する位置に描かれる。
#[test]
fn caret_of_a_vertical_text_is_a_bar_across_the_column() {
    let (_dir, mut runner) = editing_at("川川", upper_part_of_cell(first_column(), 2.));
    let boundary = frame_top() + FONT_SIZE * 2.;
    let column = (frame_right() - FONT_SIZE * 2., frame_right());

    let caret = screen_ink(&mut runner, (column.0, boundary, column.1, boundary + 2.))
        .expect("no caret at the end");

    assert!(caret.width() > FONT_SIZE * 0.8, "{caret:?}");
    assert!(caret.left > frame_right() - FONT_SIZE * 2., "{caret:?}");
}

// 上と下のキーは、読む順で、前と次の字へカーソルを動かす。
#[test]
fn up_and_down_keys_move_the_caret_in_reading_order() {
    let (_dir, mut runner) = editing_at("一二三", upper_part_of_cell(first_column(), 1.));

    press(&mut runner, NamedKey::ArrowDown);
    type_characters(&mut runner, "〇");
    press(&mut runner, NamedKey::ArrowUp);
    press(&mut runner, NamedKey::ArrowUp);
    press(&mut runner, NamedKey::ArrowUp);
    type_characters(&mut runner, "＊");

    assert_eq!(text_of(&runner), "＊一二〇三");
}

// 縦書きでも、上と下のキーは、1つの字として数える並び（結合文字、つないだ絵文字、国旗、ハングルの字母、異体字セレクタ）を1回で越え、Deleteは並びを丸ごと消す。
#[test]
fn up_and_down_keys_and_delete_treat_one_character_as_a_whole_in_a_column() {
    for sequence in ONE_CHARACTER_EACH {
        let text = format!("一{sequence}{sequence}");
        let (_dir, mut runner) = editing_at(&text, upper_part_of_cell(first_column(), 1.));

        press(&mut runner, NamedKey::ArrowDown);
        type_characters(&mut runner, "〇");
        press(&mut runner, NamedKey::ArrowUp);
        press(&mut runner, NamedKey::ArrowUp);
        type_characters(&mut runner, "＊");
        press(&mut runner, NamedKey::Delete);

        assert_eq!(
            text_of(&runner),
            format!("一＊〇{sequence}"),
            "{sequence:?}"
        );
    }
}

// 左のキーは次の列の同じ高さへ、右のキーは前の列の同じ高さへ、カーソルを動かす。
#[test]
fn left_and_right_keys_move_the_caret_to_the_next_and_previous_columns() {
    let (_dir, mut runner) = editing_at("一二三\n四五六", upper_part_of_cell(first_column(), 1.));

    press(&mut runner, NamedKey::ArrowLeft);
    type_characters(&mut runner, "〇");
    press(&mut runner, NamedKey::ArrowRight);
    type_characters(&mut runner, "＊");

    assert_eq!(text_of(&runner), "一二＊三\n四〇五六");
}

// 次の列のない列で左のキーを押すと、カーソルはテキストの末尾へ動く。
#[test]
fn left_key_in_the_last_column_moves_the_caret_to_the_end() {
    let (_dir, mut runner) = editing_at("一二三\n四五六", upper_part_of_cell(second_column(), 1.));

    press(&mut runner, NamedKey::ArrowLeft);
    type_characters(&mut runner, "〇");

    assert_eq!(text_of(&runner), "一二三\n四五六〇");
}

// HomeとEndは、カーソルを列の先頭と末尾へ動かす。
#[test]
fn home_and_end_move_the_caret_to_the_ends_of_the_column() {
    let (_dir, mut runner) = editing_at("一二三\n四五六", upper_part_of_cell(second_column(), 1.));

    press(&mut runner, NamedKey::End);
    type_characters(&mut runner, "〇");
    press(&mut runner, NamedKey::Home);
    type_characters(&mut runner, "＊");

    assert_eq!(text_of(&runner), "一二三\n＊四五六〇");
}

// Shiftを押しながらカーソルを動かすと、選択が広がる。打った字は、選んだ字と入れ替わる。
#[test]
fn moving_with_shift_extends_the_selection() {
    let (_dir, mut runner) = editing_at("一二三\n四五六", upper_part_of_cell(first_column(), 1.));

    press_with_shift(&mut runner, NamedKey::ArrowDown);
    press_with_shift(&mut runner, NamedKey::ArrowLeft);
    type_characters(&mut runner, "〇");

    assert_eq!(text_of(&runner), "一〇六");
}

// 2つの列にまたがる選択は、列ごとの四角で描かれる。選んでいない字のところには描かれない。
#[test]
fn selection_across_two_columns_is_drawn_as_one_box_per_column() {
    let (_dir, mut runner) = editing_at("一二三四五六七八", upper_part_of_cell(first_column(), 4.));

    for _ in 0..3 {
        press_with_shift(&mut runner, NamedKey::ArrowDown);
    }

    let frame = |top: f32, bottom: f32| {
        (
            frame_right() - FONT_SIZE * 3.,
            frame_top() + top,
            frame_right(),
            frame_top() + bottom,
        )
    };
    let first = screen_box(
        &mut runner,
        frame(FONT_SIZE * 4., FONT_SIZE * 6.),
        is_highlight,
    )
    .expect("no box in the first column");
    let second = screen_box(&mut runner, frame(2., FONT_SIZE - 2.), is_highlight)
        .expect("no box in the second column");
    let unselected = screen_box(
        &mut runner,
        frame(FONT_SIZE + 2., FONT_SIZE * 4. - 2.),
        is_highlight,
    );
    assert!(second.right <= first.left, "{first:?} {second:?}");
    assert!(unselected.is_none(), "{unselected:?}");
}

// 選択した縦書きのテキストの上でドラッグすると、字の範囲が選ばれる。
#[test]
fn dragging_over_a_selected_vertical_text_selects_the_characters() {
    let (_dir, mut runner) = editing_at("一二三四", upper_part_of_cell(first_column(), 0.));
    let from = on_screen(&runner, upper_part_of_cell(first_column(), 1.));
    let to = on_screen(&runner, upper_part_of_cell(first_column(), 3.));

    super::dragging::drag(&mut runner, from, to);
    type_characters(&mut runner, "〇");

    assert_eq!(text_of(&runner), "一〇四");
}

// 選択した縦書きのテキストの字をダブルクリックすると、語が選ばれる。
#[test]
fn double_clicking_a_selected_vertical_text_selects_a_word() {
    let (_dir, mut runner) = editing_at("abc def", (first_column(), frame_top() + 2.));
    let word = on_screen(&runner, (first_column(), frame_top() + FONT_SIZE * 0.7));

    click(&mut runner, word);
    click(&mut runner, word);
    type_characters(&mut runner, "〇");

    assert_eq!(text_of(&runner), "〇 def");
}

// 編集中にEnterを押すと、次に打った字は、左の列の先頭に描かれる。
#[test]
fn character_typed_after_enter_is_drawn_at_the_top_of_the_left_column() {
    let (_dir, mut runner) = editing_at("一二", upper_part_of_cell(first_column(), 3.));

    press(&mut runner, NamedKey::Enter);
    type_characters(&mut runner, "三");

    assert_eq!(text_of(&runner), "一二\n三");
    let left = (
        frame_right() - FONT_SIZE * 3.,
        frame_top(),
        frame_right() - PITCH,
        frame_top() + FONT_SIZE - 4.,
    );
    assert!(screen_ink(&mut runner, left).is_some());
}

// IMEの候補の位置になる入力の部品は、カーソルのある列の左の端に、カーソルの高さで置かれる。
#[test]
fn input_part_for_the_ime_sits_at_the_left_of_the_caret_column() {
    let (_dir, runner) = editing_at("一二三", upper_part_of_cell(first_column(), 1.));
    let sheet = sheet_area(&runner);
    let scale = sheet.width / 600.;

    let input = runner.find_many(|node, element| {
        (element.accessibility().builder.role() == AccessibilityRole::MultilineTextInput)
            .then(|| area_of(&node))
    })[0];

    let caret = on_screen(&runner, (frame_right(), frame_top() + FONT_SIZE));
    assert!(input.left < caret.0 - FONT_SIZE * 0.9 * scale, "{input:?}");
    assert!(input.left > caret.0 - FONT_SIZE * 2. * scale, "{input:?}");
    assert_near(input.top, caret.1);
}

const FOURTEEN: &str = "一二三四五六七八九十百千万億";

pub(super) fn caret_band(runner: &mut TestingRunner, y: f32) -> Option<Ink> {
    screen_ink(
        runner,
        (frame_right() - FONT_SIZE * 4., y, frame_right(), y + 2.),
    )
}

pub(super) fn column_end() -> f32 {
    frame_top() + FONT_SIZE * 6.
}

// 字数で折り返した列でEndを押すと、カーソルは、次の列の先頭ではなく、その列の末尾に描かれる。
#[test]
fn end_in_a_wrapped_column_draws_the_caret_at_the_end_of_that_column() {
    let (_dir, mut runner) = editing_at(FOURTEEN, upper_part_of_cell(first_column(), 1.));

    press(&mut runner, NamedKey::End);

    let caret = caret_band(&mut runner, column_end()).expect("no caret at the column end");
    assert!(caret.left > frame_right() - FONT_SIZE * 1.5, "{caret:?}");
}

// 折り返した列の末尾からHomeを押すと、カーソルは同じ列の先頭へ動く。
#[test]
fn home_from_the_end_of_a_wrapped_column_goes_to_the_head_of_that_column() {
    let (_dir, mut runner) = editing_at(FOURTEEN, upper_part_of_cell(first_column(), 1.));

    press(&mut runner, NamedKey::End);
    press(&mut runner, NamedKey::Home);
    type_characters(&mut runner, "〇");

    assert_eq!(text_of(&runner), format!("〇{FOURTEEN}"));
}

// 折り返した列の末尾から左のキーを押すと、カーソルは、すぐ左の列の同じ高さへ動く。
#[test]
fn left_from_the_end_of_a_wrapped_column_goes_to_the_next_column() {
    let (_dir, mut runner) = editing_at(FOURTEEN, upper_part_of_cell(first_column(), 1.));

    press(&mut runner, NamedKey::End);
    press(&mut runner, NamedKey::ArrowLeft);

    let caret = caret_band(&mut runner, column_end()).expect("no caret at the column end");
    assert!(caret.right < frame_right() - FONT_SIZE, "{caret:?}");
}

// 折り返した列の最後の字より下をクリックすると、カーソルはその列の末尾に描かれる。
#[test]
fn clicking_below_the_last_character_of_a_wrapped_column_puts_the_caret_there() {
    let (_dir, mut runner) = editing_at(FOURTEEN, upper_part_of_cell(first_column(), 1.));
    let below = on_screen(&runner, (first_column(), column_end() + 12.));

    click(&mut runner, below);

    let caret = caret_band(&mut runner, column_end()).expect("no caret at the column end");
    assert!(caret.left > frame_right() - FONT_SIZE * 1.5, "{caret:?}");
}

// 字を選んでいても、HomeとEndはカーソルを動かす。
#[test]
fn home_and_end_move_the_caret_even_with_a_selection() {
    let (_dir, mut runner) = editing_at("一二三\n四五六", upper_part_of_cell(first_column(), 1.));

    press_with_shift(&mut runner, NamedKey::ArrowDown);
    press(&mut runner, NamedKey::End);
    type_characters(&mut runner, "〇");
    press_with_shift(&mut runner, NamedKey::ArrowUp);
    press(&mut runner, NamedKey::Home);
    type_characters(&mut runner, "＊");

    assert_eq!(
        text_of(&runner),
        "＊一二三〇〇\n四五六".replacen("〇〇", "〇", 1)
    );
}

// 結合する濁点、ゼロ幅接合子、異体字セレクタは、前の字と同じ枠に入る。次の字は、2つ目の枠に描かれる。
#[test]
fn zero_width_characters_share_the_cell_of_the_character_before_them() {
    let picture = sheet_picture("か\u{3099}\u{200D}\u{FE0F}\u{E0100}口", "");

    let second = ink_in(&picture, cell_rows(1.));
    let third = ink_in(&picture, cell_rows(2.));

    assert!(second.is_some());
    assert!(third.is_none(), "{third:?}");
}

// 行の末尾に全角の空白を打つと、カーソルは1字分下へ動く。
#[test]
fn ideographic_space_at_the_end_of_a_line_moves_the_caret_down() {
    let (_dir, mut runner) = editing_at("一", upper_part_of_cell(first_column(), 2.));

    type_characters(&mut runner, "\u{3000}");

    let caret = caret_band(&mut runner, frame_top() + FONT_SIZE * 2.).expect("no caret");
    assert!(caret.width() > FONT_SIZE * 0.8, "{caret:?}");
}

// 行の末尾に半角の空白を打つと、カーソルは下へ動く。
#[test]
fn space_at_the_end_of_a_line_moves_the_caret_down() {
    let (_dir, mut runner) = editing_at("一", upper_part_of_cell(first_column(), 2.));
    let column = (frame_right() - FONT_SIZE * 2., frame_right());

    type_characters(&mut runner, " ");

    let below = (
        column.0,
        frame_top() + FONT_SIZE + 2.,
        column.1,
        frame_top() + FONT_SIZE * 2.,
    );
    let caret = screen_ink(&mut runner, below).expect("no caret below the first cell");
    assert!(caret.width() > FONT_SIZE * 0.8, "{caret:?}");
}

// 同じ文字の縦書きのテキストを選んでから、大きさの違うもう1つをクリックすると、クリックした方の配置でカーソルが置かれる。
#[test]
fn clicking_another_vertical_text_with_the_same_characters_uses_its_own_layout() {
    let dir = TempDir::new().unwrap();
    let object = |x: i32, height: u32| {
        format!(
            r#"{{"type": "text", "x": {x}, "y": 40, "width": 120, "height": {height}, "font_size": {FONT_SIZE}, "writing_mode": "vertical-rl", "text": "一二三"}}"#
        )
    };
    let file = zine(
        dir.path(),
        "",
        &[object(FRAME.0, 320), object(200, 100)],
        &[],
    );
    let mut runner = opened(&dir, file, &FakeDialog::default());
    let first = on_screen(&runner, upper_part_of_cell(first_column(), 0.));
    click(&mut runner, first);
    close_dialog(&mut runner);
    let other = on_screen(&runner, (320. - FONT_SIZE * 1.6, frame_top() + 8.));

    click(&mut runner, other);
    type_characters(&mut runner, "〇");

    let names: Vec<String> = items(&runner).into_iter().map(|item| item.name).collect();
    assert!(names.contains(&"一二〇三".to_owned()), "{names:?}");
}

// 最初の列で右のキーを押すと、カーソルはテキストの先頭へ動く。
#[test]
fn right_key_in_the_first_column_moves_the_caret_to_the_start() {
    let (_dir, mut runner) = editing_at("一二三", upper_part_of_cell(first_column(), 2.));

    press(&mut runner, NamedKey::ArrowRight);
    type_characters(&mut runner, "〇");

    assert_eq!(text_of(&runner), "〇一二三");
}

fn click_times(runner: &mut TestingRunner, at: (f32, f32), times: usize) {
    for _ in 0..times {
        click(runner, at);
    }
}

// 選択した縦書きのテキストをトリプルクリックすると、行が選ばれる。4回クリックすると、全体が選ばれる。
#[test]
fn triple_click_selects_a_line_and_four_clicks_select_everything() {
    let (_dir, mut runner) = editing_at("一二三\n四五六", upper_part_of_cell(first_column(), 0.));
    let at = on_screen(&runner, upper_part_of_cell(first_column(), 1.));

    click_times(&mut runner, at, 3);
    type_characters(&mut runner, "〇");
    assert_eq!(text_of(&runner), "〇四五六");

    let at = on_screen(&runner, upper_part_of_cell(first_column(), 2.));
    click_times(&mut runner, at, 4);
    type_characters(&mut runner, "＊");
    assert_eq!(text_of(&runner), "＊");
}

// どの改行の字で分けた列も、トリプルクリックで選ばれる範囲は、描かれた列と同じである。
#[test]
fn triple_click_selects_the_drawn_column_for_every_line_break_character() {
    for separator in [
        "\n", "\r", "\r\n", "\u{b}", "\u{c}", "\u{85}", "\u{2028}", "\u{2029}",
    ] {
        let (_dir, mut runner) = editing_at(
            &format!("一二三{separator}四五六"),
            upper_part_of_cell(first_column(), 0.),
        );
        let at = on_screen(&runner, upper_part_of_cell(first_column(), 1.));

        click_times(&mut runner, at, 3);
        type_characters(&mut runner, "〇");

        assert_eq!(text_of(&runner), "〇四五六", "{separator:?}");
    }
}

fn drag_after_clicks(runner: &mut TestingRunner, from: (f32, f32), to: (f32, f32), clicks: usize) {
    click_times(runner, from, clicks - 1);
    runner.press_cursor((f64::from(from.0), f64::from(from.1)));
    runner.move_cursor((f64::from(to.0), f64::from(to.1)));
    runner.sync_and_update();
    runner.release_cursor((f64::from(to.0), f64::from(to.1)));
    runner.sync_and_update();
}

// ダブルクリックのあとのドラッグは、語の単位で、前へも後ろへも選択を広げる。
#[test]
fn dragging_after_a_double_click_extends_the_selection_by_words() {
    let (_dir, mut runner) = editing_at("一アイウ一エオ", upper_part_of_cell(first_column(), 0.));
    let word = on_screen(&runner, upper_part_of_cell(first_column(), 5.));
    let earlier = on_screen(&runner, upper_part_of_cell(first_column(), 2.));

    drag_after_clicks(&mut runner, word, earlier, 2);
    type_characters(&mut runner, "〇");
    assert_eq!(text_of(&runner), "一〇");

    let (_dir, mut runner) = editing_at("一アイウ一エオ", upper_part_of_cell(first_column(), 0.));
    let word = on_screen(&runner, upper_part_of_cell(first_column(), 2.));
    let later = on_screen(&runner, upper_part_of_cell(first_column(), 6.));
    drag_after_clicks(&mut runner, word, later, 2);
    type_characters(&mut runner, "＊");
    assert_eq!(text_of(&runner), "一＊");
}

// トリプルクリックのあとのドラッグは、行の単位で選択を広げる。
#[test]
fn dragging_after_a_triple_click_extends_the_selection_by_lines() {
    let (_dir, mut runner) = editing_at(
        "一二三\n四五六\n七八九",
        upper_part_of_cell(first_column(), 0.),
    );
    let line = on_screen(&runner, upper_part_of_cell(first_column(), 1.));
    let next_line = on_screen(&runner, upper_part_of_cell(second_column(), 1.));

    drag_after_clicks(&mut runner, line, next_line, 3);
    type_characters(&mut runner, "〇");

    assert_eq!(text_of(&runner), "〇七八九");
}

fn ink_right_of_first_two_cells(runner: &mut TestingRunner) -> Ink {
    let region = (
        frame_right() - FONT_SIZE * 2.,
        frame_top() + 2.,
        frame_right(),
        frame_top() + FONT_SIZE * 2. - 4.,
    );
    screen_inked(runner, region, "no ink in the first two cells")
}

// 変換中の字は、縦書きで描かれ、字の右に線が引かれる。
#[test]
fn composing_characters_are_drawn_vertically_with_a_line_on_their_right() {
    let (_dir, mut committed) = editing_at("", upper_part_of_cell(first_column(), 0.));
    type_characters(&mut committed, "かな");
    let (_dir2, mut composing) = editing_at("", upper_part_of_cell(first_column(), 0.));

    super::typing::compose(&mut composing, "かな");

    let plain = ink_right_of_first_two_cells(&mut committed);
    let marked = ink_right_of_first_two_cells(&mut composing);
    assert!(marked.right > plain.right + 1., "{plain:?} {marked:?}");
    assert!(marked.height() > FONT_SIZE * 1.8, "{marked:?}");
}

// 斜体の縦書きのテキストは、字が傾いて、幅が広がる。
#[test]
fn italic_vertical_text_is_slanted() {
    let upright = inked(&sheet_picture("口", ""), whole_sheet(), "no ink");
    let italic = inked(
        &sheet_picture("口", r#", "italic": true"#),
        whole_sheet(),
        "no ink",
    );

    assert!(
        italic.width() > upright.width() + 4.,
        "{upright:?} {italic:?}"
    );
}

fn bluish_box(picture: &Picture) -> Option<Ink> {
    let points: Vec<(f32, f32)> = (0..400u32)
        .flat_map(|y| (0..600u32).map(move |x| (x as f32, y as f32)))
        .filter(|point| {
            let [_, _, blue] = picture.at(*point);
            blue > 70
        })
        .collect();
    (!points.is_empty()).then(|| Ink {
        left: points.iter().map(|point| point.0).fold(f32::MAX, f32::min),
        top: points.iter().map(|point| point.1).fold(f32::MAX, f32::min),
        right: points.iter().map(|point| point.0).fold(f32::MIN, f32::max),
        bottom: points.iter().map(|point| point.1).fold(f32::MIN, f32::max),
    })
}

// 縦書きのテキストの影のぼかしは、影を広げる。
#[test]
fn shadow_blur_spreads_the_shadow_of_a_vertical_text() {
    let shadow = |blur: u32| {
        format!(
            r##", "shadow": true, "shadow_x": 20, "shadow_y": 20, "shadow_blur": {blur}, "shadow_color": "#0000ff""##
        )
    };
    let sharp = bluish_box(&sheet_picture("口", &shadow(0))).expect("no sharp shadow");
    let blurred = bluish_box(&sheet_picture("口", &shadow(20))).expect("no blurred shadow");

    assert!(
        blurred.width() > sharp.width() + 4.,
        "{sharp:?} {blurred:?}"
    );
}

// 字を選んでいるときに、Shiftなしで左のキーを押すと、選択が外れて、カーソルは、選択の動く側の端から次の列へ動く。そのあとShiftと右のキーを押すと、新しいカーソルの位置から選択が広がる。
#[test]
fn left_key_with_a_selection_drops_it_and_moves_from_its_moving_end() {
    let (_dir, mut runner) = editing_at("一二三\n四五六", upper_part_of_cell(first_column(), 1.));

    press_with_shift(&mut runner, NamedKey::ArrowDown);
    press(&mut runner, NamedKey::ArrowLeft);
    type_characters(&mut runner, "〇");
    assert_eq!(text_of(&runner), "一二三\n四五〇六");

    press_with_shift(&mut runner, NamedKey::ArrowRight);
    type_characters(&mut runner, "＊");
    assert_eq!(text_of(&runner), "一二三＊六");
}

// 字を選んでいるときに、Shiftなしで上のキーを押すと、カーソルは選択の始まりへ動き、下のキーを押すと、選択の終わりへ動く。どちらも、選択は外れる。
#[test]
fn up_and_down_keys_with_a_selection_go_to_its_ends() {
    let (_dir, mut runner) = editing_at("一二三四", upper_part_of_cell(first_column(), 1.));

    press_with_shift(&mut runner, NamedKey::ArrowDown);
    press_with_shift(&mut runner, NamedKey::ArrowDown);
    press(&mut runner, NamedKey::ArrowUp);
    type_characters(&mut runner, "〇");
    assert_eq!(text_of(&runner), "一〇二三四");

    press_with_shift(&mut runner, NamedKey::ArrowDown);
    press_with_shift(&mut runner, NamedKey::ArrowDown);
    press_with_shift(&mut runner, NamedKey::ArrowUp);
    press(&mut runner, NamedKey::ArrowDown);
    type_characters(&mut runner, "＊");
    assert_eq!(text_of(&runner), "一〇二＊三四");
}

// 左と右のキーは、列に沿った位置を覚える。短い列を通って長い列へ移ると、カーソルは元の高さに戻る。
#[test]
fn column_keys_remember_the_place_along_the_column() {
    let (_dir, mut runner) = editing_at(
        "一二三四\n五\n六七八九",
        upper_part_of_cell(first_column(), 3.),
    );

    press(&mut runner, NamedKey::ArrowLeft);
    press(&mut runner, NamedKey::ArrowLeft);
    type_characters(&mut runner, "〇");

    assert_eq!(text_of(&runner), "一二三四\n五\n六七八〇九");
}

fn has_a_caret_bar(runner: &mut TestingRunner, cells_down: f32) -> bool {
    caret_band(runner, frame_top() + FONT_SIZE * cells_down)
        .is_some_and(|ink| ink.width() > FONT_SIZE * 0.8)
}

// 縦書きでも、字を選んでいる間は、カーソルの棒を描かない。選択が外れると、また描く。
#[test]
fn caret_bar_of_a_vertical_text_is_hidden_while_characters_are_selected() {
    let (_dir, mut runner) = editing_at("一二三四", upper_part_of_cell(first_column(), 1.));
    assert!(has_a_caret_bar(&mut runner, 1.));

    press_with_shift(&mut runner, NamedKey::ArrowDown);
    assert!(!has_a_caret_bar(&mut runner, 1.));
    assert!(!has_a_caret_bar(&mut runner, 2.));

    press(&mut runner, NamedKey::ArrowDown);
    assert!(has_a_caret_bar(&mut runner, 2.));
}

fn selected_vertical_text(text: &str) -> (TempDir, TestingRunner) {
    let dir = TempDir::new().unwrap();
    let file = vertical_file(&dir, text, "");
    let mut runner = opened(&dir, file, &FakeDialog::default());
    let at = on_screen(&runner, upper_part_of_cell(first_column(), 1.));
    click(&mut runner, at);
    (dir, runner)
}

// 縦書きのテキストを選ぶと、書式のダイアログの揃えの欄の名前は、列の向きに合わせて、「上」「中央」「下」「均等配置」「両端揃え」になる。「左」と「右」の欄は出ない。
#[test]
fn alignment_controls_of_a_vertical_text_are_named_along_the_column() {
    let (_dir, runner) = selected_vertical_text("一二三");

    for name in ["上", "中央", "下", "均等配置", "両端揃え"] {
        assert!(choice(&runner, name).is_some(), "{name}");
    }
    for name in ["左", "右"] {
        assert!(choice(&runner, name).is_none(), "{name}");
    }
}

// 縦書きのテキストを選ぶと、揃えの欄にマウスを乗せたときに出る名前は、列の向きに合わせて、「上揃え」「中央揃え」「下揃え」になる。乗せる前は、どの名前も出ていない。
#[test]
fn hovering_an_alignment_control_of_a_vertical_text_shows_its_name_along_the_column() {
    let (_dir, mut runner) = selected_vertical_text("一二三");
    let controls = [("上", "上揃え"), ("中央", "中央揃え"), ("下", "下揃え")];
    for (_, tip) in controls {
        assert!(shown_label_area(&runner, tip).is_none(), "{tip}");
    }

    for (name, tip) in controls {
        let center = choice(&runner, name).unwrap().area.center();
        runner.move_cursor((f64::from(center.0), f64::from(center.1)));

        wait_until(&mut runner, &format!("shown: {tip}"), |runner| {
            shown_label_area(runner, tip).is_some()
        });
    }
}

fn top_of_first_character(runner: &TestingRunner) -> f32 {
    let shown = runner.find_many(|_, element| sss_zine_ui::shown_text_of(element));
    let layout = shown[0].layout();
    layout.geometry().cell_boxes((0, 1))[0].1 / shown[0].scale
}

// 縦書きのテキストの揃えの欄を押すと、列の字が動く。「下」では、3字の列が枠の下の端で終わる所まで下がり、「中央」では、その半分だけ下がる。「上」で、元に戻る。
#[test]
fn choosing_an_alignment_moves_the_characters_of_a_vertical_text() {
    let (_dir, mut runner) = selected_vertical_text("一二三");
    let room = FRAME.3 as f32 - FONT_SIZE * 3.;
    assert!(top_of_first_character(&runner).abs() < 0.5);

    press_choice(&mut runner, "下");
    assert!((top_of_first_character(&runner) - room).abs() < 0.5);

    press_choice(&mut runner, "中央");
    assert!((top_of_first_character(&runner) - room / 2.).abs() < 0.5);

    press_choice(&mut runner, "上");
    assert!(top_of_first_character(&runner).abs() < 0.5);
}
