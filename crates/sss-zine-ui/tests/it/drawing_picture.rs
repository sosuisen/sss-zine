use std::{
    fs,
    io::{Cursor, Write},
    path::{Path, PathBuf},
};

use drawing_function_api::{check_svg_limits, limits};
use freya_testing::prelude::*;
use image::{Rgb, RgbImage, Rgba, RgbaImage};
use sss_zine_ui::{bitmap_draws, direct_paints, svg_reads};
use tempfile::TempDir;
use zip::{CompressionMethod, ZipWriter, write::SimpleFileOptions};

use super::dragging::drag;
use super::drawing_menu::{PROBE, PROBE_NAME, open_menu, press, put};
use super::exporting::export;
use super::leaving::press_open as press_open_without_changes;
use super::opening::press_open;
use super::saving::{FakeDialog, show};
use super::selection::{click_item, frame_areas};
use super::sheet_view::{
    assert_near, painted_color, plain_png, sheet_area, show_sheet_with_dialogs,
};
use super::text::{click, items, labelled_areas};
use super::zooming::press_with_shortcut_key;

pub(super) const RED: Rgba<u8> = Rgba([255, 0, 0, 255]);
const WHITE: [u8; 3] = [255, 255, 255];
const WINDOW: (f32, f32) = (1024., 768.);
const DRAWING: &str = "描画オブジェクト";
const THUMBNAIL: &str = "サムネイル";
const SHEET: (u32, u32) = (300, 200);
const SHEET_WIDTH: f32 = SHEET.0 as f32;
const FRAME: Frame = Frame {
    x: 22,
    y: 30,
    width: 100,
    height: 60,
};
const LEFT_HALF_RED: &str = r##"<svg xmlns="http://www.w3.org/2000/svg" width="10" height="10" viewBox="0 0 10 10" preserveAspectRatio="xMidYMid meet"><rect width="5" height="10" fill="#ff0000"/></svg>"##;

#[derive(Clone, Copy)]
pub(super) struct Frame {
    pub(super) x: u32,
    pub(super) y: u32,
    pub(super) width: u32,
    pub(super) height: u32,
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

fn file_with_a_drawing(dir: &Path, sheet: (u32, u32), frame: Frame, svg: &str) -> PathBuf {
    file_with_drawings(dir, sheet, &[(frame, svg)])
}

pub(super) fn file_with_drawings(
    dir: &Path,
    (sheet_width, sheet_height): (u32, u32),
    drawings: &[(Frame, &str)],
) -> PathBuf {
    let objects: Vec<String> = drawings
        .iter()
        .enumerate()
        .map(|(index, (frame, _))| {
            let Frame {
                x,
                y,
                width,
                height,
            } = frame;
            format!(
                r#"{{
            "type": "drawing",
            "x": {x}, "y": {y}, "width": {width}, "height": {height},
            "plugin": "shapes/sample.wasm",
            "plugin_version": 1,
            "arguments": [],
            "file": "drawings/{}.svg"
        }}"#,
                index + 1
            )
        })
        .collect();
    let manifest = format!(
        r#"{{
        "version": 1,
        "sheet": {{ "width": {sheet_width}, "height": {sheet_height} }},
        "objects": [{}]
    }}"#,
        objects.join(",")
    );
    let mut zip = ZipWriter::new(Cursor::new(Vec::new()));
    let options = SimpleFileOptions::default().compression_method(CompressionMethod::Stored);
    zip.start_file("manifest.json", options).unwrap();
    zip.write_all(manifest.as_bytes()).unwrap();
    for (index, (_, svg)) in drawings.iter().enumerate() {
        zip.start_file(format!("drawings/{}.svg", index + 1), options)
            .unwrap();
        zip.write_all(svg.as_bytes()).unwrap();
    }
    let path = dir.join("drawing.zine");
    fs::write(&path, zip.finish().unwrap().into_inner()).unwrap();
    path
}

fn exported(sheet: (u32, u32), frame: Frame, svg: &str) -> RgbaImage {
    let dir = TempDir::new().unwrap();
    let dialog = FakeDialog::opening(file_with_a_drawing(dir.path(), sheet, frame, svg));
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
    let picture = exported(SHEET, FRAME, LEFT_HALF_RED);

    let red = red_pixels(&picture);
    let left_half = FRAME.left_half();
    assert_eq!(red.len(), (left_half.width * left_half.height) as usize);
    assert!(
        red.iter().all(|pixel| left_half.contains(*pixel)),
        "{red:?}"
    );
}

pub(super) fn opened(dir: &TempDir, svg: &str, display_scale: f64) -> TestingRunner {
    let dialog = FakeDialog::opening(file_with_a_drawing(dir.path(), SHEET, FRAME, svg));
    opened_with(dir, &dialog, display_scale)
}

fn opened_with(dir: &TempDir, dialog: &FakeDialog, display_scale: f64) -> TestingRunner {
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
    assert_opened(&runner);
    runner
}

fn assert_opened(runner: &TestingRunner) {
    let [item] = &items(runner)[..] else {
        panic!("one item");
    };
    assert_eq!(item.name, "shapes/sample");
    assert_eq!(labelled_areas(runner, DRAWING).len(), 1);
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
    pure_red_in_the_row(runner, FRAME.y + FRAME.height / 2)
}

fn pure_red_in_the_row(runner: &mut TestingRunner, row: u32) -> usize {
    let sheet = sheet_area(runner);
    let scale = sheet.width / SHEET_WIDTH;
    let screen = image::load_from_memory(runner.render().as_bytes())
        .unwrap()
        .to_rgb8();
    let to_screen = |sheet_side: f32, length: u32| (sheet_side + length as f32 * scale) as u32;
    let y = to_screen(sheet.top, row);
    (to_screen(sheet.left, FRAME.x)..to_screen(sheet.left, FRAME.x + FRAME.width))
        .filter(|x| screen.get_pixel(*x, y).0 == RED.0[..3])
        .count()
}

// 画面の倍率が2倍のときは、重い絵は、画面の画素の数のビットマップに描かれ、ぼやけない。画面の1画素の幅の縞は、縞のまま赤く描かれる。
#[test]
fn picture_is_drawn_at_the_scale_of_the_display() {
    let dir = TempDir::new().unwrap();
    let mut runner = opened(&dir, &heavy(&stripes(FRAME.width * 2)), 2.);

    let red = pure_red_in_the_middle_row(&mut runner);

    assert!(red >= FRAME.width as usize / 2, "{red}");
}

// 台紙を拡大すると、重い絵は、拡大した大きさのビットマップに描き直され、ぼやけない。125%の台紙で画面の1画素の幅になる縞は、拡大した後に、枠の中ほどでも下の端の近くでも、縞のまま赤く描かれる。
#[test]
fn picture_is_drawn_again_when_the_sheet_is_zoomed() {
    let dir = TempDir::new().unwrap();
    let mut runner = opened(&dir, &heavy(&stripes(FRAME.width * 5 / 4)), 1.);

    press_with_shortcut_key(&mut runner, "+");

    assert_eq!(sheet_area(&runner).width, SHEET_WIDTH * 1.25);
    for row in [FRAME.y + FRAME.height / 2, FRAME.y + FRAME.height - 2] {
        let red = pure_red_in_the_row(&mut runner, row);
        assert!(red >= FRAME.width as usize / 2, "{row} {red}");
    }
}

pub(super) fn heavy(svg: &str) -> String {
    let heavy = svg.replacen("</svg>", &format!("{}</svg>", "<g/>".repeat(500)), 1);
    assert!(check_svg_limits(&heavy).unwrap() > 500);
    heavy
}

pub(super) const RED_SQUARE: &str = r##"<rect width="10" height="10" fill="#ff0000"/>"##;

pub(super) fn svg_of(body: &str) -> String {
    format!(
        r#"<svg xmlns="http://www.w3.org/2000/svg" xmlns:xlink="http://www.w3.org/1999/xlink" width="10" height="10" viewBox="0 0 10 10">{body}</svg>"#
    )
}

fn red_on_the_screen(runner: &mut TestingRunner) -> usize {
    let sheet = sheet_area(runner);
    let screen = image::load_from_memory(runner.render().as_bytes())
        .unwrap()
        .to_rgb8();
    let to_screen = |sheet_side: f32, length: u32| (sheet_side + length as f32) as u32;
    (to_screen(sheet.top, FRAME.y)..to_screen(sheet.top, FRAME.y + FRAME.height))
        .flat_map(|y| {
            (to_screen(sheet.left, FRAME.x)..to_screen(sheet.left, FRAME.x + FRAME.width))
                .map(move |x| (x, y))
        })
        .filter(|(x, y)| screen.get_pixel(*x, *y).0[..] == RED.0[..3])
        .count()
}

