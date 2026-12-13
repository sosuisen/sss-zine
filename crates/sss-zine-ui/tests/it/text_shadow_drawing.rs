use std::{
    fs,
    io::{Cursor, Write},
    path::{Path, PathBuf},
};

use freya_testing::prelude::*;
use image::{Rgba, RgbaImage};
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
const FONT_SIZE: f32 = 48.;

struct Shadow {
    on: bool,
    x: i32,
    y: i32,
    blur: i32,
}

const SHARP: Shadow = Shadow {
    on: true,
    x: 20,
    y: 20,
    blur: 0,
};

fn file_with_shadow(dir: &Path, shadow: &Shadow) -> PathBuf {
    let manifest = format!(
        r##"{{"version": 1, "sheet": {{"width": 600, "height": 400}}, "objects": [{{"type": "text", "x": 100, "y": 100, "width": 400, "height": 200, "font_size": {FONT_SIZE}, "shadow": {}, "shadow_x": {}, "shadow_y": {}, "shadow_blur": {}, "shadow_color": "#ff0000", "text": "Sample"}}]}}"##,
        shadow.on, shadow.x, shadow.y, shadow.blur
    );
    let mut zip = ZipWriter::new(Cursor::new(Vec::new()));
    let options = SimpleFileOptions::default().compression_method(CompressionMethod::Stored);
    zip.start_file("manifest.json", options).unwrap();
    zip.write_all(manifest.as_bytes()).unwrap();
    let path = dir.join("shadow.zine");
    fs::write(&path, zip.finish().unwrap().into_inner()).unwrap();
    path
}

fn opened(dir: &TempDir, shadow: &Shadow, dialog: &FakeDialog) -> TestingRunner {
    dialog.open(Some(file_with_shadow(dir.path(), shadow)));
    let mut runner = show(dir, dialog);
    let open = label_area(&runner, |text| text == OPEN).expect("missing the open button");
    click(&mut runner, open.center());
    press_discard(&mut runner);
    runner.sync_and_update();
    runner
}

fn is_red(pixel: Rgba<u8>) -> bool {
    let [red, green, blue, _] = pixel.0;
    red > 150 && green < 80 && blue < 80
}

fn is_tinted(pixel: Rgba<u8>) -> bool {
    let [red, green, _, _] = pixel.0;
    i32::from(red) - i32::from(green) > 20
}

#[derive(Debug, PartialEq)]
struct Bounds {
    left: f32,
    top: f32,
    right: f32,
    bottom: f32,
}

fn bounds(picture: &RgbaImage, area: Area, wanted: fn(Rgba<u8>) -> bool) -> Option<Bounds> {
    let right = ((area.left + area.width) as u32).min(picture.width());
    let bottom = ((area.top + area.height) as u32).min(picture.height());
    let found: Vec<(u32, u32)> = (area.top.max(0.) as u32..bottom)
        .flat_map(|y| (area.left.max(0.) as u32..right).map(move |x| (x, y)))
        .filter(|(x, y)| wanted(*picture.get_pixel(*x, *y)))
        .collect();
    (!found.is_empty()).then(|| Bounds {
        left: found.iter().map(|(x, _)| *x).min().unwrap() as f32,
        top: found.iter().map(|(_, y)| *y).min().unwrap() as f32,
        right: found.iter().map(|(x, _)| *x).max().unwrap() as f32,
        bottom: found.iter().map(|(_, y)| *y).max().unwrap() as f32,
    })
}

fn around(area: Area) -> Area {
    Area {
        left: area.left - FONT_SIZE,
        top: area.top - FONT_SIZE,
        width: area.width + FONT_SIZE * 2.,
        height: area.height + FONT_SIZE * 2.,
    }
}

fn screen_picture(shadow: &Shadow, selected: bool) -> (RgbaImage, Area) {
    let dir = TempDir::new().unwrap();
    let mut runner = opened(&dir, shadow, &FakeDialog::default());
    if selected {
        click_item(&mut runner, 0);
    }
    let area = around(text_areas(&runner)[0]);
    (screen(&mut runner), area)
}

fn png_picture(shadow: &Shadow) -> (RgbaImage, Area) {
    let dir = TempDir::new().unwrap();
    let dialog = FakeDialog::exporting(dir.path().join("sample.png"));
    let mut runner = opened(&dir, shadow, &dialog);
    let picture = export(&mut runner, &dir);
    let area = Area {
        left: 0.,
        top: 0.,
        width: picture.width() as f32,
        height: picture.height() as f32,
    };
    (picture, area)
}

