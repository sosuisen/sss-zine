use std::io::{Cursor, Write};

use drawing_function_api::limits;
use image::{DynamicImage, ImageFormat, Rgba, RgbaImage};
use serde_json::{Value, json};
use sss_zine_document::{BlendMode, MAX_SAVE_FILE_SIZE, Object, read_zine};
use zip::{ZipWriter, write::SimpleFileOptions};

pub(super) fn encoded(image: impl Into<DynamicImage>, format: ImageFormat) -> Vec<u8> {
    let mut bytes = Cursor::new(Vec::new());
    image.into().write_to(&mut bytes, format).unwrap();
    bytes.into_inner()
}

pub(super) fn svg(width: u32, height: u32) -> String {
    format!(
        "<svg xmlns=\"http://www.w3.org/2000/svg\" width=\"{width}\" height=\"{height}\" viewBox=\"0 0 {width} {height}\"/>"
    )
}

pub(super) fn long_svg() -> String {
    format!(
        r#"<svg xmlns="http://www.w3.org/2000/svg" width="20" height="10">{}</svg>"#,
        " ".repeat(limits::SVG_BYTES)
    )
}

pub(super) fn zip_of(entries: &[(&str, Vec<u8>)]) -> Vec<u8> {
    let mut zip = ZipWriter::new(Cursor::new(Vec::new()));
    for (name, content) in entries {
        zip.start_file(*name, SimpleFileOptions::default()).unwrap();
        zip.write_all(content).unwrap();
    }
    zip.finish().unwrap().into_inner()
}

pub(super) fn rgba_png(width: u32, height: u32) -> Vec<u8> {
    encoded(RgbaImage::new(width, height), ImageFormat::Png)
}

pub(super) fn pixels_png(width: u32, height: u32) -> Vec<u8> {
    let mut image = RgbaImage::new(width, height);
    for (x, y, pixel) in image.enumerate_pixels_mut() {
        *pixel = Rgba([x as u8, y as u8, 7, 200]);
    }
    encoded(image, ImageFormat::Png)
}

pub(super) fn file_of(manifest: &Value) -> Vec<u8> {
    zip_of(&[
        ("manifest.json", manifest.to_string().into_bytes()),
        ("images/1.png", rgba_png(4, 3)),
    ])
}

pub(super) fn images_manifest(width: u32, height: u32, count: usize) -> Value {
    let image = json!({
        "type": "image",
        "x": 0, "y": 0, "width": width, "height": height,
        "file": "images/1.png",
        "name": "sample.png"
    });
    json!({
        "version": 1,
        "sheet": { "width": 1200, "height": 1600 },
        "objects": vec![image; count]
    })
}

fn crc32(bytes: &[u8]) -> u32 {
    let mut crc = u32::MAX;
    for byte in bytes {
        crc ^= u32::from(*byte);
        for _ in 0..8 {
            let low_bit = crc & 1;
            crc >>= 1;
            if low_bit == 1 {
                crc ^= 0xEDB8_8320;
            }
        }
    }
    !crc
}

pub(super) fn file_with_png_declaring(width: u32, height: u32) -> Vec<u8> {
    let mut png = rgba_png(4, 3);
    png[16..20].copy_from_slice(&width.to_be_bytes());
    png[20..24].copy_from_slice(&height.to_be_bytes());
    let crc = crc32(&png[12..29]);
    png[29..33].copy_from_slice(&crc.to_be_bytes());
    zip_of(&[
        (
            "manifest.json",
            images_manifest(width, height, 1).to_string().into_bytes(),
        ),
        ("images/1.png", png),
    ])
}

pub(super) fn drawing_manifest(drawing: Value) -> Vec<u8> {
    let manifest = json!({
        "version": 1,
        "sheet": { "width": 1200, "height": 1600 },
        "objects": [drawing]
    });
    zip_of(&[
        ("manifest.json", manifest.to_string().into_bytes()),
        ("drawings/1.svg", svg(20, 10).into_bytes()),
        ("drawings/bad.svg", vec![0xff, 0xfe]),
    ])
}

pub(super) fn drawing_entry() -> Value {
    json!({
        "type": "drawing",
        "x": 1, "y": 2, "width": 20, "height": 10,
        "plugin": "shapes/star.wasm",
        "plugin_version": 1,
        "arguments": [{ "name": "fill", "type": "color", "value": "ffd700" }],
        "file": "drawings/1.svg"
    })
}

pub(super) fn drawing_entry_with(key: &str, value: Value) -> Value {
    let mut entry = drawing_entry();
    entry[key] = value;
    entry
}

pub(super) fn blends_of(objects: &[Object]) -> Vec<BlendMode> {
    objects.iter().map(Object::blend).collect()
}

pub(super) fn blends_read(file: &[u8]) -> Vec<BlendMode> {
    blends_of(read_zine(file, MAX_SAVE_FILE_SIZE).unwrap().objects())
}

pub(super) fn flips_of(objects: &[Object]) -> Vec<(bool, bool)> {
    objects
        .iter()
        .map(|object| {
            (
                object.is_flipped_horizontally(),
                object.is_flipped_vertically(),
            )
        })
        .collect()
}

pub(super) fn flips_read(file: &[u8]) -> Vec<(bool, bool)> {
    flips_of(read_zine(file, MAX_SAVE_FILE_SIZE).unwrap().objects())
}

pub(super) fn visibilities_read(file: &[u8]) -> Vec<bool> {
    read_zine(file, MAX_SAVE_FILE_SIZE)
        .unwrap()
        .objects()
        .iter()
        .map(Object::is_visible)
        .collect()
}
