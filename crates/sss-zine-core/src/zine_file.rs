use std::io::{Cursor, Write};

use serde::Serialize;
use zip::{CompressionMethod, ZipWriter, write::SimpleFileOptions};

use crate::{Object, Sheet};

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

fn image_file_name(number: usize) -> String {
    format!("images/{number}.png")
}

fn entries_of(sheet: &Sheet) -> Vec<ObjectEntry> {
    let mut image_count = 0;
    sheet
        .objects()
        .iter()
        .map(|object| match object {
            Object::Image(image) => {
                image_count += 1;
                ObjectEntry::Image {
                    x: image.x(),
                    y: image.y(),
                    width: image.width(),
                    height: image.height(),
                    file: image_file_name(image_count),
                    name: image.file_name(),
                }
            }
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
    let deflated = SimpleFileOptions::default().compression_method(CompressionMethod::Deflated);
    zip.start_file(MANIFEST_NAME, deflated)
        .and_then(|()| Ok(zip.write_all(&manifest)?))
        .and_then(|()| zip.finish())
        .expect("a zip file in memory can always be written")
        .into_inner()
}
