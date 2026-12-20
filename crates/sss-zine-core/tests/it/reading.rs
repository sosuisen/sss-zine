use std::io::{Cursor, Write};

use image::{ImageFormat, RgbaImage};
use serde_json::{Value, json};
use zip::{ZipWriter, write::SimpleFileOptions};

use super::images::encoded;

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

pub(super) fn file_of(manifest: &Value) -> Vec<u8> {
    zip_of(&[
        ("manifest.json", manifest.to_string().into_bytes()),
        ("images/1.png", rgba_png(4, 3)),
    ])
}

fn images_manifest(width: u32, height: u32, count: usize) -> Value {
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