fn red_of_the_opened(svg: &str) -> usize {
    let dir = TempDir::new().unwrap();
    let mut runner = opened(&dir, svg, 1.);
    red_on_the_screen(&mut runner)
}

fn base64(bytes: &[u8]) -> String {
    const LETTERS: &[u8] = b"ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz0123456789+/";
    bytes
        .chunks(3)
        .flat_map(|chunk| {
            let bits = chunk.iter().enumerate().fold(0_u32, |bits, (index, byte)| {
                bits | u32::from(*byte) << (16 - 8 * index)
            });
            (0..4).map(move |index| {
                if index <= chunk.len() {
                    char::from(LETTERS[(bits >> (18 - 6 * index) & 63) as usize])
                } else {
                    '='
                }
            })
        })
        .collect()
}

// 長さの上限を超えたSVGの描画オブジェクトは、絵を描かず、枠だけを出す。赤い四角のSVGでも、枠の中は赤くならない。
#[test]
fn drawing_with_a_too_long_svg_shows_only_its_frame() {
    let padding = format!("<!--{}-->", "x".repeat(1024 * 1024));
    let svg = svg_of(&format!("{RED_SQUARE}{padding}"));

    assert_eq!(red_of_the_opened(&svg), 0);
}

// Skiaが読めないSVGの描画オブジェクトは、絵を描かず、枠だけを出す。DOCTYPEの中で実体を定義したSVGは、Skiaが読まないので、その実体が赤い四角でも、枠の中は赤くならない。
#[test]
fn drawing_with_an_svg_that_skia_cannot_read_shows_only_its_frame() {
    let svg = format!(
        r#"<?xml version="1.0"?><!DOCTYPE svg [<!ENTITY square '{RED_SQUARE}'>]>{}"#,
        svg_of("&square;")
    );

    assert_eq!(red_of_the_opened(&svg), 0);
    assert!(red_of_the_opened(&svg_of(RED_SQUARE)) > 0);
}

