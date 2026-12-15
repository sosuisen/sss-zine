use std::{
    fs,
    io::{Cursor, Write},
    path::{Path, PathBuf},
};

use image::{Rgba, RgbaImage};
use tempfile::TempDir;
use zip::{CompressionMethod, ZipWriter, write::SimpleFileOptions};

use super::exporting::export;
use super::opening::press_open;
use super::saving::{FakeDialog, show};

const RED: Rgba<u8> = Rgba([255, 0, 0, 255]);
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
