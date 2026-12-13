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
use super::leaving::press_discard;
use super::saving::{FakeDialog, show};
use super::selection::click_item;
use super::sheet_view::{Area, label_area};
use super::text::{click, text_areas};
use super::text_color::{is_dark, screen};

const OPEN: &str = "開く";
const SHEET_AREA: Area = Area {
    left: 100.,
    top: 100.,
    width: 400.,
    height: 200.,
};
const LONG_TEXT: &str = "Sample Sample Sample Sample Sample Sample";

struct Format {
    text: &'static str,
    bold: bool,
    italic: bool,
    align: &'static str,
}

const PLAIN: Format = Format {
    text: "Sample",
    bold: false,
    italic: false,
    align: "left",
};

fn file_with_format(dir: &Path, format: &Format) -> PathBuf {
    let manifest = format!(
        r#"{{"version": 1, "sheet": {{"width": 600, "height": 400}}, "objects": [{{"type": "text", "x": 100, "y": 100, "width": 400, "height": 200, "font_size": 48, "bold": {}, "italic": {}, "align": "{}", "text": "{}"}}]}}"#,
        format.bold, format.italic, format.align, format.text
    );
    let mut zip = ZipWriter::new(Cursor::new(Vec::new()));
    let options = SimpleFileOptions::default().compression_method(CompressionMethod::Stored);
    zip.start_file("manifest.json", options).unwrap();
    zip.write_all(manifest.as_bytes()).unwrap();
    let path = dir.join("format.zine");
    fs::write(&path, zip.finish().unwrap().into_inner()).unwrap();
    path
}

fn opened(dir: &TempDir, format: &Format, dialog: &FakeDialog) -> TestingRunner {
    dialog.open(Some(file_with_format(dir.path(), format)));
    let mut runner = show(dir, dialog);
    let open = label_area(&runner, |text| text == OPEN).expect("missing the open button");
    click(&mut runner, open.center());
    press_discard(&mut runner);
    runner.sync_and_update();
    runner
}

#[derive(Debug)]
struct Ink {
    count: usize,
    left: f32,
    right: f32,
    top_mean: f32,
    bottom_mean: f32,
}

fn ink_in(picture: &RgbaImage, area: Area) -> Ink {
    let bottom = ((area.top + area.height) as u32).min(picture.height());
    let right = ((area.left + area.width) as u32).min(picture.width());
    let dark: Vec<(u32, u32)> = (area.top.max(0.) as u32..bottom)
        .flat_map(|y| (area.left.max(0.) as u32..right).map(move |x| (x, y)))
        .filter(|(x, y)| is_dark(*picture.get_pixel(*x, *y)))
        .collect();
    ink_of(&dark, area)
}

fn ink_of(dark: &[(u32, u32)], area: Area) -> Ink {
    let top = dark.iter().map(|(_, y)| *y).min().unwrap_or_default();
    let bottom = dark.iter().map(|(_, y)| *y).max().unwrap_or_default();
    let middle = (top + bottom) / 2;
    let mean = |is_wanted: &dyn Fn(u32) -> bool| {
        let xs: Vec<f32> = dark
            .iter()
            .filter(|(_, y)| is_wanted(*y))
            .map(|(x, _)| *x as f32)
            .collect();
        xs.iter().sum::<f32>() / xs.len().max(1) as f32
    };
    Ink {
        count: dark.len(),
        left: dark.iter().map(|(x, _)| *x).min().unwrap_or_default() as f32 - area.left,
        right: area.right() - dark.iter().map(|(x, _)| *x).max().unwrap_or_default() as f32,
        top_mean: mean(&|y| y < middle),
        bottom_mean: mean(&|y| y >= middle),
    }
}

fn leaning(ink: &Ink) -> f32 {
    ink.top_mean - ink.bottom_mean
}

fn screen_ink(format: &Format) -> Ink {
    let dir = TempDir::new().unwrap();
    let mut runner = opened(&dir, format, &FakeDialog::default());
    let area = text_areas(&runner)[0];
    let picture = screen(&mut runner);
    ink_in(&picture, area)
}

fn png_ink(format: &Format) -> Ink {
    let dir = TempDir::new().unwrap();
    let dialog = FakeDialog::exporting(dir.path().join("sample.png"));
    let mut runner = opened(&dir, format, &dialog);
    let picture = export(&mut runner, &dir);
    ink_in(&picture, SHEET_AREA)
}

fn assert_bold(plain: &Ink, bold: &Ink) {
    assert!(bold.count * 10 > plain.count * 11, "{plain:?} {bold:?}");
}

fn assert_italic(plain: &Ink, italic: &Ink) {
    assert!(
        leaning(italic) > leaning(plain) + 2.,
        "{plain:?} {italic:?}"
    );
}

fn assert_right(plain: &Ink, right: &Ink) {
    assert!(right.right < 15., "{right:?}");
    assert!(right.left > plain.left + 50., "{plain:?} {right:?}");
}

