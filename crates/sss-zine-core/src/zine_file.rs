use std::io::{Cursor, Write};

use image::{ExtendedColorType, ImageEncoder, codecs::png::PngEncoder};
use serde::Serialize;
use zip::{CompressionMethod, ZipWriter, write::SimpleFileOptions};

use crate::{ImageObject, Object, Sheet};

const VERSION: u32 = 1;
const MANIFEST_NAME: &str = "manifest.json";

#[derive(Serialize)]
struct Manifest {
    version: u32,
    sheet: SheetEntry,
    objects: Vec<ObjectEntry>,
}

#[derive(Serialize)]
struct SheetEntry {
    width: u32,
    height: u32,
}

#[derive(Serialize)]
#[serde(tag = "type", rename_all = "lowercase")]
enum ObjectEntry {
    Image {
        x: i32,
        y: i32,
        width: u32,
        height: u32,
        file: String,
        name: String,
    },
    Text {
        x: i32,
        y: i32,
        width: u32,
        height: u32,
        font_size: u32,
        text: String,
    },
}

fn image_file_name(number: u32) -> String {
    format!("images/{number}.png")
}

fn entries_of(sheet: &Sheet) -> Vec<ObjectEntry> {
    let mut numbers = 1..;
    sheet
        .objects()
        .iter()
        .map(|object| match object {
            Object::Image(image) => ObjectEntry::Image {
                x: image.x(),
                y: image.y(),
                width: image.width(),
                height: image.height(),
                file: numbers.next().map(image_file_name).unwrap_or_default(),
                name: image.file_name(),
            },
            Object::Text(text) => ObjectEntry::Text {
                x: text.x(),
                y: text.y(),
                width: text.width(),
                height: text.height(),
                font_size: text.font_size(),
                text: text.text().to_owned(),
            },
        })
        .collect()
}

pub(crate) fn write_zine(sheet: &Sheet) -> Vec<u8> {
    let manifest = Manifest {
        version: VERSION,
        sheet: SheetEntry {
            width: sheet.size().width(),
            height: sheet.size().height(),
        },
        objects: entries_of(sheet),
    };
    let manifest = serde_json::to_vec_pretty(&manifest).expect("a manifest always turns into JSON");

    let mut zip = ZipWriter::new(Cursor::new(Vec::new()));
    add_entry(
        &mut zip,
        MANIFEST_NAME,
        CompressionMethod::Deflated,
        &manifest,
    );
    let images = sheet.objects().iter().filter_map(Object::as_image);
    for (image, number) in images.zip(1..) {
        add_entry(
            &mut zip,
            &image_file_name(number),
            CompressionMethod::Stored,
            &png_of(image),
        );
    }
    zip.finish()
        .expect("a zip file in memory can always be finished")
        .into_inner()
}

fn add_entry(
    zip: &mut ZipWriter<Cursor<Vec<u8>>>,
    name: &str,
    compression: CompressionMethod,
    content: &[u8],
) {
    let options = SimpleFileOptions::default().compression_method(compression);
    zip.start_file(name, options)
        .and_then(|()| Ok(zip.write_all(content)?))
        .expect("an entry of a zip file in memory can always be written");
}

fn png_of(image: &ImageObject) -> Vec<u8> {
    let mut png = Vec::new();
    PngEncoder::new(&mut png)
        .write_image(
            image.pixels(),
            image.width(),
            image.height(),
            ExtendedColorType::Rgba8,
        )
        .expect("pixels that fill the width and the height always turn into PNG");
    png
}
