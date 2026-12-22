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

fn crc32(bytes: &[u8]) -> u32 {
    let mut crc = 0xffff_ffff_u32;
    for byte in bytes {
        crc ^= u32::from(*byte);
        for _ in 0..8 {
            crc = if crc & 1 == 1 {
                (crc >> 1) ^ 0xedb8_8320
            } else {
                crc >> 1
            };
        }
    }
    !crc
}

fn png_with_orientation(orientation: u16) -> Vec<u8> {
    let png = encoded(red_left_blue_right(), ImageFormat::Png);
    let exif = exif_with_orientation(orientation);
    let mut chunk = u32::try_from(exif.len()).unwrap().to_be_bytes().to_vec();
    let mut body = b"eXIf".to_vec();
    body.extend(&exif);
    chunk.extend(&body);
    chunk.extend_from_slice(&crc32(&body).to_be_bytes());
    let after_header = 8 + 25;
    let mut bytes = png[..after_header].to_vec();
    bytes.extend(chunk);
    bytes.extend_from_slice(&png[after_header..]);
    bytes
}

fn riff_chunk(name: &[u8; 4], data: &[u8]) -> Vec<u8> {
    let mut bytes = name.to_vec();
    bytes.extend_from_slice(&u32::try_from(data.len()).unwrap().to_le_bytes());
    bytes.extend_from_slice(data);
    if data.len() % 2 == 1 {
        bytes.push(0);
    }
    bytes
}

fn webp_with_orientation(orientation: u16) -> Vec<u8> {
    let webp = encoded(red_left_blue_right(), ImageFormat::WebP);
    let [w0, w1, w2, _] = 15_u32.to_le_bytes();
    let [h0, h1, h2, _] = 7_u32.to_le_bytes();
    let mut body = b"WEBP".to_vec();
    body.extend(riff_chunk(
        b"VP8X",
        &[0x08, 0, 0, 0, w0, w1, w2, h0, h1, h2],
    ));
    body.extend_from_slice(&webp[12..]);
    body.extend(riff_chunk(b"EXIF", &exif_with_orientation(orientation)));
    riff_chunk(b"RIFF", &body)
}

// EXIFの向きは、PNGとWebPのファイルでも当てられる。向きが6のファイルは、幅と高さが入れ替わり、左にあった赤は上に来る。
#[test]
fn png_and_webp_turned_by_their_exif_orientation_are_decoded_upright() {
    for (name, bytes) in [
        ("png", png_with_orientation(6)),
        ("webp", webp_with_orientation(6)),
    ] {
        let image = decoded(&bytes);

        assert_eq!(
            (image.pixel_width(), image.pixel_height()),
            (8, 16),
            "{name}"
        );
        assert!(is_near(pixel(&image, 4, 2), RED), "{name}");
        assert!(is_near(pixel(&image, 4, 13), BLUE), "{name}");
    }
}

// EXIFの向きが「180度回す」（3）のJPEGは、幅と高さはそのままで、左にあった赤は右に来る。
#[test]
fn jpeg_turned_upside_down_by_its_exif_orientation_is_decoded_upright() {
    let image = decoded(&jpeg_with_orientation(3));

    assert_eq!((image.pixel_width(), image.pixel_height()), (16, 8));
    assert!(is_near(pixel(&image, 13, 4), RED));
    assert!(is_near(pixel(&image, 2, 4), BLUE));
}

// EXIFの向きが「そのまま」（1）のJPEGと、向きのないJPEGは、そのままデコードされる。
#[test]
fn jpeg_without_a_turn_is_decoded_as_it_is() {
    for bytes in [
        jpeg_with_orientation(1),
        encoded(red_left_blue_right(), ImageFormat::Jpeg),
    ] {
        let image = decoded(&bytes);

        assert_eq!((image.pixel_width(), image.pixel_height()), (16, 8));
        assert!(is_near(pixel(&image, 2, 4), RED));
        assert!(is_near(pixel(&image, 13, 4), BLUE));
    }
}

// WebPのEXIFの塊が、ファイルの終わりより先まで続くと書いてあって読めなくても、絵が読めれば、向きを当てずにデコードされる。
#[test]
fn webp_with_a_broken_exif_is_decoded_as_it_is() {
    let mut bytes = webp_with_orientation(6);
    let exif = bytes.len() - 26;
    bytes[exif - 4..exif].copy_from_slice(&100_u32.to_le_bytes());
    let riff = u32::try_from(bytes.len() - 8).unwrap();
    bytes[4..8].copy_from_slice(&riff.to_le_bytes());

    let image = decoded(&bytes);

    assert_eq!((image.pixel_width(), image.pixel_height()), (16, 8));
}
