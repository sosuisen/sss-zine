use std::{
    io::{Cursor, Read},
    path::PathBuf,
};

use sss_zine_core::{Effect, Event, FileEffect, Model, ScreenEffect};
use zip::ZipArchive;

use super::images::model_with_sheet;

fn entry(bytes: &[u8], name: &str) -> Option<Vec<u8>> {
    let mut zip = ZipArchive::new(Cursor::new(bytes)).unwrap();
    let mut file = zip.by_name(name).ok()?;
    let mut content = Vec::new();
    file.read_to_end(&mut content).unwrap();
    Some(content)
}

fn thumbnail_drawn(model: &mut Model, path: PathBuf, png: Option<Vec<u8>>) -> Vec<u8> {
    let effects = model.handle(Event::ThumbnailDrawn { path, png });
    let [Effect::File(FileEffect::WriteSaveFile { bytes, .. })] = effects.as_slice() else {
        panic!("missing the effect that writes the file: {effects:?}");
    };
    bytes.clone()
}

// 保存の場所を選ぶと、台紙のサムネイルを描くよう画面に頼み、描かれた画像は、保存のファイルのルートに`thumbnail.png`として入る。
#[test]
fn drawn_thumbnail_goes_to_the_root_of_the_save_file() {
    let mut model = model_with_sheet();
    let sheet = model.sheet().unwrap().clone();
    let path = PathBuf::from("sample.zine");

    let effects = model.handle(Event::SavePathChosen(path.clone()));

    assert_eq!(
        effects,
        [Effect::Screen(ScreenEffect::DrawThumbnail {
            sheet,
            path: path.clone(),
        })]
    );
    let bytes = thumbnail_drawn(&mut model, path, Some(b"thumbnail".to_vec()));
    assert_eq!(entry(&bytes, "thumbnail.png"), Some(b"thumbnail".to_vec()));
}
