use std::{
    fs,
    io::{Cursor, Write},
    path::{Path, PathBuf},
};

use freya_testing::prelude::*;
use image::RgbaImage;
use tempfile::TempDir;
use zip::{CompressionMethod, ZipWriter, write::SimpleFileOptions};

use super::exporting::export;
use super::format_dialog::close_dialog;
use super::leaving::press_discard;
use super::saving::{FakeDialog, show};
use super::selection::click_item;
use super::sheet_view::{Area, label_area};
use super::text::{click, text_areas};
use super::text_color::{is_dark, screen};
use super::typing::shown_texts;

const OPEN: &str = "開く";
const TEXT_OBJECT: &str = "テキストのオブジェクト";
const SHEET_AREA: Area = Area {
    left: 100.,
    top: 100.,
    width: 400.,
    height: 300.,
};
const NARROW: &str = "IIII";
const WRAPPED: &str = "Sample Sample Sample Sample";

#[derive(Clone, Copy)]
struct Spacing {
    text: &'static str,
    letter_spacing: i32,
    line_height: Option<u32>,
}

const PLAIN: Spacing = Spacing {
    text: NARROW,
    letter_spacing: 0,
    line_height: None,
};

fn file_with_spacing(dir: &Path, spacing: &Spacing, sheet: (u32, u32)) -> PathBuf {
    let line_height = spacing
        .line_height
        .map_or("null".to_owned(), |percent| percent.to_string());
    let manifest = format!(
        r#"{{"version": 1, "sheet": {{"width": {}, "height": {}}}, "objects": [{{"type": "text", "x": 100, "y": 100, "width": 400, "height": 300, "font_size": 48, "letter_spacing": {}, "line_height": {line_height}, "text": "{}"}}]}}"#,
        sheet.0, sheet.1, spacing.letter_spacing, spacing.text
    );
    let mut zip = ZipWriter::new(Cursor::new(Vec::new()));
    let options = SimpleFileOptions::default().compression_method(CompressionMethod::Stored);
    zip.start_file("manifest.json", options).unwrap();
    zip.write_all(manifest.as_bytes()).unwrap();
    let path = dir.join("spacing.zine");
    fs::write(&path, zip.finish().unwrap().into_inner()).unwrap();
    path
}

fn opened(dir: &TempDir, spacing: &Spacing, dialog: &FakeDialog) -> TestingRunner {
    opened_on(dir, spacing, (600, 500), dialog)
}

fn opened_on(
    dir: &TempDir,
    spacing: &Spacing,
    sheet: (u32, u32),
    dialog: &FakeDialog,
) -> TestingRunner {
    dialog.open(Some(file_with_spacing(dir.path(), spacing, sheet)));
    let mut runner = show(dir, dialog);
    let open = label_area(&runner, |text| text == OPEN).expect("missing the open button");
    click(&mut runner, open.center());
    press_discard(&mut runner);
    runner.sync_and_update();
    runner
}

#[derive(Debug)]
struct Extent {
    width: u32,
    height: u32,
}

fn extent_in(picture: &RgbaImage, area: Area) -> Extent {
    let bottom = ((area.top + area.height) as u32).min(picture.height());
    let right = ((area.left + area.width) as u32).min(picture.width());
    let dark: Vec<(u32, u32)> = (area.top.max(0.) as u32..bottom)
        .flat_map(|y| (area.left.max(0.) as u32..right).map(move |x| (x, y)))
        .filter(|(x, y)| is_dark(*picture.get_pixel(*x, *y)))
        .collect();
    let span = |value: fn(&(u32, u32)) -> u32| {
        let max = dark.iter().map(value).max().unwrap_or_default();
        let min = dark.iter().map(value).min().unwrap_or_default();
        max - min
    };
    Extent {
        width: span(|(x, _)| *x),
        height: span(|(_, y)| *y),
    }
}

