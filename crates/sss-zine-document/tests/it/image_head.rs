use image::{ImageFormat, RgbImage};
use sss_zine_document::{BackgroundImage, DecodedImage};

use super::support::encoded;

// PNG、JPEG、BMP、GIF、WebPのファイルの先頭は、置ける画像の先頭である。先頭の16バイトで確かめる。
#[test]
fn heads_of_placeable_image_files_are_heads_of_images() {
    for format in [
        ImageFormat::Png,
        ImageFormat::Jpeg,
        ImageFormat::Bmp,
        ImageFormat::Gif,
        ImageFormat::WebP,
    ] {
        let bytes = encoded(RgbImage::new(4, 3), format);

        assert!(DecodedImage::is_head_of_image(&bytes[..16]), "{format:?}");
    }
}

// TIFF、テキスト、空のファイルの先頭は、置ける画像の先頭ではない。
#[test]
fn heads_of_other_files_are_not_heads_of_images() {
    let heads: [&[u8]; 3] = [b"II*\x00\x08\x00\x00\x00", b"sample", b""];

    for head in heads {
        assert!(!DecodedImage::is_head_of_image(head), "{head:?}");
    }
}

// PNG、JPEG、BMP、GIF、WebPのファイルは、デコードされて、その大きさの画素になる。
#[test]
fn placeable_image_files_are_decoded() {
    for format in [
        ImageFormat::Png,
        ImageFormat::Jpeg,
        ImageFormat::Bmp,
        ImageFormat::Gif,
        ImageFormat::WebP,
    ] {
        let image = DecodedImage::decode(&encoded(RgbImage::new(4, 3), format)).expect("decoded");

        assert_eq!((image.width(), image.height()), (4, 3), "{format:?}");
    }
}

// PNG、JPEG、BMP、GIF、WebPのファイルに書かれた大きさは、デコードしなくても分かる。画像でないファイルからは分からない。
#[test]
fn stored_size_is_known_without_decoding() {
    for format in [
        ImageFormat::Png,
        ImageFormat::Jpeg,
        ImageFormat::Bmp,
        ImageFormat::Gif,
        ImageFormat::WebP,
    ] {
        let bytes = encoded(RgbImage::new(4, 3), format);

        assert_eq!(
            DecodedImage::stored_size(&bytes),
            Some((4, 3)),
            "{format:?}"
        );
    }
    assert_eq!(DecodedImage::stored_size(b"sample"), None);
}

// imageのクレートが読めても、置ける形式でないTIFFのファイルは、デコードされない。
#[test]
fn tiff_file_is_not_decoded() {
    let bytes = encoded(RgbImage::new(4, 3), ImageFormat::Tiff);

    assert!(DecodedImage::decode(&bytes).is_none());
}

fn gif_of_a_red_square() -> Vec<u8> {
    encoded(
        RgbImage::from_pixel(2, 2, image::Rgb([255, 0, 0])),
        ImageFormat::Gif,
    )
}

// 台紙の大きさが0のGIFは、絵が1つあっても、デコードされない。
#[test]
fn gif_whose_canvas_has_no_size_is_not_decoded() {
    let mut bytes = gif_of_a_red_square();
    bytes[6..10].copy_from_slice(&[0, 0, 0, 0]);

    assert!(DecodedImage::decode(&bytes).is_none());
}

// 台紙の幅だけ、または高さだけが0のGIFも、デコードされない。
#[test]
fn gif_whose_canvas_has_no_width_or_no_height_is_not_decoded() {
    for canvas in [[0, 0, 2, 0], [2, 0, 0, 0]] {
        let mut bytes = gif_of_a_red_square();
        bytes[6..10].copy_from_slice(&canvas);

        assert!(DecodedImage::decode(&bytes).is_none(), "{canvas:?}");
    }
}

// 1枚目の絵が台紙より小さいGIFは、台紙の大きさでデコードされる。絵は、その位置に置かれ、ほかは透明である。
#[test]
fn first_frame_smaller_than_the_canvas_is_placed_at_its_offset() {
    let mut bytes = gif_of_a_red_square();
    bytes[6..10].copy_from_slice(&[4, 0, 3, 0]);
    let descriptor = bytes
        .windows(9)
        .position(|window| window == [0x2c, 0, 0, 0, 0, 2, 0, 2, 0])
        .unwrap();
    bytes[descriptor + 1..descriptor + 5].copy_from_slice(&[1, 0, 1, 0]);

    let image = BackgroundImage::new(
        std::path::PathBuf::from("sample.gif"),
        DecodedImage::decode(&bytes).unwrap(),
    );

    assert_eq!((image.pixel_width(), image.pixel_height()), (4, 3));
    let pixel = |x: u32, y: u32| {
        let start = ((y * 4 + x) * 4) as usize;
        image.pixels()[start..start + 4].to_vec()
    };
    assert_eq!(pixel(1, 1), [255, 0, 0, 255]);
    assert_eq!(pixel(2, 2), [255, 0, 0, 255]);
    assert_eq!(pixel(0, 0)[3], 0);
    assert_eq!(pixel(3, 2)[3], 0);
}

// 「BM」で始まるだけのテキストの先頭は、BMPの先頭ではない。BMPの先頭なら、15バイト目と16バイト目が、情報の部分の大きさを持つ。
#[test]
fn text_that_starts_with_bm_is_not_the_head_of_a_bmp() {
    assert!(!DecodedImage::is_head_of_image(b"BMW sample text."));
}
