use image::{ImageFormat, Rgb, RgbImage};
use std::path::PathBuf;

use sss_zine_document::{BackgroundImage, DecodedImage};

use super::support::encoded;

const RED: Rgb<u8> = Rgb([255, 0, 0]);
const BLUE: Rgb<u8> = Rgb([0, 0, 255]);

fn red_left_blue_right() -> RgbImage {
    RgbImage::from_fn(16, 8, |x, _| if x < 8 { RED } else { BLUE })
}

fn exif_with_orientation(orientation: u16) -> Vec<u8> {
    let mut tiff = b"MM\x00\x2a\x00\x00\x00\x08\x00\x01\x01\x12\x00\x03\x00\x00\x00\x01".to_vec();
    tiff.extend_from_slice(&orientation.to_be_bytes());
    tiff.extend_from_slice(&[0, 0, 0, 0, 0, 0]);
    tiff
}

fn jpeg_with_orientation(orientation: u16) -> Vec<u8> {
    let jpeg = encoded(red_left_blue_right(), ImageFormat::Jpeg);
    let mut payload = b"Exif\x00\x00".to_vec();
    payload.extend(exif_with_orientation(orientation));
    let length = u16::try_from(payload.len() + 2).unwrap();
    let mut bytes = jpeg[..2].to_vec();
    bytes.extend_from_slice(&[0xff, 0xe1]);
    bytes.extend_from_slice(&length.to_be_bytes());
    bytes.extend(payload);
    bytes.extend_from_slice(&jpeg[2..]);
    bytes
}

fn is_near(pixel: &[u8], color: Rgb<u8>) -> bool {
    pixel[..3]
        .iter()
        .zip(color.0)
        .all(|(channel, expected)| channel.abs_diff(expected) < 64)
}

fn pixel(image: &BackgroundImage, x: u32, y: u32) -> &[u8] {
    let start = ((y * image.pixel_width() + x) * 4) as usize;
    &image.pixels()[start..start + 4]
}

fn decoded(bytes: &[u8]) -> BackgroundImage {
    BackgroundImage::new(
        PathBuf::from("sample"),
        DecodedImage::decode(bytes).unwrap(),
    )
}

// EXIFの向きが「時計回りに90度回す」（6）のJPEGは、回してデコードされる。幅と高さは入れ替わり、左にあった赤は上に来る。
#[test]
fn jpeg_turned_by_its_exif_orientation_is_decoded_upright() {
    let image = decoded(&jpeg_with_orientation(6));

    assert_eq!((image.pixel_width(), image.pixel_height()), (8, 16));
    assert!(is_near(pixel(&image, 4, 2), RED));
    assert!(is_near(pixel(&image, 4, 13), BLUE));
}