fn screen_extent(spacing: &Spacing) -> Extent {
    let dir = TempDir::new().unwrap();
    let mut runner = opened(&dir, spacing, &FakeDialog::default());
    let area = text_areas(&runner)[0];
    extent_in(&screen(&mut runner), area)
}

fn selected_extent(spacing: &Spacing) -> Extent {
    let dir = TempDir::new().unwrap();
    let mut runner = opened(&dir, spacing, &FakeDialog::default());
    click_item(&mut runner, 0);
    close_dialog(&mut runner);
    let area = text_areas(&runner)[0];
    extent_in(&screen(&mut runner), area)
}

fn png_extent(spacing: &Spacing) -> Extent {
    let dir = TempDir::new().unwrap();
    let dialog = FakeDialog::exporting(dir.path().join("sample.png"));
    let mut runner = opened(&dir, spacing, &dialog);
    extent_in(&export(&mut runner, &dir), SHEET_AREA)
}

fn wide(spacing: &Spacing) -> Spacing {
    Spacing {
        letter_spacing: 100,
        text: spacing.text,
        ..*spacing
    }
}

fn tight(spacing: &Spacing) -> Spacing {
    Spacing {
        letter_spacing: -30,
        text: spacing.text,
        ..*spacing
    }
}

fn assert_spaced(plain: &Extent, wide: &Extent, tight: &Extent) {
    assert!(wide.width > plain.width + 100, "{plain:?} {wide:?}");
    assert!(tight.width + 20 < plain.width, "{plain:?} {tight:?}");
}

fn assert_heights(plain: &Extent, high: &Extent, low: &Extent) {
    assert!(high.height > plain.height + 40, "{plain:?} {high:?}");
    assert!(low.height + 15 < plain.height, "{plain:?} {low:?}");
}

const LINES: Spacing = Spacing {
    text: WRAPPED,
    letter_spacing: 0,
    line_height: None,
};

fn high() -> Spacing {
    Spacing {
        line_height: Some(250),
        ..LINES
    }
}

fn low() -> Spacing {
    Spacing {
        line_height: Some(50),
        ..LINES
    }
}

// 文字の間隔が広いテキストオブジェクトを開くと、画面の文字は、間隔が0%のときより広く並ぶ。間隔が負のときは、狭く並ぶ。
#[test]
fn letter_spacing_is_drawn_on_the_screen() {
    assert_spaced(
        &screen_extent(&PLAIN),
        &screen_extent(&wide(&PLAIN)),
        &screen_extent(&tight(&PLAIN)),
    );
}

// 行の高さを指定したテキストオブジェクトを開くと、画面の折り返した行は、「自動」のときより離れて、または近づいて描かれる。
#[test]
fn line_height_is_drawn_on_the_screen() {
    assert_heights(
        &screen_extent(&LINES),
        &screen_extent(&high()),
        &screen_extent(&low()),
    );
}

// 選択して文字を打てる形になったテキストオブジェクトも、文字の間隔と行の高さで描かれる。
#[test]
fn selected_text_object_is_drawn_with_the_spacing_on_the_screen() {
    assert_spaced(
        &selected_extent(&PLAIN),
        &selected_extent(&wide(&PLAIN)),
        &selected_extent(&tight(&PLAIN)),
    );
    assert_heights(
        &selected_extent(&LINES),
        &selected_extent(&high()),
        &selected_extent(&low()),
    );
}

// 書き出したPNGでも、文字の間隔は、画面と同じように描かれる。
#[test]
fn letter_spacing_is_drawn_in_the_exported_png() {
    assert_spaced(
        &png_extent(&PLAIN),
        &png_extent(&wide(&PLAIN)),
        &png_extent(&tight(&PLAIN)),
    );
}

// 書き出したPNGでも、行の高さは、画面と同じように描かれる。
#[test]
fn line_height_is_drawn_in_the_exported_png() {
    assert_heights(
        &png_extent(&LINES),
        &png_extent(&high()),
        &png_extent(&low()),
    );
}

