use std::{
    io::{Cursor, Write},
    path::PathBuf,
};

use image::{ImageBuffer, ImageFormat, RgbImage, Rgba, RgbaImage};
use serde_json::{Value, json};
use sss_zine_document::{MAX_SAVE_FILE_SIZE, ReadZineError, RgbColor, read_zine};
use zip::{ZipWriter, write::SimpleFileOptions};

use super::support::encoded;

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

fn file_with_image(image: Vec<u8>) -> Vec<u8> {
    zip_of(&[
        ("manifest.json", manifest().to_string().into_bytes()),
        ("images/1.png", image),
    ])
}

fn assert_invalid(file: &[u8], case: &str) {
    assert_eq!(
        read_zine(file, MAX_SAVE_FILE_SIZE).unwrap_err(),
        ReadZineError::Invalid,
        "{case}"
    );
}

fn manifest() -> Value {
    json!({
        "version": 1,
        "sheet": { "width": 1200, "height": 1600 },
        "objects": [
            {
                "type": "image",
                "x": 40, "y": 60, "width": 4, "height": 3,
                "file": "images/1.png",
                "name": "sample.png"
            },
            {
                "type": "text",
                "x": -100, "y": 200, "width": 400, "height": 120,
                "font_size": 32,
                "text": "sample"
            }
        ]
    })
}

fn changed(pointer: &str, value: Value) -> Value {
    let mut manifest = manifest();
    *manifest.pointer_mut(pointer).unwrap() = value;
    manifest
}

fn without(pointer: &str, key: &str) -> Value {
    let mut manifest = manifest();
    let object = manifest.pointer_mut(pointer).unwrap();
    object.as_object_mut().unwrap().remove(key).unwrap();
    manifest
}

// 手で作った保存のファイルも、形式のとおりなら読み解ける。この下のテストは、このファイルを少しずつ変えて確かめる。
#[test]
fn file_made_by_hand_in_the_format_is_read() {
    let sheet = read_zine(&file_of(&manifest()), MAX_SAVE_FILE_SIZE).unwrap();

    assert_eq!((sheet.size().width(), sheet.size().height()), (1200, 1600));
    let image = sheet.objects()[0].as_image().unwrap();
    assert_eq!((image.x(), image.y()), (40., 60.));
    assert_eq!((image.width(), image.height()), (4., 3.));
    assert_eq!(image.file_name(), "sample.png");
    let text = sheet.objects()[1].as_text().unwrap();
    assert_eq!((text.x(), text.y()), (-100., 200.));
    assert_eq!((text.width(), text.height()), (400., 120.));
    assert_eq!(text.font_size(), 32);
    assert_eq!(text.text(), "sample");
}

// 形式の番号が、アプリの知っている番号より大きいファイルは、ほかの誤りと区別できる誤りになる。番号のほかの項目が形式に合わなくても、同じである。
#[test]
fn file_of_a_newer_version_is_told_apart() {
    let newer = changed("/version", json!(2));
    let newer_and_strange = json!({ "version": 3, "pages": [] });

    for manifest in [newer, newer_and_strange] {
        assert_eq!(
            read_zine(&file_of(&manifest), MAX_SAVE_FILE_SIZE).unwrap_err(),
            ReadZineError::NewerVersion,
            "{manifest}"
        );
    }
}

// 形式の番号は、どれだけ大きい整数でも、新しい番号として区別できる。32ビットに入らない数、64ビットに入らない数でも、同じである。
#[test]
fn file_of_a_huge_version_is_told_apart_as_newer() {
    for version in [
        "4294967295",
        "4294967296",
        "18446744073709551615",
        "18446744073709551616",
        "100000000000000000000000000000",
    ] {
        let manifest = manifest()
            .to_string()
            .replace("\"version\":1", &format!("\"version\":{version}"));
        assert!(manifest.contains(version));
        let file = zip_of(&[
            ("manifest.json", manifest.into_bytes()),
            ("images/1.png", rgba_png(4, 3)),
        ]);

        assert_eq!(
            read_zine(&file, MAX_SAVE_FILE_SIZE).unwrap_err(),
            ReadZineError::NewerVersion,
            "{version}"
        );
    }
}

