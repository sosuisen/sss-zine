use sss_zine_document::{MAX_SAVE_FILE_SIZE, ReadZineError, RgbColor, read_zine};

use super::support::zip_of;

const PINK: RgbColor = RgbColor::new(255, 192, 203);

fn file_with_sheet(sheet: &str) -> Vec<u8> {
    let manifest = format!(r#"{{"version": 1, "sheet": {sheet}, "objects": []}}"#);
    zip_of(&[("manifest.json", manifest.into_bytes())])
}

// 背景色の項目がない保存のファイルは、白い台紙として開く。
#[test]
fn file_without_a_background_opens_white() {
    let bytes = file_with_sheet(r#"{"width": 640, "height": 480}"#);

    let sheet = read_zine(&bytes, MAX_SAVE_FILE_SIZE).unwrap();

    assert_eq!(sheet.background(), RgbColor::WHITE);
}

// 背景色の項目がnullの保存のファイルも、白い台紙として開く。
#[test]
fn file_with_a_null_background_opens_white() {
    let bytes = file_with_sheet(r#"{"width": 640, "height": 480, "background": null}"#);

    let sheet = read_zine(&bytes, MAX_SAVE_FILE_SIZE).unwrap();

    assert_eq!(sheet.background(), RgbColor::WHITE);
}

// 背景色の項目が色の形でない保存のファイルは、保存のファイルではない。大文字の16進数は読める。
#[test]
fn file_with_a_broken_background_is_invalid() {
    for background in [
        r##""#12345""##,
        r#""ffffff""#,
        r##""#gggggg""##,
        "255",
        "true",
        "[]",
        "{}",
    ] {
        let bytes = file_with_sheet(&format!(
            r#"{{"width": 640, "height": 480, "background": {background}}}"#
        ));

        assert_eq!(
            read_zine(&bytes, MAX_SAVE_FILE_SIZE).err(),
            Some(ReadZineError::Invalid),
            "{background}"
        );
    }
    let bytes = file_with_sheet(r##"{"width": 640, "height": 480, "background": "#FFC0CB"}"##);
    assert_eq!(
        read_zine(&bytes, MAX_SAVE_FILE_SIZE).unwrap().background(),
        PINK
    );
}