type Edges = (f32, f32, f32, f32);

struct Boxes {
    font_size: f32,
    characters: Vec<Edges>,
    height: f32,
    line_height: Option<u32>,
}

fn drawn_boxes(runner: &TestingRunner) -> Vec<Boxes> {
    runner.find_many(|_, element| {
        if element.accessibility().builder.label() != Some(TEXT_OBJECT) {
            return None;
        }
        let shown = sss_zine_ui::shown_text_of(element)?;
        let layout = shown.layout();
        let end = shown.text.text().encode_utf16().count();
        Some(Boxes {
            font_size: layout.geometry().em(),
            characters: layout.geometry().cell_boxes((0, end)),
            height: layout.height(),
            line_height: shown.text.line_height().get(),
        })
    })
}

// 文字の間隔と行の高さは、フォントサイズに対する割合で描かれる。文字の間隔が25%なら、字の箱は、フォントサイズの12.5%だけ右に寄る。行の高さが150%なら、字の箱の高さは、フォントサイズの1.5倍を整数のpxに丸めた値である。台紙を縮めて見せるときも、割合は同じである。
#[test]
fn spacing_follows_the_font_size_also_when_the_sheet_is_scaled_down() {
    let spacing = Spacing {
        text: "I",
        letter_spacing: 25,
        line_height: Some(150),
    };
    for sheet in [(600, 500), (3000, 2500)] {
        let dir = TempDir::new().unwrap();
        let runner = opened_on(&dir, &spacing, sheet, &FakeDialog::default());

        let boxes = &drawn_boxes(&runner)[0];
        let (left, top, _, bottom) = boxes.characters[0];

        assert!(
            (left - boxes.font_size * 0.125).abs() < 0.05,
            "{sheet:?} {} {left}",
            boxes.font_size
        );
        assert!(
            (bottom - top - (boxes.font_size * 1.5).round()).abs() < 0.05,
            "{sheet:?} {} {top} {bottom}",
            boxes.font_size
        );
    }
}

// 文字の間隔が0%で、行の高さが「自動」のテキストオブジェクトは、間隔を足さず、行の高さを指定せずに描かれる。字の箱は、枠の左の端から、すき間なく並ぶ。
#[test]
fn default_spacing_adds_nothing_to_the_drawing() {
    let dir = TempDir::new().unwrap();
    let runner = opened(&dir, &PLAIN, &FakeDialog::default());

    let boxes = &drawn_boxes(&runner)[0];

    assert_eq!(boxes.characters.len(), 4);
    assert_eq!(boxes.characters[0].0, 0.);
    for pair in boxes.characters.windows(2) {
        assert!((pair[0].2 - pair[1].0).abs() < 0.01, "{pair:?}");
    }
    assert_eq!(boxes.line_height, None);
    assert!((boxes.characters[0].3 - boxes.height).abs() < 0.01);
}

fn caret_after_click(spacing: &Spacing, offset: (f32, f32)) -> usize {
    let dir = TempDir::new().unwrap();
    let mut runner = opened(&dir, spacing, &FakeDialog::default());
    click_item(&mut runner, 0);
    let area = text_areas(&runner)[0];
    click(&mut runner, (area.left + offset.0, area.top + offset.1));
    shown_texts(&runner)[0].cursor.expect("missing the caret")
}

// 文字の間隔が広いと、同じ位置をクリックしたときのカーソルは、間隔が0%のときより前になる。クリックの位置は、描いた文字の位置に合う。
#[test]
fn clicking_a_text_object_with_wide_letter_spacing_puts_the_caret_by_the_drawn_characters() {
    let plain = caret_after_click(&PLAIN, (100., 20.));
    let spaced = caret_after_click(&wide(&PLAIN), (100., 20.));

    assert_eq!(plain, 4);
    assert!((1..4).contains(&spaced), "{spaced}");
}

