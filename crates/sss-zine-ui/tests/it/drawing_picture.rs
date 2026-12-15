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
use super::opening::press_open;
use super::saving::{FakeDialog, show};
use super::sheet_view::{painted_color, sheet_area, show_sheet_with_dialogs};

const RED: Rgba<u8> = Rgba([255, 0, 0, 255]);
const WHITE: [u8; 3] = [255, 255, 255];
const WINDOW: (f32, f32) = (1024., 768.);
const SHEET_WIDTH: f32 = 300.;
const FRAME: Frame = Frame {
    x: 20,
    y: 30,
    width: 100,
    height: 60,
};
const LEFT_HALF_RED: &str = r##"<svg xmlns="http://www.w3.org/2000/svg" width="10" height="10" viewBox="0 0 10 10" preserveAspectRatio="xMidYMid meet"><rect width="5" height="10" fill="#ff0000"/></svg>"##;

#[derive(Clone, Copy)]
struct Frame {
    x: u32,
    y: u32,
    width: u32,
    height: u32,
}

impl Frame {
    fn contains(self, (x, y): (u32, u32)) -> bool {
        (self.x..self.x + self.width).contains(&x) && (self.y..self.y + self.height).contains(&y)
    }

    fn left_half(self) -> Self {
        Self {
            width: self.width / 2,
            ..self
        }
    }
}

fn file_with_a_drawing(dir: &Path, frame: Frame, svg: &str) -> PathBuf {
    let Frame {
        x,
        y,
        width,
        height,
    } = frame;
    let manifest = format!(
        r#"{{
        "version": 1,
        "sheet": {{ "width": 300, "height": 200 }},
        "objects": [{{
            "type": "drawing",
            "x": {x}, "y": {y}, "width": {width}, "height": {height},
            "plugin": "shapes/sample.wasm",
            "plugin_version": 1,
            "arguments": [],
            "file": "drawings/1.svg"
        }}]
    }}"#
    );
    let mut zip = ZipWriter::new(Cursor::new(Vec::new()));
    let options = SimpleFileOptions::default().compression_method(CompressionMethod::Stored);
    zip.start_file("manifest.json", options).unwrap();
    zip.write_all(manifest.as_bytes()).unwrap();
    zip.start_file("drawings/1.svg", options).unwrap();
    zip.write_all(svg.as_bytes()).unwrap();
    let path = dir.join("drawing.zine");
    fs::write(&path, zip.finish().unwrap().into_inner()).unwrap();
    path
}

fn exported(svg: &str) -> RgbaImage {
    let dir = TempDir::new().unwrap();
    let dialog = FakeDialog::opening(file_with_a_drawing(dir.path(), FRAME, svg));
    dialog.export(Some(dir.path().join("sample.png")));
    let mut runner = show(&dir, &dialog);
    press_open(&mut runner);
    export(&mut runner, &dir)
}

fn red_pixels(picture: &RgbaImage) -> Vec<(u32, u32)> {
    picture
        .enumerate_pixels()
        .filter(|(_, _, pixel)| **pixel == RED)
        .map(|(x, y, _)| (x, y))
        .collect()
}

// 描画オブジェクトの絵は、PNGに描かれる。SVGの`viewBox`は、枠いっぱいに、縦横の比を保たずに伸び縮みする。`preserveAspectRatio`に比を保つ値が書いてあっても、保たない。左半分が赤いSVGは、枠の左半分だけを赤くする。
#[test]
fn png_has_the_picture_stretched_to_the_frame() {
    let picture = exported(LEFT_HALF_RED);

    let red = red_pixels(&picture);
    let left_half = FRAME.left_half();
    assert_eq!(red.len(), (left_half.width * left_half.height) as usize);
    assert!(
        red.iter().all(|pixel| left_half.contains(*pixel)),
        "{red:?}"
    );
}

fn opened(dir: &TempDir, svg: &str, display_scale: f64) -> TestingRunner {
    let dialog = FakeDialog::opening(file_with_a_drawing(dir.path(), FRAME, svg));
    let mut runner = show_sheet_with_dialogs(
        dir.path(),
        (
            WINDOW.0 * display_scale as f32,
            WINDOW.1 * display_scale as f32,
        ),
        (600, 400),
        display_scale,
        dialog.dialogs(),
    );
    press_open(&mut runner);
    runner
}

fn color_on_the_sheet(runner: &mut TestingRunner, (x, y): (u32, u32)) -> [u8; 3] {
    let sheet = sheet_area(runner);
    painted_color(runner, (sheet.left + x as f32, sheet.top + y as f32))
}

// 開いたファイルの描画オブジェクトは、台紙に、枠いっぱいに伸び縮みした絵で描かれる。左半分が赤いSVGは、枠の左半分を赤くし、右半分と枠の外は台紙の白のままである。
#[test]
fn picture_of_an_opened_drawing_is_shown_stretched_to_its_frame() {
    let dir = TempDir::new().unwrap();
    let mut runner = opened(&dir, LEFT_HALF_RED, 1.);

    let middle = FRAME.y + FRAME.height / 2;
    assert_eq!(
        color_on_the_sheet(&mut runner, (FRAME.x + 2, middle)),
        RED.0[..3]
    );
    assert_eq!(
        color_on_the_sheet(&mut runner, (FRAME.x + 47, middle)),
        RED.0[..3]
    );
    assert_eq!(
        color_on_the_sheet(&mut runner, (FRAME.x + 53, middle)),
        WHITE
    );
    assert_eq!(
        color_on_the_sheet(&mut runner, (FRAME.x - 3, middle)),
        WHITE
    );
}

fn stripes(width: u32) -> String {
    let rects: String = (0..width)
        .step_by(2)
        .map(|x| format!(r##"<rect x="{x}" width="1" height="1" fill="#ff0000"/>"##))
        .collect();
    format!(
        r#"<svg xmlns="http://www.w3.org/2000/svg" width="{width}" height="1" viewBox="0 0 {width} 1">{rects}</svg>"#
    )
}

fn pure_red_in_the_middle_row(runner: &mut TestingRunner) -> usize {
    let sheet = sheet_area(runner);
    let scale = sheet.width / SHEET_WIDTH;
    let screen = image::load_from_memory(runner.render().as_bytes())
        .unwrap()
        .to_rgb8();
    let to_screen = |sheet_side: f32, length: u32| (sheet_side + length as f32 * scale) as u32;
    let y = to_screen(sheet.top, FRAME.y + FRAME.height / 2);
    (to_screen(sheet.left, FRAME.x)..to_screen(sheet.left, FRAME.x + FRAME.width))
        .filter(|x| screen.get_pixel(*x, y).0 == RED.0[..3])
        .count()
}

// 画面の倍率が2倍のときは、絵は、画面の画素の数のビットマップに描かれ、ぼやけない。画面の1画素の幅の縞は、縞のまま赤く描かれる。
#[test]
fn picture_is_drawn_at_the_scale_of_the_display() {
    let dir = TempDir::new().unwrap();
    let mut runner = opened(&dir, &stripes(FRAME.width * 2), 2.);

    let red = pure_red_in_the_middle_row(&mut runner);

    assert!(red >= FRAME.width as usize / 2, "{red}");
}