// 形式の番号が1以上の整数でないファイルは、読み解けない。番号がない、0、負の数、小数、文字列のときである。大きい負の数、大きい小数でも、同じである。
#[test]
fn file_without_a_version_from_1_is_refused() {
    let no_version = without("", "version");
    let others = [
        json!(0),
        json!(-1),
        json!(1.5),
        json!(2.5),
        json!(-4_294_967_296_i64),
        json!(-1e30),
        json!(4_294_967_296.5),
        json!("1"),
        json!(null),
    ]
    .map(|version| changed("/version", version));

    for manifest in [no_version].into_iter().chain(others) {
        assert_eq!(
            read_zine(&file_of(&manifest), MAX_SAVE_FILE_SIZE).unwrap_err(),
            ReadZineError::Invalid,
            "{manifest}"
        );
    }
}

// 台紙のサイズ、オブジェクトの位置と大きさ、フォントサイズが、形式の決める範囲の数でないファイルは、読み解けない。台紙の辺は1から16384の整数、位置は-2147483648から2147483647、幅と高さは1から4294967295まで、フォントサイズは1以上の整数である。位置と大きさは、小数2桁までの数で、3桁以上の小数を持つ数は読み解けない。
#[test]
fn file_with_a_number_out_of_its_range_is_refused() {
    for (pointer, value) in [
        ("/sheet/width", json!(0)),
        ("/sheet/width", json!(16385)),
        ("/sheet/height", json!(0)),
        ("/sheet/height", json!(16385)),
        ("/sheet/width", json!(1200.5)),
        ("/sheet/width", json!("1200")),
        ("/objects/0/x", json!(87.2700001)),
        ("/objects/0/x", json!(0.001)),
        ("/objects/0/y", json!(2147483648_i64)),
        ("/objects/0/y", json!(2147483647.01)),
        ("/objects/0/width", json!(4294967295.01)),
        ("/objects/0/height", json!(0.004)),
        ("/objects/0/height", json!(0.99)),
        ("/objects/1/width", json!(0.5)),
        ("/objects/0/width", json!(0)),
        ("/objects/0/height", json!(0)),
        ("/objects/1/x", json!("0")),
        ("/objects/1/y", json!(-2147483649_i64)),
        ("/objects/1/y", json!(-2147483648.01)),
        ("/objects/1/width", json!(0)),
        ("/objects/1/width", json!(-1)),
        ("/objects/1/height", json!(0)),
        ("/objects/1/font_size", json!(0)),
        ("/objects/1/font_size", json!(1.5)),
    ] {
        let manifest = changed(pointer, value);

        assert_invalid(&file_of(&manifest), &manifest.to_string());
    }
}

// オブジェクトの位置と大きさは、小数2桁までの数として読み解ける。範囲の端の数も読み解ける。
#[test]
fn place_and_size_with_two_decimals_are_read() {
    let mut manifest = manifest();
    manifest["objects"][0]["x"] = json!(87.27);
    manifest["objects"][0]["y"] = json!(-0.5);
    manifest["objects"][0]["width"] = json!(100.4);
    manifest["objects"][0]["height"] = json!(1.01);
    manifest["objects"][1]["x"] = json!(-2147483648);
    manifest["objects"][1]["y"] = json!(2147483647);
    manifest["objects"][1]["width"] = json!(4294967295_u32);

    let sheet = read_zine(&file_of(&manifest), MAX_SAVE_FILE_SIZE).unwrap();

    let image = &sheet.objects()[0];
    assert_eq!(
        (image.x(), image.y(), image.width(), image.height()),
        (87.27, -0.5, 100.4, 1.01)
    );
    let text = &sheet.objects()[1];
    assert_eq!(
        (text.x(), text.y(), text.width()),
        (
            f64::from(i32::MIN),
            f64::from(i32::MAX),
            f64::from(u32::MAX)
        )
    );
}