// 行の高さが高いと、同じ位置をクリックしたときのカーソルは、「自動」のときの2行目ではなく、1行目に入る。クリックの位置は、描いた行の位置に合う。
#[test]
fn clicking_a_text_object_with_a_high_line_height_puts_the_caret_in_the_drawn_line() {
    let plain = caret_after_click(&LINES, (5., 100.));
    let high = caret_after_click(&high(), (5., 100.));

    assert!(plain >= 14, "{plain}");
    assert!(high < 14, "{high}");
}

fn red_file(dir: &Path, spacing: &Spacing) -> PathBuf {
    let line_height = spacing
        .line_height
        .map_or("null".to_owned(), |percent| percent.to_string());
    let manifest = format!(
        r##"{{"version": 1, "sheet": {{"width": 600, "height": 500}}, "objects": [{{"type": "text", "x": 100, "y": 100, "width": 400, "height": 300, "font_size": 48, "color": "#ff0000", "letter_spacing": {}, "line_height": {line_height}, "text": "{}"}}]}}"##,
        spacing.letter_spacing, spacing.text
    );
    let mut zip = ZipWriter::new(Cursor::new(Vec::new()));
    let options = SimpleFileOptions::default().compression_method(CompressionMethod::Stored);
    zip.start_file("manifest.json", options).unwrap();
    zip.write_all(manifest.as_bytes()).unwrap();
    let path = dir.join("red.zine");
    fs::write(&path, zip.finish().unwrap().into_inner()).unwrap();
    path
}

fn red_bounds(picture: &RgbaImage, area: Area) -> [i64; 4] {
    let bottom = ((area.top + area.height) as u32).min(picture.height());
    let right = ((area.left + area.width) as u32).min(picture.width());
    let red: Vec<(u32, u32)> = (area.top.max(0.) as u32..bottom)
        .flat_map(|y| (area.left.max(0.) as u32..right).map(move |x| (x, y)))
        .filter(|(x, y)| {
            let [red, green, blue, _] = picture.get_pixel(*x, *y).0;
            red > 150 && green < 80 && blue < 80
        })
        .collect();
    let xs = red.iter().map(|(x, _)| i64::from(*x));
    let ys = red.iter().map(|(_, y)| i64::from(*y));
    [
        xs.clone().min().expect("no ink"),
        ys.clone().min().expect("no ink"),
        xs.max().expect("no ink"),
        ys.max().expect("no ink"),
    ]
}

// 選択して編集に入っても、横書きの文字のインクの位置は、選択していないときと1px以内で同じである。折り返し、文字の間隔、行の高さがあるときも、同じである。文字は赤で描き、黒いキャレットを数えない。
#[test]
fn ink_of_a_horizontal_text_stays_in_place_when_the_text_is_selected() {
    let spaced = Spacing {
        text: WRAPPED,
        letter_spacing: 20,
        line_height: Some(150),
    };
    let wrapped = Spacing {
        text: WRAPPED,
        ..PLAIN
    };
    for spacing in [PLAIN, wrapped, spaced] {
        let dir = TempDir::new().unwrap();
        let dialog = FakeDialog::default();
        dialog.open(Some(red_file(dir.path(), &spacing)));
        let mut runner = show(&dir, &dialog);
        let open = label_area(&runner, |text| text == OPEN).expect("missing the open button");
        click(&mut runner, open.center());
        press_discard(&mut runner);
        runner.sync_and_update();
        let area = text_areas(&runner)[0];
        let unselected = red_bounds(&screen(&mut runner), area);

        click_item(&mut runner, 0);
        close_dialog(&mut runner);
        let selected = red_bounds(&screen(&mut runner), area);

        for (side, (selected, unselected)) in selected.iter().zip(unselected).enumerate() {
            assert!(
                (selected - unselected).abs() <= 1,
                "side {side} of {:?}: {selected} {unselected}",
                spacing.text
            );
        }
    }
}