fn assert_centered(centered: &Ink) {
    assert!(
        (centered.left - centered.right).abs() < 20. && centered.left > 30.,
        "{centered:?}"
    );
}

fn assert_justified(plain: &Ink, justified: &Ink) {
    assert!(justified.right < plain.right, "{plain:?} {justified:?}");
    assert!(justified.right < 15., "{justified:?}");
}

const SLANT: Format = Format {
    text: "llll",
    ..PLAIN
};

// 太字のテキストオブジェクトを開くと、画面の文字は、太字でないときより太く描かれる。
#[test]
fn bold_text_object_is_drawn_bolder_on_the_screen() {
    assert_bold(
        &screen_ink(&PLAIN),
        &screen_ink(&Format {
            bold: true,
            ..PLAIN
        }),
    );
}

// 斜体のテキストオブジェクトを開くと、画面の文字は、上の部分が右に寄るように傾いて描かれる。
#[test]
fn italic_text_object_is_drawn_leaning_on_the_screen() {
    assert_italic(
        &screen_ink(&SLANT),
        &screen_ink(&Format {
            italic: true,
            ..SLANT
        }),
    );
}

// 右揃えと中央揃えのテキストオブジェクトを開くと、画面の1行は、枠の右の端と、枠の中央に描かれる。
#[test]
fn right_and_center_aligned_text_objects_are_drawn_there_on_the_screen() {
    let plain = screen_ink(&PLAIN);

    assert_right(
        &plain,
        &screen_ink(&Format {
            align: "right",
            ..PLAIN
        }),
    );
    assert_centered(&screen_ink(&Format {
        align: "center",
        ..PLAIN
    }));
}

// 両端揃えのテキストオブジェクトを開くと、画面の折り返した行は、右の端まで伸ばして描かれる。左揃えでは伸ばさない。
#[test]
fn justified_text_object_is_stretched_to_the_right_side_on_the_screen() {
    let left = Format {
        text: LONG_TEXT,
        ..PLAIN
    };
    assert_justified(
        &screen_ink(&left),
        &screen_ink(&Format {
            align: "justify",
            ..left
        }),
    );
}

// 空白のない日本語の折り返した行は、両端揃えにしても、左揃えと同じ位置で終わる。伸ばされない。
#[test]
fn justified_japanese_text_without_spaces_is_not_stretched() {
    let left = Format {
        text: "あいうえおかきくけこさしすせそたちつてと",
        ..PLAIN
    };

    let plain = screen_ink(&left);
    let justified = screen_ink(&Format {
        align: "justify",
        ..left
    });

    assert!(
        (justified.right - plain.right).abs() < 2.,
        "{plain:?} {justified:?}"
    );
}

// 選択して文字を打てる形になったテキストオブジェクトも、太字で描かれる。
#[test]
fn selected_bold_text_object_is_drawn_bolder_on_the_screen() {
    let selected_ink = |format: &Format| {
        let dir = TempDir::new().unwrap();
        let mut runner = opened(&dir, format, &FakeDialog::default());
        click_item(&mut runner, 0);
        let area = text_areas(&runner)[0];
        let picture = screen(&mut runner);
        ink_in(&picture, area)
    };

    assert_bold(
        &selected_ink(&PLAIN),
        &selected_ink(&Format {
            bold: true,
            ..PLAIN
        }),
    );
}

// 書き出したPNGでも、太字のテキストオブジェクトの文字は、太字でないときより太く描かれる。
#[test]
fn bold_text_object_is_drawn_bolder_in_the_exported_png() {
    assert_bold(
        &png_ink(&PLAIN),
        &png_ink(&Format {
            bold: true,
            ..PLAIN
        }),
    );
}

// 書き出したPNGでも、斜体のテキストオブジェクトの文字は、傾いて描かれる。
#[test]
fn italic_text_object_is_drawn_leaning_in_the_exported_png() {
    assert_italic(
        &png_ink(&SLANT),
        &png_ink(&Format {
            italic: true,
            ..SLANT
        }),
    );
}

// 書き出したPNGでも、右揃えと中央揃えのテキストオブジェクトの1行は、枠の右の端と、枠の中央に描かれる。
#[test]
fn right_and_center_aligned_text_objects_are_drawn_there_in_the_exported_png() {
    let plain = png_ink(&PLAIN);

    assert_right(
        &plain,
        &png_ink(&Format {
            align: "right",
            ..PLAIN
        }),
    );
    assert_centered(&png_ink(&Format {
        align: "center",
        ..PLAIN
    }));
}

// 書き出したPNGでも、両端揃えのテキストオブジェクトの折り返した行は、右の端まで伸ばして描かれる。
#[test]
fn justified_text_object_is_stretched_to_the_right_side_in_the_exported_png() {
    let left = Format {
        text: LONG_TEXT,
        ..PLAIN
    };
    assert_justified(
        &png_ink(&left),
        &png_ink(&Format {
            align: "justify",
            ..left
        }),
    );
}