// 画像の中身が、赤、緑、青、不透明度が8ビットずつのPNGでないファイルは、読み解けない。JPEG、不透明度のないPNG、16ビットのPNG、途中で切れたPNGで確かめる。
#[test]
fn file_with_an_image_that_is_not_an_rgba_png_is_refused() {
    let jpeg = encoded(RgbImage::new(4, 3), ImageFormat::Jpeg);
    let rgb_png = encoded(RgbImage::new(4, 3), ImageFormat::Png);
    let deep_png = encoded(
        ImageBuffer::<Rgba<u16>, Vec<u16>>::new(4, 3),
        ImageFormat::Png,
    );
    let whole = rgba_png(4, 3);
    let truncated_png = whole[..whole.len() / 2].to_vec();

    for (case, image) in [
        ("jpeg", jpeg),
        ("rgb png", rgb_png),
        ("16 bit png", deep_png),
        ("truncated png", truncated_png),
    ] {
        assert_invalid(&file_with_image(image), case);
    }
}

// PNGの画素の数が、manifest.jsonの画像の幅と高さと違うファイルも、読み解ける。画像は、manifest.jsonの幅と高さを持ち、画素はPNGのままである。
#[test]
fn file_with_an_image_of_another_size_is_read() {
    for (case, size) in [("wider", (5, 3)), ("taller", (4, 4)), ("swapped", (3, 4))] {
        let sheet = read_zine(
            &file_with_image(rgba_png(size.0, size.1)),
            MAX_SAVE_FILE_SIZE,
        )
        .unwrap();

        let image = sheet.objects()[0].as_image().unwrap();
        assert_eq!((image.width(), image.height()), (4., 3.), "{case}");
        assert_eq!((image.pixel_width(), image.pixel_height()), size, "{case}");
        assert_eq!(
            image.pixels().len(),
            (size.0 * size.1 * 4) as usize,
            "{case}"
        );
    }
}

// zipでないバイト列、manifest.jsonのないzip、manifest.jsonがJSONでないzipは、読み解けない。
#[test]
fn bytes_that_are_not_a_zip_with_a_json_manifest_are_refused() {
    let no_manifest = zip_of(&[("images/1.png", rgba_png(4, 3))]);
    let broken_manifest = zip_of(&[("manifest.json", b"not json".to_vec())]);
    let whole = file_of(&manifest());
    let truncated = whole[..whole.len() / 2].to_vec();

    for (case, file) in [
        ("empty", Vec::new()),
        ("text", b"sample".to_vec()),
        ("png", rgba_png(4, 3)),
        ("truncated zip", truncated),
        ("no manifest", no_manifest),
        ("broken manifest", broken_manifest),
    ] {
        assert_invalid(&file, case);
    }
}

// 形式の表の項目が1つでも欠けたファイルは、読み解けない。
#[test]
fn file_without_a_required_item_is_refused() {
    for (pointer, key) in [
        ("", "sheet"),
        ("", "objects"),
        ("/sheet", "width"),
        ("/sheet", "height"),
        ("/objects/0", "type"),
        ("/objects/0", "x"),
        ("/objects/0", "y"),
        ("/objects/0", "width"),
        ("/objects/0", "height"),
        ("/objects/0", "file"),
        ("/objects/0", "name"),
        ("/objects/1", "type"),
        ("/objects/1", "x"),
        ("/objects/1", "y"),
        ("/objects/1", "width"),
        ("/objects/1", "height"),
        ("/objects/1", "font_size"),
        ("/objects/1", "text"),
    ] {
        let manifest = without(pointer, key);

        assert_invalid(&file_of(&manifest), &format!("{pointer} {key}"));
    }
}

// 形式の表にない種類のオブジェクトがあるファイルは、読み解けない。
#[test]
fn file_with_an_object_of_an_unknown_type_is_refused() {
    let manifest = changed("/objects/1/type", json!("shape"));

    assert_invalid(&file_of(&manifest), "shape");
}

// 画像のPNGがzipの中にないファイルは、読み解けない。
#[test]
fn file_without_the_png_of_an_image_is_refused() {
    let manifest = changed("/objects/0/file", json!("images/2.png"));

    assert_invalid(&file_of(&manifest), "images/2.png");
}

// 形式の表にない項目と、manifest.jsonが指していないzipの中のファイルは、無視される。
#[test]
fn unknown_items_and_unused_entries_are_ignored() {
    let mut manifest = manifest();
    manifest["made_by"] = json!("sample");
    manifest["sheet"]["color"] = json!("white");
    manifest["objects"][0]["rotation"] = json!(90);
    manifest["objects"][1]["font"] = json!("sample");
    let file = zip_of(&[
        ("notes.txt", b"sample".to_vec()),
        ("manifest.json", manifest.to_string().into_bytes()),
        ("images/1.png", rgba_png(4, 3)),
        ("images/9.png", rgba_png(1, 1)),
    ]);

    let sheet = read_zine(&file, MAX_SAVE_FILE_SIZE).unwrap();

    assert_eq!(sheet.objects().len(), 2);
}