fn shift(picture: &RgbaImage, area: Area) -> (f32, f32) {
    let ink = bounds(picture, area, is_dark).expect("missing the characters");
    let shadow = bounds(picture, area, is_red).expect("missing the shadow");
    (shadow.left - ink.left, shadow.top - ink.top)
}

fn assert_shifted_by(shift: (f32, f32), expected: f32) {
    assert!(
        (shift.0 - expected).abs() <= 2. && (shift.1 - expected).abs() <= 2.,
        "{shift:?} {expected}"
    );
}

fn tinted_width(picture: &RgbaImage, area: Area) -> f32 {
    let tinted = bounds(picture, area, is_tinted).expect("missing the shadow");
    tinted.right - tinted.left
}

// 影がオンのテキストオブジェクトを開くと、画面に、影の色で、文字を右下にフォントサイズの20%（48pxの文字で9.6px）ずらした影が描かれる。
#[test]
fn shadow_is_drawn_shifted_on_the_screen() {
    let (picture, area) = screen_picture(&SHARP, false);

    assert_shifted_by(shift(&picture, area), FONT_SIZE * 0.2);
}

// 横と縦のずれが負のときは、影は、文字の左上にずれて描かれる。
#[test]
fn negative_offsets_draw_the_shadow_up_and_to_the_left() {
    let (picture, area) = screen_picture(
        &Shadow {
            x: -20,
            y: -20,
            ..SHARP
        },
        false,
    );

    assert_shifted_by(shift(&picture, area), -FONT_SIZE * 0.2);
}

// 影がオフのテキストオブジェクトは、ずれ、ぼかし、色を持っていても、影の色の画素を描かない。
#[test]
fn shadow_that_is_off_is_not_drawn() {
    let (picture, area) = screen_picture(&Shadow { on: false, ..SHARP }, false);

    assert_eq!(bounds(&picture, area, is_tinted), None);
}

// ぼかしを20%にすると、影の色が混じる範囲は、ぼかしが0%のときより、横に広がる。
#[test]
fn blurred_shadow_spreads_wider_than_a_sharp_one() {
    let (sharp, sharp_area) = screen_picture(&SHARP, false);
    let (blurred, blurred_area) = screen_picture(&Shadow { blur: 20, ..SHARP }, false);

    let sharp = tinted_width(&sharp, sharp_area);
    let blurred = tinted_width(&blurred, blurred_area);
    assert!(blurred > sharp + 8., "{sharp} {blurred}");
}

// 選択して文字を打てる形になったテキストオブジェクトにも、選択していないときと同じ大きさの影が、ほぼ同じ位置（3px以内）に描かれる。
#[test]
fn selected_text_object_is_drawn_with_the_same_shadow() {
    let (plain, plain_area) = screen_picture(&SHARP, false);
    let (selected, selected_area) = screen_picture(&SHARP, true);

    let plain = bounds(&plain, plain_area, is_red).expect("missing the shadow");
    let selected = bounds(&selected, selected_area, is_red).expect("missing the shadow");
    let size = |bounds: &Bounds| (bounds.right - bounds.left, bounds.bottom - bounds.top);
    assert_eq!(size(&selected), size(&plain));
    assert!(
        (selected.left - plain.left).abs() <= 3. && (selected.top - plain.top).abs() <= 3.,
        "{plain:?} {selected:?}"
    );
}

// 書き出したPNGでも、影は、文字を右下にずらして描かれる。影がオフなら描かれない。
#[test]
fn shadow_is_drawn_shifted_in_the_exported_png() {
    let (picture, area) = png_picture(&SHARP);
    assert_shifted_by(shift(&picture, area), FONT_SIZE * 0.2);

    let (picture, area) = png_picture(&Shadow { on: false, ..SHARP });
    assert_eq!(bounds(&picture, area, is_tinted), None);
}

// 書き出したPNGでも、ぼかしを20%にすると、影の色が混じる範囲は、ぼかしが0%のときより、横に広がる。
#[test]
fn blurred_shadow_spreads_wider_in_the_exported_png() {
    let (sharp, sharp_area) = png_picture(&SHARP);
    let (blurred, blurred_area) = png_picture(&Shadow { blur: 20, ..SHARP });

    let sharp = tinted_width(&sharp, sharp_area);
    let blurred = tinted_width(&blurred, blurred_area);
    assert!(blurred > sharp + 8., "{sharp} {blurred}");
}
