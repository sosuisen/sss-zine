use std::{
    io::{Cursor, Write},
    path::PathBuf,
};

use image::{ExtendedColorType, ImageEncoder, codecs::png::PngEncoder};
use serde::Serialize;
use zip::{CompressionMethod, ZipWriter, write::SimpleFileOptions};

use crate::{ImageObject, Object, Sheet};

const EXTENSION: &str = "zine";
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

pub(crate) fn with_zine_extension(path: PathBuf) -> PathBuf {
    let has_extension = path
        .extension()
        .is_some_and(|extension| extension.eq_ignore_ascii_case(EXTENSION));
    if has_extension {
        return path;
    }
    let mut path = path.into_os_string();
    path.push(".");
    path.push(EXTENSION);
    PathBuf::from(path)
}

pub(crate) fn write_zine(sheet: &Sheet) -> Vec<u8> {
    let mut images = Vec::new();
    let objects = sheet
        .objects()
        .iter()
        .map(|object| match object {
            Object::Image(image) => {
                let file = format!("images/{}.png", images.len() + 1);
                images.push((file.clone(), png_of(image)));
                ObjectEntry::Image {
                    x: image.x(),
                    y: image.y(),
                    width: image.width(),
                    height: image.height(),
                    file,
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
        .collect();
    let manifest = Manifest {
        version: VERSION,
        sheet: SheetEntry {
            width: sheet.size().width(),
            height: sheet.size().height(),
        },
        objects,
    };
    let manifest = serde_json::to_vec_pretty(&manifest).expect("a manifest always turns into JSON");

    let mut zip = ZipWriter::new(Cursor::new(Vec::new()));
    add_entry(
        &mut zip,
        MANIFEST_NAME,
        CompressionMethod::Deflated,
        &manifest,
    );
    for (file, png) in images {
        add_entry(&mut zip, &file, CompressionMethod::Stored, &png);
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
