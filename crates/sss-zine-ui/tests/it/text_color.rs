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
use super::format_dialog::close_dialog;
use super::leaving::press_discard;
use super::saving::{FakeDialog, show};
use super::selection::click_item;
use super::sheet_view::{Area, label_area};
use super::text::{click, text_areas};

const OPEN: &str = "開く";

fn file_with_a_color(dir: &Path, color: &str) -> PathBuf {
    let manifest = format!(
        r#"{{"version": 1, "sheet": {{"width": 600, "height": 400}}, "objects": [{{"type": "text", "x": 100, "y": 150, "width": 400, "height": 100, "font_size": 64, "color": "{color}", "text": "Sample"}}]}}"#
    );
    let mut zip = ZipWriter::new(Cursor::new(Vec::new()));
    let options = SimpleFileOptions::default().compression_method(CompressionMethod::Stored);
    zip.start_file("manifest.json", options).unwrap();
    zip.write_all(manifest.as_bytes()).unwrap();
    let path = dir.join("color.zine");
    fs::write(&path, zip.finish().unwrap().into_inner()).unwrap();
    path
}

fn opened(dir: &TempDir, color: &str, dialog: &FakeDialog) -> TestingRunner {
    dialog.open(Some(file_with_a_color(dir.path(), color)));
    let mut runner = show(dir, dialog);
    let open = label_area(&runner, |text| text == OPEN).expect("missing the open button");
    click(&mut runner, open.center());
    press_discard(&mut runner);
    runner.sync_and_update();
    runner
}

pub(super) fn is_dark(pixel: Rgba<u8>) -> bool {
    pixel.0[..3].iter().all(|channel| *channel < 128)
}

fn is_red(pixel: Rgba<u8>) -> bool {
    let [red, green, blue, _] = pixel.0;
    red > 150 && green < 80 && blue < 80
}

pub(super) fn placed_pixels_in(picture: &RgbaImage, area: Area) -> Vec<(u32, Rgba<u8>)> {
    let (left, top) = (area.left.max(0.) as u32, area.top.max(0.) as u32);
    let (right, bottom) = (
        (area.left + area.width) as u32,
        (area.top + area.height) as u32,
    );
    (top..bottom.min(picture.height()))
        .flat_map(|y| (left..right.min(picture.width())).map(move |x| (x, y)))
        .map(|(x, y)| (x, *picture.get_pixel(x, y)))
        .collect()
}

pub(super) fn pixels_in(picture: &RgbaImage, area: Area) -> Vec<Rgba<u8>> {
    placed_pixels_in(picture, area)
        .into_iter()
        .map(|(_, pixel)| pixel)
        .collect()
}

pub(super) fn screen(runner: &mut TestingRunner) -> RgbaImage {
    image::load_from_memory(runner.render().as_bytes())
        .unwrap()
        .to_rgba8()
}

fn assert_drawn_in_red(pixels: &[Rgba<u8>]) {
    assert!(pixels.iter().any(|pixel| is_red(*pixel)));
    assert!(!pixels.iter().any(|pixel| is_dark(*pixel)));
}

// 赤い文字のテキストオブジェクトを開くと、画面の文字は、赤で描かれる。黒では描かれない。
#[test]
fn text_object_opened_with_a_color_is_drawn_in_that_color() {
    let dir = TempDir::new().unwrap();
    let dialog = FakeDialog::default();
    let mut runner = opened(&dir, "#ff0000", &dialog);

    let area = text_areas(&runner)[0];
    let picture = screen(&mut runner);

    assert_drawn_in_red(&pixels_in(&picture, area));
}

// 選択して文字を打てる形になったテキストオブジェクトも、文字はその色で描かれる。黒いのは、幅が数ピクセルのカーソルだけである。
#[test]
fn selected_text_object_is_drawn_in_its_color() {
    let dir = TempDir::new().unwrap();
    let dialog = FakeDialog::default();
    let mut runner = opened(&dir, "#FF0000", &dialog);

    click_item(&mut runner, 0);
    close_dialog(&mut runner);
    let area = text_areas(&runner)[0];
    let picture = screen(&mut runner);

    let pixels = placed_pixels_in(&picture, area);
    assert!(pixels.iter().any(|(_, pixel)| is_red(*pixel)));
    let dark: Vec<u32> = pixels
        .iter()
        .filter(|(_, pixel)| is_dark(*pixel))
        .map(|(x, _)| *x)
        .collect();
    let width = dark
        .iter()
        .max()
        .zip(dark.iter().min())
        .map_or(0, |(right, left)| right - left);
    assert!(width <= 4, "{width}");
}

// 書き出したPNGでも、テキストオブジェクトの文字は、その色で描かれる。枠は、台紙の上から150pxから250px、左から100pxから500pxまでである。
#[test]
fn exported_png_draws_the_characters_in_their_color() {
    let dir = TempDir::new().unwrap();
    let dialog = FakeDialog::exporting(dir.path().join("sample.png"));
    let mut runner = opened(&dir, "#ff0000", &dialog);

    let picture = export(&mut runner, &dir);

    let area = Area {
        left: 100.,
        top: 150.,
        width: 400.,
        height: 100.,
    };
    assert_drawn_in_red(&pixels_in(&picture, area));
}
