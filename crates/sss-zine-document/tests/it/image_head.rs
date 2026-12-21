use image::{ImageFormat, RgbImage};
use sss_zine_document::DecodedImage;

use super::support::encoded;

// PNGとJPEGのファイルの先頭は、画像の先頭である。先頭の16バイトで確かめる。
#[test]
fn heads_of_png_and_jpeg_files_are_heads_of_images() {
    for format in [ImageFormat::Png, ImageFormat::Jpeg] {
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