// SVGの文字は、描かれない。Skiaにフォントを渡さないためである。大きな赤い文字のSVGでも、枠の中は赤くならない。
#[test]
fn characters_of_an_svg_are_not_drawn() {
    let svg = svg_of(r##"<text x="0" y="10" font-size="10" fill="#ff0000">MW</text>"##);

    assert_eq!(red_of_the_opened(&svg), 0);
}

// SVGが外のファイルを指す画像は、描かれない。Skiaに外のファイルを読む手段を渡さないためである。`data:`で埋め込んだ同じ画像は、描かれる。
#[test]
fn image_in_an_outside_file_is_not_drawn_but_an_embedded_one_is() {
    let dir = TempDir::new().unwrap();
    let file = plain_png(dir.path(), "red.png", 10, RED.0[..3].try_into().unwrap());
    let url = format!("file:///{}", file.display()).replace('\\', "/");
    let embedded = format!(
        "data:image/png;base64,{}",
        base64(&fs::read(&file).unwrap())
    );
    let image = |href: &str| {
        svg_of(&format!(
            r#"<image xlink:href="{href}" width="10" height="10"/>"#
        ))
    };

    assert_eq!(red_of_the_opened(&image(&url)), 0);
    assert_eq!(red_of_the_opened(&image(&file.display().to_string())), 0);
    assert!(red_of_the_opened(&image(&embedded)) > 0);
}

fn chunk(png: &mut Vec<u8>, kind: &[u8], data: &[u8]) {
    let mut crc = flate2::Crc::new();
    crc.update(kind);
    crc.update(data);
    png.extend(u32::try_from(data.len()).unwrap().to_be_bytes());
    png.extend(kind);
    png.extend(data);
    png.extend(crc.sum().to_be_bytes());
}

fn black_png(width: u32, height: u32) -> Vec<u8> {
    let mut png = b"\x89PNG\r\n\x1a\n".to_vec();
    let header = [width.to_be_bytes(), height.to_be_bytes()].concat();
    chunk(&mut png, b"IHDR", &[&header[..], &[1, 0, 0, 0, 0]].concat());
    let row = vec![0; width.div_ceil(8) as usize + 1];
    let mut pixels = flate2::write::ZlibEncoder::new(Vec::new(), flate2::Compression::best());
    for _ in 0..height {
        pixels.write_all(&row).unwrap();
    }
    chunk(&mut png, b"IDAT", &pixels.finish().unwrap());
    chunk(&mut png, b"IEND", &[]);
    png
}

fn black_png_beside_a_red_rect(width: u32, height: u32) -> String {
    let image = base64(&black_png(width, height));
    svg_of(&format!(
        r##"<image width="5" height="10" xlink:href="data:image/png;base64,{image}"/><rect x="5" width="5" height="10" fill="#ff0000"/>"##
    ))
}

fn dark_pixels(picture: &RgbaImage) -> usize {
    picture
        .pixels()
        .filter(|pixel| pixel.0[..3].iter().all(|channel| *channel < 128))
        .count()
}

// 埋め込んだ画像の画素の数が上限（4096×4096）を超えると、その画像だけを描かず、SVGのほかの部分は描く。4097×4096の黒い画像の右に赤い長方形を置いたSVGでは、書き出したPNGの枠の右半分だけが赤く、黒い画素はない。
#[test]
fn embedded_image_over_the_pixel_limit_is_not_drawn_but_the_rest_is() {
    let picture = exported(SHEET, FRAME, &black_png_beside_a_red_rect(4097, 4096));

    assert_eq!(dark_pixels(&picture), 0);
    assert_eq!(
        red_pixels(&picture).len(),
        (FRAME.width / 2 * FRAME.height) as usize
    );
}

// 埋め込んだ画像の画素の数が、ちょうど上限（4096×4096）なら、描く。4096×4096の黒い画像は、縦横の比を保って、枠の左半分の中ほどを黒くする。
#[test]
fn embedded_image_of_the_pixel_limit_is_drawn() {
    let picture = exported(SHEET, FRAME, &black_png_beside_a_red_rect(4096, 4096));

    assert_eq!(
        dark_pixels(&picture),
        (FRAME.width / 2 * FRAME.height / 2) as usize
    );
}

const FORMATS: [(image::ImageFormat, &str); 5] = [
    (image::ImageFormat::Png, "png"),
    (image::ImageFormat::Jpeg, "jpeg"),
    (image::ImageFormat::WebP, "webp"),
    (image::ImageFormat::Gif, "gif"),
    (image::ImageFormat::Bmp, "bmp"),
];

fn encoded(picture: &RgbaImage, format: image::ImageFormat) -> Vec<u8> {
    let mut bytes = Cursor::new(Vec::new());
    if format == image::ImageFormat::Jpeg {
        image::DynamicImage::ImageRgba8(picture.clone())
            .to_rgb8()
            .write_to(&mut bytes, format)
            .unwrap();
    } else {
        picture.write_to(&mut bytes, format).unwrap();
    }
    bytes.into_inner()
}

fn embedded_image(bytes: &[u8], mime: &str) -> String {
    svg_of(&format!(
        r#"<image width="10" height="10" xlink:href="data:image/{mime};base64,{}"/>"#,
        base64(bytes)
    ))
}

// 描く量の数え方が、5つの形式の見出しから読む幅と高さは、Skiaが読む幅と高さと同じである（ADR 016）。画像1つのSVGの描く量は、ルートと`<image>`の2に、Skiaが読む画素の数を400で割って切り上げた数を足したものになる。
#[test]
fn the_drawing_amount_reads_the_size_that_skia_reads_in_each_format() {
    for (width, height) in [(37, 23), (255, 129)] {
        let picture = RgbaImage::from_pixel(width, height, RED);
        for (format, mime) in FORMATS {
            let bytes = encoded(&picture, format);
            let size = skia_safe::Codec::from_data(skia_safe::Data::new_copy(&bytes))
                .unwrap()
                .dimensions();
            let pixels = u32::try_from(size.width * size.height).unwrap();

            assert_eq!(
                check_svg_limits(&embedded_image(&bytes, mime)),
                Ok(2 + pixels.div_ceil(limits::SVG_IMAGE_WEIGHT)),
                "{mime} {width}x{height}"
            );
            assert_eq!((size.width, size.height), (width as i32, height as i32));
        }
    }
}

fn gif_with_a_first_image_outside_its_logical_screen() -> Vec<u8> {
    let mut bytes = encoded(&RgbaImage::from_pixel(8, 6, RED), image::ImageFormat::Gif);
    bytes[6..10].copy_from_slice(&[1, 0, 1, 0]);
    let packed = bytes[10];
    let mut at = 13
        + if packed & 0x80 == 0 {
            0
        } else {
            3 << ((packed & 7) + 1)
        };
    while bytes[at] == 0x21 {
        at += 2;
        while bytes[at] != 0 {
            at += usize::from(bytes[at]) + 1;
        }
        at += 1;
    }
    assert_eq!(bytes[at], 0x2c);
    bytes[at + 1..at + 5].copy_from_slice(&[3, 0, 2, 0]);
    bytes
}

// GIFの1枚目の画像が論理画面からはみ出すと、Skiaは、論理画面と1枚目の画像の両方が収まる大きさで読む。描く量も、その大きさで数える（ADR 016）。論理画面が1×1で、1枚目の画像が(3, 2)の8×6のGIFは、11×8である。
#[test]
fn skia_reads_a_gif_by_its_logical_screen_and_its_first_image() {
    let bytes = gif_with_a_first_image_outside_its_logical_screen();
    let size = skia_safe::Codec::from_data(skia_safe::Data::new_copy(&bytes))
        .unwrap()
        .dimensions();

    assert_eq!((size.width, size.height), (11, 8));
    assert_eq!(
        check_svg_limits(&embedded_image(&bytes, "gif")),
        Ok(2 + (11 * 8_u32).div_ceil(limits::SVG_IMAGE_WEIGHT))
    );
}

// PNG、JPEG、WebP、GIF、BMPで埋め込んだ画像は、描く。赤い画像は、枠を赤くする。
#[test]
fn embedded_images_of_the_formats_that_skia_reads_are_drawn() {
    let red = RgbaImage::from_pixel(10, 10, RED);
    for (format, mime) in FORMATS {
        let svg = embedded_image(&encoded(&red, format), mime);

        let picture = exported(SHEET, FRAME, &svg);

        let reddish = picture
            .pixels()
            .filter(|pixel| pixel.0[0] > 200 && pixel.0[1] < 60 && pixel.0[2] < 60)
            .count();
        assert_eq!(reddish, (FRAME.width * FRAME.height) as usize, "{mime}");
    }
}

// `data:`で始まり、`;base64`のあとにカンマもデータもない画像は、描かず、SVGのほかの部分は描く。アプリは落ちない。
#[test]
fn embedded_image_without_its_data_is_not_drawn_but_the_rest_is() {
    let svg = svg_of(
        r##"<image width="5" height="10" xlink:href="data:image/png;base64"/><rect x="5" width="5" height="10" fill="#ff0000"/>"##,
    );

    let picture = exported(SHEET, FRAME, &svg);

    assert_eq!(
        red_pixels(&picture).len(),
        (FRAME.width / 2 * FRAME.height) as usize
    );
}

// SVGがURLを指す画像は、描かず、そのURLに接続もしない。
#[test]
fn image_at_a_url_is_not_fetched() {
    let listener = std::net::TcpListener::bind("127.0.0.1:0").unwrap();
    listener.set_nonblocking(true).unwrap();
    let url = format!("http://{}/red.png", listener.local_addr().unwrap());
    let svg = svg_of(&format!(
        r#"<image width="10" height="10" xlink:href="{url}"/>"#
    ));

    let picture = exported(SHEET, FRAME, &svg);

    assert!(red_pixels(&picture).is_empty());
    assert_eq!(
        listener.accept().unwrap_err().kind(),
        std::io::ErrorKind::WouldBlock
    );
}

// 台紙に収まる描画オブジェクトは、画面のビットマップの上限（2048×2048の画素）を超えても、書き出したPNGでは、台紙の画素の数で描かれ、ぼやけない。2100pxの四角の台紙を埋める枠では、1画素の幅の縞が、縞のまま赤と白に描かれる。
#[test]
fn png_draws_a_picture_larger_than_the_screen_limit_sharply() {
    const SIDE: u32 = 2100;
    let frame = Frame {
        x: 0,
        y: 0,
        width: SIDE,
        height: SIDE,
    };

    let picture = exported((SIDE, SIDE), frame, &stripes(SIDE));

    assert_eq!(red_pixels(&picture).len(), (SIDE / 2 * SIDE) as usize);
}

// オブジェクトパネルの描画オブジェクトの項目に、絵のサムネイルが出る。赤い四角のSVGなら、サムネイルの中央は赤い。
#[test]
fn panel_item_of_a_drawing_has_a_thumbnail_of_its_picture() {
    let dir = TempDir::new().unwrap();
    let mut runner = opened(&dir, &svg_of(RED_SQUARE), 1.);

    let [thumbnail] = labelled_areas(&runner, THUMBNAIL)[..] else {
        panic!("one thumbnail");
    };
    assert_eq!(painted_color(&mut runner, thumbnail.center()), RED.0[..3]);
}

// 枠だけを出す描画オブジェクトの項目には、サムネイルは出ない。
#[test]
fn panel_item_of_a_drawing_without_a_picture_has_no_thumbnail() {
    let dir = TempDir::new().unwrap();
    let runner = opened(&dir, "not xml", 1.);

    assert_eq!(labelled_areas(&runner, THUMBNAIL), []);
}

// ルートの要素の大きさが読めないSVGの描画オブジェクトは、絵を描かず、枠だけを出す。幅を割合で書いたSVGの項目には、サムネイルが出ない。
#[test]
fn drawing_with_an_svg_of_no_size_shows_only_its_frame() {
    let dir = TempDir::new().unwrap();
    let svg = format!(
        r#"<svg xmlns="http://www.w3.org/2000/svg" width="100%" height="10" viewBox="0 0 10 10">{RED_SQUARE}</svg>"#
    );
    let runner = opened(&dir, &svg, 1.);

    assert_eq!(labelled_areas(&runner, THUMBNAIL), []);
}

fn screen_pixels(runner: &mut TestingRunner) -> Vec<[u8; 3]> {
    image::load_from_memory(runner.render().as_bytes())
        .unwrap()
        .to_rgb8()
        .pixels()
        .map(|pixel| pixel.0)
        .collect()
}

// 台紙より大きな枠の重い描画オブジェクトは、書き出したPNGでは、台紙の画素の数に収まる大きさで描かれ、引き伸ばされる。300×200の台紙に600×400の枠を置くと、1画素の幅の縞は、赤と白が混ざって描かれる。
#[test]
fn png_draws_a_frame_larger_than_the_sheet_within_the_pixels_of_the_sheet() {
    let frame = Frame {
        x: 0,
        y: 0,
        width: 600,
        height: 400,
    };

    let picture = exported(SHEET, frame, &heavy(&stripes(frame.width)));

    assert!(red_pixels(&picture).is_empty());
    let [red, green, _, _] = picture.get_pixel(0, 0).0;
    assert!(red == 255 && green < 255, "{:?}", picture.get_pixel(0, 0));
}

// 画面では、表示する大きさがビットマップの上限（2048×2048の画素）を超える描画オブジェクトは、上限に収まる大きさのビットマップに描かれ、引き伸ばされる。2100pxの四角の台紙を埋める枠を100%で表示すると、1画素の幅の縞は、赤と白が混ざって描かれる。
#[test]
fn picture_larger_than_the_screen_limit_is_stretched_from_a_smaller_bitmap() {
    const SIDE: u32 = 2100;
    let dir = TempDir::new().unwrap();
    let frame = Frame {
        x: 0,
        y: 0,
        width: SIDE,
        height: SIDE,
    };
    let file = file_with_a_drawing(dir.path(), (SIDE, SIDE), frame, &stripes(SIDE));
    let mut runner = opened_with(&dir, &FakeDialog::opening(file), 1.);

    press_with_shortcut_key(&mut runner, "0");

    let sheet = sheet_area(&runner);
    assert_eq!(sheet.width, SIDE as f32);
    assert!((sheet.left - sheet.left.round()).abs() < 0.001, "{sheet:?}");
    let screen = screen_pixels(&mut runner);
    assert!(!screen.iter().any(|pixel| pixel[..] == RED.0[..3]));
    assert!(
        screen
            .iter()
            .any(|pixel| pixel[0] == 255 && pixel[1] > 0 && pixel[1] < 255)
    );
}

fn stripes_across(height: u32, stripe: u32) -> String {
    let rects: String = (0..height)
        .step_by(2 * stripe as usize)
        .map(|y| format!(r##"<rect y="{y}" width="1" height="{stripe}" fill="#ff0000"/>"##))
        .collect();
    format!(
        r#"<svg xmlns="http://www.w3.org/2000/svg" width="1" height="{height}" viewBox="0 0 1 {height}">{rects}</svg>"#
    )
}

// 書き出したPNGでは、重い絵は、縦にも、枠の画素の数のビットマップに描かれる。1画素の高さの横の縞は、縞のまま、枠の半分の画素だけが赤い。
#[test]
fn png_draws_the_picture_at_the_height_of_the_frame() {
    let picture = exported(SHEET, FRAME, &heavy(&stripes_across(FRAME.height, 1)));

    let red = red_pixels(&picture);
    assert_eq!(red.len(), (FRAME.width * FRAME.height / 2) as usize);
    assert!(red.iter().all(|pixel| FRAME.contains(*pixel)), "{red:?}");
}

// 画面の倍率が2倍のときは、重い絵は、縦にも、画面の画素の数のビットマップに描かれる。画面の2画素の高さの横の縞は、縞のまま赤く描かれる。
#[test]
fn picture_is_drawn_at_the_scale_of_the_display_also_vertically() {
    let dir = TempDir::new().unwrap();
    let mut runner = opened(&dir, &heavy(&stripes_across(FRAME.height * 2, 2)), 2.);

    let sheet = sheet_area(&runner);
    let scale = sheet.width / SHEET_WIDTH;
    let x = (sheet.left + (FRAME.x + FRAME.width / 2) as f32 * scale) as u32;
    let top = (sheet.top + FRAME.y as f32 * scale) as u32;
    let bottom = (sheet.top + (FRAME.y + FRAME.height) as f32 * scale) as u32;
    let screen = image::load_from_memory(runner.render().as_bytes())
        .unwrap()
        .to_rgb8();
    let red = (top..bottom)
        .filter(|y| screen.get_pixel(x, *y).0 == RED.0[..3])
        .count();
    assert!(red >= FRAME.height as usize / 4, "{red}");
}

// 別のファイルを開くと、描画オブジェクトは、そのファイルのSVGで描かれる。同じ位置と大きさの枠でも、前のファイルの絵は残らない。
#[test]
fn opening_another_file_draws_its_svg() {
    let dir = TempDir::new().unwrap();
    let red_file = TempDir::new().unwrap();
    let empty_file = TempDir::new().unwrap();
    let dialog = FakeDialog::opening(file_with_a_drawing(
        red_file.path(),
        SHEET,
        FRAME,
        &svg_of(RED_SQUARE),
    ));
    let mut runner = opened_with(&dir, &dialog, 1.);
    assert!(red_on_the_screen(&mut runner) > 0);
    dialog.open(Some(file_with_a_drawing(
        empty_file.path(),
        SHEET,
        FRAME,
        &svg_of(""),
    )));

    press_open_without_changes(&mut runner);

    assert_opened(&runner);
    assert_eq!(red_on_the_screen(&mut runner), 0);
}

// 台紙を拡大しても、描画オブジェクトのSVGを読み直さない。重い絵のビットマップは、拡大した大きさで描き直す。
#[test]
fn zooming_the_sheet_does_not_read_the_svg_again() {
    let dir = TempDir::new().unwrap();
    let mut runner = opened(&dir, &heavy(&svg_of(RED_SQUARE)), 1.);
    let reads = svg_reads();
    let draws = bitmap_draws();

    press_with_shortcut_key(&mut runner, "+");

    assert_eq!(sheet_area(&runner).width, SHEET_WIDTH * 1.25);
    runner.render();
    assert_eq!(svg_reads(), reads);
    assert!(bitmap_draws() > draws);
}

// 別のファイルを開いて、描画オブジェクトのSVGが変わると、SVGを1度だけ読み直す。
#[test]
fn opening_another_svg_reads_it_once() {
    let dir = TempDir::new().unwrap();
    let red_file = TempDir::new().unwrap();
    let left_half_file = TempDir::new().unwrap();
    let dialog = FakeDialog::opening(file_with_a_drawing(
        red_file.path(),
        SHEET,
        FRAME,
        &svg_of(RED_SQUARE),
    ));
    let mut runner = opened_with(&dir, &dialog, 1.);
    let reads = svg_reads();
    dialog.open(Some(file_with_a_drawing(
        left_half_file.path(),
        SHEET,
        FRAME,
        LEFT_HALF_RED,
    )));

    press_open_without_changes(&mut runner);

    assert_opened(&runner);
    assert_eq!(svg_reads(), reads + 1);
}

fn colors_around_a_drawing_at(frame: Frame, zoom_outs: usize) -> Vec<[u8; 3]> {
    let dir = TempDir::new().unwrap();
    let dialog = FakeDialog::opening(file_with_a_drawing(
        dir.path(),
        SHEET,
        frame,
        &svg_of(RED_SQUARE),
    ));
    let mut runner = opened_with(&dir, &dialog, 1.);
    press_with_shortcut_key(&mut runner, "0");
    for _ in 0..zoom_outs {
        press_with_shortcut_key(&mut runner, "-");
    }
    let sheet = sheet_area(&runner);
    let scale = sheet.width / SHEET_WIDTH;
    let screen = image::load_from_memory(runner.render().as_bytes())
        .unwrap()
        .to_rgb8();
    let x = (sheet.left + frame.x as f32 * scale) as u32;
    let y = (sheet.top + frame.y as f32 * scale) as u32;
    [(x - 1, y), (x, y), (x + 1, y), (x, y - 1), (x, y + 1)]
        .into_iter()
        .map(|(x, y)| screen.get_pixel(x, y).0)
        .collect()
}

// 表示する幅が1画素より小さい描画オブジェクトは、何も描かない。幅1pxの枠の赤い四角のSVGは、50%の台紙では、枠の近くの画素を赤く染めない。
#[test]
fn drawing_narrower_than_a_pixel_is_not_drawn() {
    let colors = colors_around_a_drawing_at(Frame { width: 1, ..FRAME }, 3);

    assert_eq!(colors, [WHITE; 5]);
}

// 表示する高さが1画素より小さい描画オブジェクトも、何も描かない。高さ1pxの枠の赤い四角のSVGは、50%の台紙では、枠の近くの画素を赤く染めない。
#[test]
fn drawing_lower_than_a_pixel_is_not_drawn() {
    let colors = colors_around_a_drawing_at(Frame { height: 1, ..FRAME }, 3);

    assert_eq!(colors, [WHITE; 5]);
}

// 表示する幅と高さがちょうど1画素の描画オブジェクトは、描く。1px四方の枠の赤い四角のSVGは、100%の台紙で、その位置の画素を赤く染める。
#[test]
fn drawing_of_one_pixel_is_drawn() {
    let colors = colors_around_a_drawing_at(
        Frame {
            width: 1,
            height: 1,
            ..FRAME
        },
        0,
    );

    assert_ne!(colors[1], WHITE);
    assert_eq!(colors[1][0], 255);
}

// オブジェクトパネルのサムネイルは、枠の縦横の比を保ち、60px×60pxの枠いっぱいの大きさで描かれる。100×60の枠の左半分が赤いSVGでは、サムネイルは60×36で、左半分が赤い。軽い絵でも、重い絵でも、同じである。
#[test]
fn thumbnail_keeps_the_ratio_of_the_frame() {
    for svg in [LEFT_HALF_RED.to_owned(), heavy(LEFT_HALF_RED)] {
        let dir = TempDir::new().unwrap();
        let mut runner = opened(&dir, &svg, 1.);
        let [thumbnail] = labelled_areas(&runner, THUMBNAIL)[..] else {
            panic!("one thumbnail");
        };
        assert_near(thumbnail.width, 60.);
        assert_near(thumbnail.height, 36.);
        let middle = thumbnail.center().1;

        let mut color = |x: f32| painted_color(&mut runner, (thumbnail.left + x, middle));

        assert_eq!(color(2.), RED.0[..3]);
        assert_eq!(color(28.), RED.0[..3]);
        assert_ne!(color(32.), RED.0[..3]);
        assert_ne!(color(58.), RED.0[..3]);
    }
}

// 枠が横に長いと、サムネイルは、60pxの幅いっぱいの、低い絵になる。300×20の枠では、60×4になる。
#[test]
fn thumbnail_of_a_wide_frame_fits_the_width_of_the_box() {
    let frame = Frame {
        x: 0,
        y: 0,
        width: 300,
        height: 20,
    };
    let dir = TempDir::new().unwrap();
    let dialog = FakeDialog::opening(file_with_a_drawing(dir.path(), SHEET, frame, LEFT_HALF_RED));
    let runner = opened_with(&dir, &dialog, 1.);
    let [thumbnail] = labelled_areas(&runner, THUMBNAIL)[..] else {
        panic!("one thumbnail");
    };

    assert_near(thumbnail.width, 60.);
    assert_near(thumbnail.height, 4.);
}

// 窓を描き直しても、表示する大きさが変わらなければ、重い描画オブジェクトのビットマップを描き直さず、覚えたものを使う。
#[test]
fn drawing_the_window_again_keeps_the_bitmap_of_a_drawing() {
    let dir = TempDir::new().unwrap();
    let before = bitmap_draws();
    let mut runner = opened(&dir, &heavy(&svg_of(RED_SQUARE)), 1.);
    runner.render();
    let draws = bitmap_draws();
    assert!(draws > before, "{draws} {before}");

    runner.render();

    assert!(red_on_the_screen(&mut runner) > 0);
    assert_eq!(bitmap_draws(), draws);
}

fn red_area(body: &str) -> usize {
    let svg = format!(
        r#"<svg xmlns="http://www.w3.org/2000/svg" xmlns:xlink="http://www.w3.org/1999/xlink" width="10" height="10" viewBox="0 0 10 10">{body}</svg>"#
    );
    red_pixels(&exported(SHEET, FRAME, &svg)).len()
}

const WHOLE: usize = (FRAME.width * FRAME.height) as usize;
const HALF: usize = WHOLE / 2;
const RED_RECT: &str = r##"<rect id="r" width="10" height="10" fill="#ff0000"/>"##;
const RED_PATTERN: &str = r##"<pattern id="p" width="10" height="10" patternUnits="userSpaceOnUse"><rect width="10" height="10" fill="#ff0000"/></pattern>"##;

// Skiaの`<use>`は、`xlink:href`の属性だけを読む。`href`だけの`<use>`は、描かれない（ADR 014）。
#[test]
fn skia_draws_a_use_only_through_xlink_href() {
    assert_eq!(
        red_area(&format!(
            r##"<defs>{RED_RECT}</defs><use xlink:href="#r"/>"##
        )),
        WHOLE
    );
    assert_eq!(
        red_area(&format!(r##"<defs>{RED_RECT}</defs><use href="#r"/>"##)),
        0
    );
}

// Skiaでは、`clip-path`、`mask`、`fill`、`filter`の参照が、`style`の属性の中の宣言でも効く（ADR 014）。
#[test]
fn skia_follows_clip_path_mask_fill_and_filter_in_a_style_attribute() {
    let left_half_clip = r#"<clipPath id="c"><rect width="5" height="10"/></clipPath>"#;
    let left_half_mask = r##"<mask id="m"><rect width="5" height="10" fill="#ffffff"/></mask>"##;
    let red_flood = r##"<filter id="f" x="0" y="0" width="1" height="1"><feFlood flood-color="#ff0000"/></filter>"##;

    assert_eq!(
        red_area(&format!(
            r##"<defs>{left_half_clip}</defs><rect width="10" height="10" fill="#ff0000" style="clip-path:url(#c)"/>"##
        )),
        HALF
    );
    assert_eq!(
        red_area(&format!(
            r##"<defs>{left_half_mask}</defs><rect width="10" height="10" fill="#ff0000" style="mask:url(#m)"/>"##
        )),
        HALF
    );
    assert_eq!(
        red_area(&format!(
            r#"<defs>{RED_PATTERN}</defs><rect width="10" height="10" style="fill:url(#p)"/>"#
        )),
        WHOLE
    );
    assert_eq!(
        red_area(&format!(
            r##"<defs>{red_flood}</defs><rect width="10" height="10" fill="#0000ff" style="filter:url(#f)"/>"##
        )),
        WHOLE
    );
}

// Skiaでは、パターンを参照する`fill`が、`<g>`から子に受け継がれ、子ごとにパターンの中身が描かれる（ADR 014）。
#[test]
fn skia_passes_a_pattern_fill_of_a_group_to_each_child() {
    assert_eq!(
        red_area(&format!(
            r#"<defs>{RED_PATTERN}</defs><g fill="url(#p)"><rect width="5" height="10"/><rect x="5" width="5" height="10"/></g>"#
        )),
        WHOLE
    );
}

// Skiaでは、同じ`id`の要素が2つあると、後に書かれたほうが参照の先になる（ADR 014）。
#[test]
fn skia_takes_the_later_of_two_elements_with_the_same_id() {
    assert_eq!(
        red_area(&format!(
            r##"<defs><rect id="r" width="10" height="10" fill="#0000ff"/>{RED_RECT}</defs><use xlink:href="#r"/>"##
        )),
        WHOLE
    );
}

// Skiaは、`<style>`の要素、`<symbol>`、マーカー、要素を指す`<feImage>`を描かない（ADR 014）。`data:`の画像を持つ`<feImage>`は描く（ADR 016）。
#[test]
fn skia_does_not_draw_style_elements_symbols_markers_or_fe_images_of_elements() {
    for body in [
        r##"<style>rect{fill:#ff0000}</style><rect width="10" height="10"/>"##,
        r##"<symbol id="s"><rect width="10" height="10" fill="#ff0000"/></symbol><use xlink:href="#s"/>"##,
        r##"<defs><marker id="m" markerWidth="10" markerHeight="10" markerUnits="userSpaceOnUse"><rect width="10" height="10" fill="#ff0000"/></marker></defs><path d="M0 0 L10 10" stroke="#000000" marker-start="url(#m)"/>"##,
        r##"<defs><rect id="r" width="10" height="10" fill="#ff0000"/><filter id="f" x="0" y="0" width="1" height="1"><feImage xlink:href="#r"/></filter></defs><rect width="10" height="10" fill="#0000ff" filter="url(#f)"/>"##,
    ] {
        assert_eq!(red_area(body), 0, "{body}");
    }
}

fn svg_of_amount(amount: u32) -> String {
    let svg = svg_of(&format!(
        "{RED_SQUARE}{}",
        "<g/>".repeat(amount as usize - 2)
    ));
    assert_eq!(check_svg_limits(&svg), Ok(amount));
    svg
}

// 描く量が500以下の描画オブジェクトは、台紙では、ビットマップを作らず、窓を描くたびに、窓に直接描かれる。描く量がちょうど500の赤い四角は、枠を赤くする。作られるビットマップは、サムネイルの1つだけである。
#[test]
fn drawing_of_an_amount_up_to_500_is_painted_directly_at_each_paint_of_the_window() {
    let dir = TempDir::new().unwrap();
    let bitmaps = bitmap_draws();
    let mut runner = opened(&dir, &svg_of_amount(500), 1.);

    assert!(red_on_the_screen(&mut runner) > 0);
    let paints = direct_paints();
    runner.render();
    assert!(direct_paints() > paints, "{paints}");
    assert_eq!(bitmap_draws(), bitmaps + 1);
}

// 描く量が500を超える描画オブジェクトは、ビットマップに描かれ、窓には直接描かれない。描く量が501の赤い四角は、枠を赤くする。
#[test]
fn drawing_of_an_amount_over_500_is_painted_through_a_bitmap() {
    let dir = TempDir::new().unwrap();
    let paints = direct_paints();
    let bitmaps = bitmap_draws();
    let mut runner = opened(&dir, &svg_of_amount(501), 1.);

    assert!(red_on_the_screen(&mut runner) > 0);
    runner.render();
    assert_eq!(direct_paints(), paints);
    assert!(bitmap_draws() > bitmaps);
}

fn opened_with_drawings(dir: &TempDir, drawings: &[(Frame, &str)]) -> TestingRunner {
    opened_with_drawings_at(dir, drawings, WINDOW, 1.)
}

fn opened_with_drawings_at(
    dir: &TempDir,
    drawings: &[(Frame, &str)],
    window: (f32, f32),
    display_scale: f64,
) -> TestingRunner {
    let dialog = FakeDialog::opening(file_with_drawings(dir.path(), SHEET, drawings));
    let mut runner = show_sheet_with_dialogs(
        dir.path(),
        (
            window.0 * display_scale as f32,
            window.1 * display_scale as f32,
        ),
        (600, 400),
        display_scale,
        dialog.dialogs(),
    );
    press_open(&mut runner);
    assert_eq!(items(&runner).len(), drawings.len());
    runner
}

const TALL_WINDOW: (f32, f32) = (WINDOW.0, 1200.);

fn five_drawings_of_500_and(last: Option<&str>) -> Vec<(Frame, String)> {
    let mut drawings = vec![(FRAME, svg_of_amount(500)); 5];
    drawings.extend(last.map(|svg| (FRAME, svg.to_owned())));
    drawings
}

fn borrowed(drawings: &[(Frame, String)]) -> Vec<(Frame, &str)> {
    drawings
        .iter()
        .map(|(frame, svg)| (*frame, svg.as_str()))
        .collect()
}

// 表示している台紙の、軽い描画オブジェクトの描く量の合計が2500を超えると、すべてがビットマップに描かれ、窓に直接は描かれない。描く量が500の5つと、1の1つで、合計は2501である。
#[test]
fn light_drawings_of_a_total_amount_over_2500_are_all_painted_through_bitmaps() {
    let dir = TempDir::new().unwrap();
    let empty = svg_of("");
    assert_eq!(check_svg_limits(&empty), Ok(1));
    let drawings = five_drawings_of_500_and(Some(&empty));
    let paints = direct_paints();
    let bitmaps = bitmap_draws();

    let mut runner = opened_with_drawings(&dir, &borrowed(&drawings));

    assert!(red_on_the_screen(&mut runner) > 0);
    assert_eq!(direct_paints(), paints);
    assert!(
        bitmap_draws() >= bitmaps + 6,
        "{}",
        bitmap_draws() - bitmaps
    );
}

// 軽い描画オブジェクトの描く量の合計がちょうど2500なら、すべてが台紙では窓に直接描かれ、台紙のビットマップは作られない。描く量が500の5つである。5つの項目がパネルに収まる高さの窓で、作られるビットマップは、サムネイルの5つだけである。
#[test]
fn light_drawings_of_a_total_amount_of_2500_are_all_painted_directly() {
    let dir = TempDir::new().unwrap();
    let drawings = five_drawings_of_500_and(None);
    let paints = direct_paints();
    let bitmaps = bitmap_draws();

    let mut runner = opened_with_drawings_at(&dir, &borrowed(&drawings), TALL_WINDOW, 1.);

    assert!(red_on_the_screen(&mut runner) > 0);
    assert!(
        direct_paints() >= paints + 5,
        "{}",
        direct_paints() - paints
    );
    assert_eq!(bitmap_draws(), bitmaps + 5);
}

// 重い描画オブジェクトの描く量は、合計に入らない。描く量が500の5つと、501の1つでは、5つは台紙では窓に直接描かれる。6つの項目がパネルに収まる高さの窓で、作られるビットマップは、重い1つの分と、軽い5つのサムネイルの分だけである。
#[test]
fn amount_of_a_heavy_drawing_is_not_added_to_the_total_of_the_light_ones() {
    let dir = TempDir::new().unwrap();
    let alone = TempDir::new().unwrap();
    let before = bitmap_draws();
    opened(&alone, &svg_of_amount(501), 1.).render();
    let of_one_heavy = bitmap_draws() - before;
    let drawings = five_drawings_of_500_and(Some(&svg_of_amount(501)));
    let paints = direct_paints();
    let bitmaps = bitmap_draws();

    let mut runner = opened_with_drawings_at(&dir, &borrowed(&drawings), TALL_WINDOW, 1.);

    runner.render();
    assert!(
        direct_paints() >= paints + 5,
        "{}",
        direct_paints() - paints
    );
    assert_eq!(bitmap_draws() - bitmaps, of_one_heavy + 5);
    assert!(of_one_heavy > 0);
}

const OVERFLOWING_RED: &str = r##"<svg xmlns="http://www.w3.org/2000/svg" width="10" height="10" viewBox="0 0 10 10"><rect x="-50" y="-50" width="200" height="200" fill="#ff0000"/></svg>"##;

// 窓に直接描く絵も、ビットマップに描く絵も、枠で切り抜かれる。枠からはみ出す赤い四角のSVGは、台紙では、枠の中だけを赤くする。サムネイルでは、サムネイルの中だけを赤くし、その右は赤くない。
#[test]
fn picture_is_clipped_to_the_frame_painted_directly_and_through_a_bitmap() {
    for svg in [OVERFLOWING_RED.to_owned(), heavy(OVERFLOWING_RED)] {
        let dir = TempDir::new().unwrap();
        let mut runner = opened(&dir, &svg, 1.);
        let [thumbnail] = labelled_areas(&runner, THUMBNAIL)[..] else {
            panic!("one thumbnail");
        };
        let width = thumbnail.width;
        let middle = thumbnail.top + thumbnail.height / 2.;

        let mut in_the_thumbnail =
            |x: f32| painted_color(&mut runner, (thumbnail.left + x, middle));

        assert_eq!(in_the_thumbnail(width - 2.), RED.0[..3]);
        assert_ne!(in_the_thumbnail(width + 2.), RED.0[..3]);
        let middle = FRAME.y + FRAME.height / 2;
        let right = FRAME.x + FRAME.width;
        for (x, y) in [(FRAME.x + 3, middle), (right - 3, middle)] {
            assert_eq!(color_on_the_sheet(&mut runner, (x, y)), RED.0[..3]);
        }
        for (x, y) in [
            (FRAME.x - 3, middle),
            (right + 3, middle),
            (FRAME.x + 3, FRAME.y - 3),
            (FRAME.x + 3, FRAME.y + FRAME.height + 3),
        ] {
            assert_eq!(color_on_the_sheet(&mut runner, (x, y)), WHITE);
        }
    }
}

const GREEN: Rgb<u8> = Rgb([0, 255, 0]);
const BLUE: Rgb<u8> = Rgb([0, 0, 255]);
const SHAPES: &str = r##"<rect x="-5" y="-5" width="20" height="20" fill="#0000ff"/><circle cx="3" cy="5" r="2.5" fill="#ff0000"/><rect x="6" y="3" width="3" height="4" fill="#00ff00" transform="rotate(20 7.5 5)"/>"##;
const MARGIN: u32 = 3;
const AWAY: Frame = Frame {
    x: 200,
    y: 150,
    width: 10,
    height: 10,
};

fn frame_on_the_screen(runner: &mut TestingRunner) -> (RgbImage, bool) {
    let sheet = sheet_area(runner);
    let scale = sheet.width / SHEET_WIDTH;
    let pixel = |sheet_side: f32, length: u32| sheet_side + length as f32 * scale;
    let sides = [
        pixel(sheet.left, FRAME.x),
        pixel(sheet.top, FRAME.y),
        pixel(sheet.left, FRAME.x + FRAME.width),
        pixel(sheet.top, FRAME.y + FRAME.height),
    ];
    let is_on_whole_pixels = sides.iter().all(|side| (side - side.round()).abs() < 0.01);
    let [left, top] = [sides[0], sides[1]].map(|side| side.floor() as u32 - MARGIN);
    let [right, bottom] = [sides[2], sides[3]].map(|side| side.ceil() as u32 + MARGIN);
    let screen = image::load_from_memory(runner.render().as_bytes())
        .unwrap()
        .to_rgb8();
    let frame = image::imageops::crop_imm(&screen, left, top, right - left, bottom - top);
    (frame.to_image(), is_on_whole_pixels)
}

struct Painted {
    picture: RgbImage,
    is_direct: bool,
    is_on_whole_pixels: bool,
}

fn shapes_painted_among(
    fillers: usize,
    (window_height, display_scale, zoom_ins): (f32, f64, usize),
) -> Painted {
    let dir = TempDir::new().unwrap();
    let subject = svg_of(SHAPES);
    let filler = svg_of_amount(500);
    let mut drawings = vec![(AWAY, filler.as_str()); fillers];
    drawings.push((FRAME, &subject));
    let paints = direct_paints();
    let bitmaps = bitmap_draws();
    let mut runner =
        opened_with_drawings_at(&dir, &drawings, (WINDOW.0, window_height), display_scale);
    for _ in 0..zoom_ins {
        press_with_shortcut_key(&mut runner, "+");
    }
    let (picture, is_on_whole_pixels) = frame_on_the_screen(&mut runner);
    let is_direct = direct_paints() > paints;
    let only_thumbnails = bitmap_draws() - bitmaps <= drawings.len();
    assert_eq!(is_direct, only_thumbnails);
    Painted {
        picture,
        is_direct,
        is_on_whole_pixels,
    }
}

fn is_inner(picture: &RgbImage, x: u32, y: u32) -> bool {
    let color = picture.get_pixel(x, y);
    let around = |at: u32, end: u32| at.saturating_sub(2)..(at + 3).min(end);
    around(x, picture.width())
        .all(|x| around(y, picture.height()).all(|y| picture.get_pixel(x, y) == color))
}

fn largest_difference(a: &Rgb<u8>, b: &Rgb<u8>) -> u8 {
    (0..3)
        .map(|channel| a.0[channel].abs_diff(b.0[channel]))
        .max()
        .unwrap()
}

const ROUNDING: u8 = 16;
const HALF_PIXEL_BLUR: u8 = 112;

// 同じ絵は、窓に直接描いても、ビットマップに描いても、同じに見える。枠からはみ出す青い四角、赤い円、回した緑の四角の絵を、描く量が500の絵4つ（合計は2500以下）と並べて直接描いたものと、5つ（合計は2500を超える）と並べてビットマップに描いたものを、台紙の上の枠とその外の3画素で比べる。直接描くときに作られるビットマップは、多くても、サムネイルの数だけである。周りの2画素までが同じ色の点は、どの場合も、同じ色である。色の境の点の差は、枠が画面の画素の境に乗るときは16まで、乗らないときは112までである。乗らないときは、ビットマップを画素の間に貼るので、境が1画素ぶんぼやける。その差は、まっすぐな境で25%、直角の角で44%（112）までである。
#[test]
fn picture_looks_the_same_painted_directly_and_through_a_bitmap() {
    let mut measured = Vec::new();
    for case in [
        (768., 1., 0),
        (769., 1., 0),
        (768., 2., 0),
        (768.5, 2., 0),
        (768., 1., 1),
        (769., 1., 1),
    ] {
        let direct = shapes_painted_among(4, case);
        let bitmap = shapes_painted_among(5, case);
        let case = format!("{case:?}");
        assert!(direct.is_direct && !bitmap.is_direct, "{case}");
        assert_eq!(direct.is_on_whole_pixels, bitmap.is_on_whole_pixels);
        let is_on_whole_pixels = bitmap.is_on_whole_pixels;
        let (direct, bitmap) = (direct.picture, bitmap.picture);
        assert_eq!(direct.dimensions(), bitmap.dimensions(), "{case}");

        let mut inner_colors = Vec::new();
        let mut largest = 0;
        for (x, y, color) in bitmap.enumerate_pixels() {
            largest = largest.max(largest_difference(color, direct.get_pixel(x, y)));
            if is_inner(&bitmap, x, y) {
                assert_eq!(direct.get_pixel(x, y), color, "{case} {x} {y}");
                if !inner_colors.contains(color) {
                    inner_colors.push(*color);
                }
            }
        }

        for color in [Rgb(WHITE), Rgb(RED.0[..3].try_into().unwrap()), GREEN, BLUE] {
            assert!(inner_colors.contains(&color), "{case} {color:?}");
        }
        measured.push((case, is_on_whole_pixels, largest));
    }
    for (case, is_on_whole_pixels, largest) in &measured {
        let tolerance = if *is_on_whole_pixels {
            ROUNDING
        } else {
            HALF_PIXEL_BLUR
        };
        assert!(*largest <= tolerance, "{case} {measured:?}");
    }
    let on_whole_pixels = measured.iter().filter(|case| case.1).count();
    assert_eq!((on_whole_pixels, measured.len()), (3, 6), "{measured:?}");
}

const DELETE: &str = "削除";

fn delete_the_top_item(runner: &mut TestingRunner) {
    let mut buttons = labelled_areas(runner, DELETE);
    buttons.sort_by(|a, b| a.top.total_cmp(&b.top));
    click(runner, buttons[0].center());
}

// 軽いものになった描画オブジェクトの台紙のビットマップは、捨てられる。サムネイルのビットマップは、残り、作り直されない。重いものに戻ると、台紙のビットマップは、作り直される。6つの項目がパネルに収まる高さの窓で、描く量が500の5つと1の1つ（合計は2501）を開き、1のものを削除して軽くした後、描画関数で1つ足して、もう一度重くする。削除した後には、ビットマップは1つも作られない。足した後には、前からある5つの台紙のビットマップが、少なくとも1つずつ作られる。
#[test]
fn bitmaps_of_drawings_that_became_light_are_dropped_and_made_again_when_heavy_again() {
    let dir = TempDir::new().unwrap();
    put(dir.path(), "star.wasm", PROBE);
    let drawings = five_drawings_of_500_and(Some(&svg_of("")));
    let mut runner = opened_with_drawings_at(&dir, &borrowed(&drawings), TALL_WINDOW, 1.);
    runner.render();
    let heavy = bitmap_draws();
    let paints = direct_paints();

    delete_the_top_item(&mut runner);

    assert_eq!(items(&runner).len(), 5);
    runner.render();
    assert_eq!(bitmap_draws(), heavy);
    assert!(
        direct_paints() >= paints + 5,
        "{}",
        direct_paints() - paints
    );

    open_menu(&mut runner);
    press(&mut runner, PROBE_NAME);

    assert_eq!(items(&runner).len(), 6);
    runner.render();
    let paints_while_heavy = direct_paints();
    runner.render();
    assert_eq!(direct_paints(), paints_while_heavy);
    let made_again = bitmap_draws() - heavy;
    assert!(made_again >= 5, "{made_again}");
}

// 軽い絵は、台紙では、窓に直接描かれるので、画面の倍率が2倍でも、台紙を拡大しても、ぼやけない。画面の1画素の幅の縞は、どちらでも、縞のまま赤く描かれる。台紙を拡大しても、SVGは読み直されず、ビットマップも作られない。サムネイルのビットマップは、拡大の前に作ったものが使われる。
#[test]
fn light_picture_is_sharp_at_the_scale_of_the_display_and_when_the_sheet_is_zoomed() {
    let doubled = TempDir::new().unwrap();
    let mut runner = opened(&doubled, &stripes(FRAME.width * 2), 2.);
    let red = pure_red_in_the_middle_row(&mut runner);
    assert!(red >= FRAME.width as usize / 2, "{red}");

    let dir = TempDir::new().unwrap();
    let mut runner = opened(&dir, &stripes(FRAME.width * 5 / 4), 1.);
    runner.render();
    let reads = svg_reads();
    let bitmaps = bitmap_draws();
    press_with_shortcut_key(&mut runner, "+");

    assert_eq!(sheet_area(&runner).width, SHEET_WIDTH * 1.25);
    for row in [FRAME.y + FRAME.height / 2, FRAME.y + FRAME.height - 2] {
        let red = pure_red_in_the_row(&mut runner, row);
        assert!(red >= FRAME.width as usize / 2, "{row} {red}");
    }
    assert_eq!(svg_reads(), reads);
    assert_eq!(bitmap_draws(), bitmaps);
}

fn sparse_stripes(width: u32, step: usize) -> String {
    let rects: String = (0..width)
        .step_by(step)
        .map(|x| format!(r##"<rect x="{x}" width="1" height="1" fill="#ff0000"/>"##))
        .collect();
    format!(
        r#"<svg xmlns="http://www.w3.org/2000/svg" width="{width}" height="1" viewBox="0 0 {width} 1">{rects}</svg>"#
    )
}

fn middle_row_of_a_sheet_larger_than_the_screen_limit(svg: &str) -> Vec<[u8; 3]> {
    const SIDE: u32 = 2100;
    let dir = TempDir::new().unwrap();
    let frame = Frame {
        x: 0,
        y: 0,
        width: SIDE,
        height: SIDE,
    };
    let file = file_with_a_drawing(dir.path(), (SIDE, SIDE), frame, svg);
    let mut runner = opened_with(&dir, &FakeDialog::opening(file), 1.);

    press_with_shortcut_key(&mut runner, "0");

    let sheet = sheet_area(&runner);
    assert_eq!(sheet.width, SIDE as f32);
    assert!((sheet.left - sheet.left.round()).abs() < 0.001, "{sheet:?}");
    let middle = WINDOW.1 as u32 / 2;
    assert!(sheet.top < middle as f32, "{sheet:?}");
    let screen = image::load_from_memory(runner.render().as_bytes())
        .unwrap()
        .to_rgb8();
    (0..screen.width())
        .map(|x| screen.get_pixel(x, middle).0)
        .collect()
}

fn is_between_red_and_white(pixel: &[u8; 3]) -> bool {
    pixel[0] == 255 && pixel[1] == pixel[2] && pixel[1] > 0 && pixel[1] < 255
}

// 軽い絵は、表示する大きさがビットマップの上限（2048×2048の画素）を超えても、ぼやけない。2100pxの四角の台紙を埋める枠を100%で表示すると、21pxおきの1画素の幅の縞が、窓の中ほどの行で、ちょうど21画素おきに、1画素の幅の赤で描かれ、縞の間は白だけである。縞は100本で、描く量は500以下である。同じ絵を重いものにすると、上限に収まるビットマップから引き伸ばされ、その行に赤い画素はなく、赤と白が混ざった画素が並ぶ。
#[test]
fn light_picture_larger_than_the_screen_limit_is_painted_sharply() {
    const STEP: u32 = 21;
    let svg = sparse_stripes(2100, STEP as usize);
    assert!(check_svg_limits(&svg).unwrap() <= 500);

    let light = middle_row_of_a_sheet_larger_than_the_screen_limit(&svg);
    let stretched = middle_row_of_a_sheet_larger_than_the_screen_limit(&heavy(&svg));

    let red: Vec<usize> = (0..light.len())
        .filter(|x| light[*x] == RED.0[..3])
        .collect();
    assert!(red.len() >= 10, "{red:?}");
    assert!(
        red.windows(2)
            .all(|pair| pair[1] - pair[0] == STEP as usize),
        "{red:?}"
    );
    let stripes = &light[red[0]..=red[red.len() - 1]];
    assert!(
        stripes
            .iter()
            .all(|pixel| pixel[..] == RED.0[..3] || *pixel == WHITE),
        "{stripes:?}"
    );
    assert!(!stretched.iter().any(|pixel| pixel[..] == RED.0[..3]));
    let mixed = stretched
        .iter()
        .filter(|pixel| is_between_red_and_white(pixel))
        .count();
    assert!(mixed >= red.len(), "{mixed} {}", red.len());
}

// 台紙より大きな枠の軽い描画オブジェクトは、書き出したPNGでも、直接描かれ、ぼやけない。300×200の台紙に600×400の枠を置くと、1画素の幅の縞は、縞のまま、台紙の画素の半分を赤くする。
#[test]
fn png_draws_a_light_frame_larger_than_the_sheet_sharply() {
    let frame = Frame {
        x: 0,
        y: 0,
        width: 600,
        height: 400,
    };
    let svg = stripes(frame.width);
    assert!(check_svg_limits(&svg).unwrap() <= 500);

    let picture = exported(SHEET, frame, &svg);

    assert_eq!(red_pixels(&picture).len(), (SHEET.0 / 2 * SHEET.1) as usize);
}

// 絵を描かず、枠だけを出す描画オブジェクトの描く量は、合計に入らない。描く量が500の5つと、ルートの要素の大きさが読めないSVGの1つでは、5つは台紙では窓に直接描かれ、台紙のビットマップは作られない。6つの項目がパネルに収まる高さの窓で、作られるビットマップは、サムネイルの5つだけである。
#[test]
fn amount_of_a_drawing_without_a_picture_is_not_added_to_the_total() {
    let dir = TempDir::new().unwrap();
    let sizeless = format!(
        r#"<svg xmlns="http://www.w3.org/2000/svg" width="100%" height="10" viewBox="0 0 10 10">{RED_SQUARE}</svg>"#
    );
    assert_eq!(check_svg_limits(&sizeless), Ok(2));
    let drawings = five_drawings_of_500_and(Some(&sizeless));
    let paints = direct_paints();
    let bitmaps = bitmap_draws();

    let mut runner = opened_with_drawings_at(&dir, &borrowed(&drawings), TALL_WINDOW, 1.);

    assert!(red_on_the_screen(&mut runner) > 0);
    assert!(
        direct_paints() >= paints + 5,
        "{}",
        direct_paints() - paints
    );
    assert_eq!(bitmap_draws(), bitmaps + 5);
}

// 軽い描画オブジェクトのサムネイルは、ビットマップに描かれる。そのビットマップは、1度だけ作られ、窓を描き直しても、作り直されない。描く量が500の赤い四角のサムネイルの中央は赤い。
#[test]
fn thumbnail_of_a_light_drawing_is_painted_through_a_bitmap_made_once() {
    let dir = TempDir::new().unwrap();
    let bitmaps = bitmap_draws();
    let mut runner = opened(&dir, &svg_of_amount(500), 1.);
    let [thumbnail] = labelled_areas(&runner, THUMBNAIL)[..] else {
        panic!("one thumbnail");
    };

    assert_eq!(painted_color(&mut runner, thumbnail.center()), RED.0[..3]);
    assert_eq!(bitmap_draws(), bitmaps + 1);

    runner.render();

    assert_eq!(bitmap_draws(), bitmaps + 1);
}

fn opened_with_light_drawings(dir: &TempDir, count: usize) -> TestingRunner {
    let drawings = vec![(FRAME, svg_of_amount(500)); count];
    opened_with_drawings(dir, &borrowed(&drawings))
}

// 軽い描画オブジェクトは、窓を1度描くたびに、台紙で1度だけ、直接描かれる。サムネイルは、直接描かれない。直接描いた回数は、軽いものが1つなら1ずつ、3つなら3ずつ増える。
#[test]
fn each_paint_of_the_window_paints_a_light_drawing_directly_once() {
    for count in [1, 3] {
        let dir = TempDir::new().unwrap();
        let mut runner = opened_with_light_drawings(&dir, count);
        runner.render();
        let paints = direct_paints();

        runner.render();
        assert_eq!(direct_paints(), paints + count);

        runner.render();
        assert_eq!(direct_paints(), paints + 2 * count);
    }
}

fn thumbnail_of_the_opened(svg: &str) -> RgbImage {
    let dir = TempDir::new().unwrap();
    let mut runner = opened(&dir, svg, 1.);
    let [thumbnail] = labelled_areas(&runner, THUMBNAIL)[..] else {
        panic!("one thumbnail");
    };
    let screen = image::load_from_memory(runner.render().as_bytes())
        .unwrap()
        .to_rgb8();
    let (left, top) = (thumbnail.left.floor() as u32, thumbnail.top.floor() as u32);
    let right = (thumbnail.left + thumbnail.width).ceil() as u32;
    let bottom = (thumbnail.top + thumbnail.height).ceil() as u32;
    image::imageops::crop_imm(&screen, left, top, right - left, bottom - top).to_image()
}

// サムネイルは、同じ絵なら、軽いものでも、重いものでも、すべての画素が同じである。どちらも、ビットマップに描かれるためである。青い四角、赤い円、回した緑の四角の絵で確かめる。
#[test]
fn thumbnail_looks_the_same_for_a_light_and_a_heavy_drawing_of_the_same_picture() {
    let svg = svg_of(SHAPES);
    assert!(check_svg_limits(&svg).unwrap() <= 500);

    let light = thumbnail_of_the_opened(&svg);
    let heavy = thumbnail_of_the_opened(&heavy(&svg));

    assert_eq!(light.dimensions(), heavy.dimensions());
    assert!(light == heavy);
    for color in [Rgb(RED.0[..3].try_into().unwrap()), GREEN, BLUE] {
        assert!(light.pixels().any(|pixel| *pixel == color), "{color:?}");
    }
}

// 選択されている描画オブジェクトは、上に別の描画オブジェクトが重なった所をつかんでも動く。同じ位置にある2つを開き、下のものを選択して、中央をドラッグする。
#[test]
fn selected_drawing_under_another_drawing_moves_when_dragged() {
    let dir = TempDir::new().unwrap();
    let drawings = [(FRAME, LEFT_HALF_RED), (FRAME, LEFT_HALF_RED)];
    let dialog = FakeDialog::opening(file_with_drawings(dir.path(), SHEET, &drawings));
    let mut runner = show(&dir, &dialog);
    press_open(&mut runner);
    assert_eq!(items(&runner).len(), 2);
    click_item(&mut runner, 1);
    let before = frame_areas(&runner)[0];
    let grip = before.center();

    drag(&mut runner, grip, (grip.0 + 40., grip.1 + 25.));

    let after = frame_areas(&runner)[0];
    assert_near(after.left, before.left + 40.);
    assert_near(after.top, before.top + 25.);
}