// 画像を読むときは、manifest.jsonの`file`の値に従う。番号の決まりに合わない名前でも、2つの画像が同じPNGを指していても、読み解ける。
#[test]
fn images_are_read_from_the_entries_that_the_manifest_names() {
    let mut manifest = manifest();
    manifest["objects"][0]["file"] = json!("pictures/sample.png");
    let second = manifest["objects"][0].clone();
    manifest["objects"].as_array_mut().unwrap().push(second);
    let file = zip_of(&[
        ("manifest.json", manifest.to_string().into_bytes()),
        ("pictures/sample.png", rgba_png(4, 3)),
    ]);

    let sheet = read_zine(&file, MAX_SAVE_FILE_SIZE).unwrap();

    assert_eq!(sheet.objects().len(), 3);
    assert!(sheet.objects()[0].as_image().is_some());
    assert!(sheet.objects()[2].as_image().is_some());
}

// オブジェクトのないファイルは、オブジェクトのない台紙として読み解ける。
#[test]
fn file_without_objects_is_read_as_an_empty_sheet() {
    let manifest = changed("/objects", json!([]));
    let file = zip_of(&[("manifest.json", manifest.to_string().into_bytes())]);

    let sheet = read_zine(&file, MAX_SAVE_FILE_SIZE).unwrap();

    assert!(sheet.objects().is_empty());
}

// 画像のファイル名にフォルダーが入っているファイルを読み解くと、画像のファイルの場所は、最後のファイル名だけになる。区切りは、`\\`でも`/`でも同じである。
#[test]
fn folders_in_the_name_of_an_image_are_dropped() {
    for (name, file_name) in [
        ("C:\\folder\\sample.png", "sample.png"),
        ("folder/inner/sample.png", "sample.png"),
        ("folder\\inner/sample.png", "sample.png"),
        ("sample.png", "sample.png"),
    ] {
        let manifest = changed("/objects/0/name", json!(name));

        let sheet = read_zine(&file_of(&manifest), MAX_SAVE_FILE_SIZE).unwrap();

        let image = sheet.objects()[0].as_image().unwrap();
        assert_eq!(image.path(), PathBuf::from(file_name), "{name}");
    }
}

fn long_text_manifest() -> Value {
    json!({
        "version": 1,
        "sheet": { "width": 1200, "height": 1600 },
        "objects": [
            {
                "type": "text",
                "x": 0, "y": 0, "width": 400, "height": 120,
                "font_size": 32,
                "text": "a".repeat(100_000)
            }
        ]
    })
}

fn with_declared_size(mut file: Vec<u8>, size: u32) -> Vec<u8> {
    let central = file
        .windows(4)
        .rposition(|bytes| bytes == b"PK\x01\x02")
        .unwrap();
    file[22..26].copy_from_slice(&size.to_le_bytes());
    file[central + 24..central + 28].copy_from_slice(&size.to_le_bytes());
    file
}

// 保存のファイルを開くときの、中身の大きさの上限は、512MBである。
#[test]
fn limit_of_a_save_file_is_512_mb() {
    assert_eq!(MAX_SAVE_FILE_SIZE, 512 * 1024 * 1024);
}

