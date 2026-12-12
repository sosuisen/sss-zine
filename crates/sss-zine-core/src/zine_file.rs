use std::io::{Cursor, Write};

use serde::Serialize;
use zip::{CompressionMethod, ZipWriter, write::SimpleFileOptions};

use crate::Sheet;

const VERSION: u32 = 1;
const MANIFEST_NAME: &str = "manifest.json";

#[derive(Serialize)]
struct Manifest {
    version: u32,
    sheet: SheetEntry,
    objects: Vec<()>,
}

#[derive(Serialize)]
struct SheetEntry {
    width: u32,
    height: u32,
}

pub(crate) fn write_zine(sheet: &Sheet) -> Vec<u8> {
    let manifest = Manifest {
        version: VERSION,
        sheet: SheetEntry {
            width: sheet.size().width(),
            height: sheet.size().height(),
        },
        objects: Vec::new(),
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