// zipの中身は、展開した後の大きさの合計が上限までなら読み解け、上限を1バイトでも超えると、大きすぎるという誤りになる。合計は、manifest.jsonと、画像のPNGと、PNGをデコードした画素の大きさを足した数である。画素は、1つにつき4バイトである。画素を数えなければ収まる上限でも、manifest.jsonだけで上限を超えるときも、同じ誤りになる。
#[test]
fn contents_are_read_up_to_the_limit_and_refused_one_byte_over_it() {
    let manifest = manifest().to_string().into_bytes();
    let png = rgba_png(4, 3);
    let manifest_size = manifest.len() as u64;
    let packed = manifest_size + png.len() as u64;
    let total = packed + 4 * 3 * 4;
    let file = zip_of(&[("manifest.json", manifest), ("images/1.png", png)]);

    assert!(read_zine(&file, total).is_ok());
    for limit in [total - 1, packed, manifest_size, manifest_size - 1, 0] {
        assert_eq!(
            read_zine(&file, limit).unwrap_err(),
            ReadZineError::TooLarge,
            "{limit}"
        );
    }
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

// いくつかの画像が同じPNGを指しているときは、そのPNGと、その画素の大きさを、画像の数だけ数える。画像ごとに、PNGを展開し、デコードするからである。5つの画像で確かめる。合計がちょうど上限なら読み解け、1バイトでも超えると、大きすぎるという誤りになる。
#[test]
fn png_that_several_images_name_counts_once_for_each_image() {
    let manifest = images_manifest(50, 50, 5).to_string().into_bytes();
    let png = rgba_png(50, 50);
    let total = (manifest.len() + 5 * (png.len() + 50 * 50 * 4)) as u64;
    let file = zip_of(&[("manifest.json", manifest), ("images/1.png", png)]);

    assert_eq!(read_zine(&file, total).unwrap().objects().len(), 5);
    assert_eq!(
        read_zine(&file, total - 1).unwrap_err(),
        ReadZineError::TooLarge
    );
}

// よく縮む画像は、PNGが小さくても、画素の大きさで上限を超える。200px×200pxの透明な画像の画素は、160000バイトである。ファイルより大きい上限でも、画素が収まらなければ、大きすぎるという誤りになる。
#[test]
fn pixels_of_an_image_that_packs_well_count_against_the_limit() {
    let manifest = images_manifest(200, 200, 1).to_string().into_bytes();
    let png = rgba_png(200, 200);
    let total = (manifest.len() + png.len() + 200 * 200 * 4) as u64;
    let file = zip_of(&[("manifest.json", manifest), ("images/1.png", png)]);
    assert!(file.len() < 100_000, "{}", file.len());

    assert_eq!(
        read_zine(&file, 100_000).unwrap_err(),
        ReadZineError::TooLarge
    );
    assert!(read_zine(&file, total).is_ok());
}

// 画素の大きさは、manifest.jsonの幅と高さではなく、PNGの見出しの幅と高さで数える。manifest.jsonが4px×3pxと書いていても、PNGが200px×200pxなら、その画素で上限を超える。上限が足りるときは、読み解ける。
#[test]
fn pixels_are_counted_from_the_png_and_not_from_the_manifest() {
    let manifest = images_manifest(4, 3, 1).to_string().into_bytes();
    let png = rgba_png(200, 200);
    let packed = (manifest.len() + png.len()) as u64;
    let file = zip_of(&[("manifest.json", manifest), ("images/1.png", png)]);

    assert_eq!(
        read_zine(&file, packed + 4 * 3 * 4).unwrap_err(),
        ReadZineError::TooLarge
    );
    assert!(read_zine(&file, packed + 200 * 200 * 4).is_ok());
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

// PNGの見出しが16384px×16384pxと書いている画像は、画素が512MBを超えるので、512MBの上限では、大きすぎるという誤りになる。画素をデコードする前に分かるので、テストは大きいデータを作らない。見出しが4px×3pxのままなら、読み解ける。
#[test]
fn png_that_declares_more_pixels_than_512_mb_is_refused_before_it_is_decoded() {
    let file = file_with_png_declaring(16384, 16384);

    assert_eq!(
        read_zine(&file, MAX_SAVE_FILE_SIZE).unwrap_err(),
        ReadZineError::TooLarge
    );
    assert!(read_zine(&file_with_png_declaring(4, 3), MAX_SAVE_FILE_SIZE).is_ok());
}

// 上限は、ファイルの大きさではなく、展開した後の大きさに掛かる。よく縮む長い文字を持つファイルは、ファイルが上限より小さくても、大きすぎるという誤りになる。上限が展開した後の大きさ以上なら、読み解ける。
#[test]
fn limit_counts_the_unpacked_size_and_not_the_size_of_the_file() {
    let manifest = long_text_manifest().to_string().into_bytes();
    let unpacked = manifest.len() as u64;
    let file = zip_of(&[("manifest.json", manifest)]);
    assert!(file.len() < 10_000, "{}", file.len());

    assert_eq!(
        read_zine(&file, 10_000).unwrap_err(),
        ReadZineError::TooLarge
    );
    assert!(read_zine(&file, unpacked).is_ok());
}

// zipの見出しが、展開した後の大きさを実際より小さく書いているファイルは、読み解けない。見出しの大きさを超えて展開しないからである。見出しを書き換える前のファイルは、同じ上限で読み解ける。
#[test]
fn file_that_unpacks_to_more_than_its_zip_header_declares_is_refused() {
    let manifest = long_text_manifest().to_string().into_bytes();
    let unpacked = manifest.len() as u64;
    let honest = zip_of(&[("manifest.json", manifest)]);
    assert!(read_zine(&honest, unpacked).is_ok());

    let lying = with_declared_size(honest, 1);

    assert_eq!(
        read_zine(&lying, unpacked).unwrap_err(),
        ReadZineError::Invalid
    );
}

fn with_font_family(value: Value) -> Value {
    let mut manifest = manifest();
    manifest["objects"][1]["font_family"] = value;
    manifest
}

fn font_family_read_from(manifest: &Value) -> Option<String> {
    let sheet = read_zine(&file_of(manifest), MAX_SAVE_FILE_SIZE).unwrap();
    sheet.objects()[1]
        .as_text()
        .unwrap()
        .font_family()
        .map(str::to_owned)
}

// テキストオブジェクトのフォントは、なくてもよい。ないときと、nullのときは、既定のフォントとして読む。名前があれば、その名前を読む。
#[test]
fn font_family_is_read_as_the_default_font_when_it_is_missing_or_null() {
    assert_eq!(font_family_read_from(&manifest()), None);
    assert_eq!(font_family_read_from(&with_font_family(Value::Null)), None);
    assert_eq!(
        font_family_read_from(&with_font_family(json!("Sample Serif"))),
        Some("Sample Serif".to_owned())
    );
}

// テキストオブジェクトのフォントが、文字列でもnullでもないファイルは、読み解けない。
#[test]
fn file_with_a_font_family_that_is_not_a_string_is_refused() {
    for value in [json!(5), json!(true), json!(["Sample Serif"]), json!({})] {
        let manifest = with_font_family(value);

        assert_invalid(&file_of(&manifest), &manifest.to_string());
    }
}

// テキストオブジェクトのフォントが空の文字列のファイルは、読み解けない。アプリは、空の名前を作らない。
#[test]
fn file_with_an_empty_font_family_is_refused() {
    assert_invalid(&file_of(&with_font_family(json!(""))), "empty font family");
}

fn with_color(value: Value) -> Value {
    let mut manifest = manifest();
    manifest["objects"][1]["color"] = value;
    manifest
}

fn color_read_from(manifest: &Value) -> RgbColor {
    let sheet = read_zine(&file_of(manifest), MAX_SAVE_FILE_SIZE).unwrap();
    sheet.objects()[1].as_text().unwrap().color()
}

// テキストオブジェクトの文字の色は、なくてもよい。ないときと、nullのときは、黒として読む。色のコードは、大文字でも小文字でも読む。
#[test]
fn color_is_read_as_black_when_it_is_missing_or_null() {
    assert_eq!(color_read_from(&manifest()), RgbColor::BLACK);
    assert_eq!(color_read_from(&with_color(Value::Null)), RgbColor::BLACK);
    assert_eq!(
        color_read_from(&with_color(json!("#c81e28"))),
        RgbColor::new(200, 30, 40)
    );
    assert_eq!(
        color_read_from(&with_color(json!("#C81E28"))),
        RgbColor::new(200, 30, 40)
    );
}

// テキストオブジェクトの文字の色が、ハッシュと6桁の16進数でないファイルは、読み解けない。
#[test]
fn file_with_a_color_that_is_not_a_color_code_is_refused() {
    for value in [
        json!("c81e28"),
        json!("#c81e2"),
        json!("#c81e28ff"),
        json!("#g81e28"),
        json!("red"),
        json!(5),
        json!([200, 30, 40]),
    ] {
        let manifest = with_color(value);

        assert_invalid(&file_of(&manifest), &manifest.to_string());
    }
}
