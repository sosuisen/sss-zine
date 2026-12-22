use std::path::PathBuf;

use image::{
    Delay, Frame, ImageFormat, RgbImage, Rgba, RgbaImage,
    codecs::{gif::GifEncoder, webp::WebPEncoder},
};
use sss_zine_core::{Event, Model};

use super::{
    images::{ImageFile, drop_at, file, images_of, model_with_sheet},
    saving::save_to,
    support::encoded,
};

const RED: Rgba<u8> = Rgba([255, 0, 0, 255]);
const BLUE: Rgba<u8> = Rgba([0, 0, 255, 255]);

fn animated_gif(width: u32, height: u32) -> Vec<u8> {
    let mut bytes = Vec::new();
    {
        let mut encoder = GifEncoder::new(&mut bytes);
        let frames = [RED, BLUE].map(|color| {
            Frame::from_parts(
                RgbaImage::from_pixel(width, height, color),
                0,
                0,
                Delay::from_numer_denom_ms(100, 1),
            )
        });
        encoder.encode_frames(frames).unwrap();
    }
    bytes
}

fn chunk(name: &[u8; 4], data: &[u8]) -> Vec<u8> {
    let mut bytes = name.to_vec();
    bytes.extend_from_slice(&u32::try_from(data.len()).unwrap().to_le_bytes());
    bytes.extend_from_slice(data);
    if data.len() % 2 == 1 {
        bytes.push(0);
    }
    bytes
}

fn u24(value: u32) -> [u8; 3] {
    let [a, b, c, _] = value.to_le_bytes();
    [a, b, c]
}

fn lossless_webp_chunk(width: u32, height: u32, color: Rgba<u8>) -> Vec<u8> {
    let image = RgbaImage::from_pixel(width, height, color);
    let mut bytes = Vec::new();
    WebPEncoder::new_lossless(&mut bytes)
        .encode(
            image.as_raw(),
            width,
            height,
            image::ExtendedColorType::Rgba8,
        )
        .unwrap();
    bytes[12..].to_vec()
}

fn animated_webp(width: u32, height: u32) -> Vec<u8> {
    let mut vp8x = vec![0x02 | 0x10, 0, 0, 0];
    vp8x.extend_from_slice(&u24(width - 1));
    vp8x.extend_from_slice(&u24(height - 1));
    let mut body = b"WEBP".to_vec();
    body.extend(chunk(b"VP8X", &vp8x));
    body.extend(chunk(b"ANIM", &[0, 0, 0, 0, 0, 0]));
    for color in [RED, BLUE] {
        let mut frame = Vec::new();
        frame.extend_from_slice(&u24(0));
        frame.extend_from_slice(&u24(0));
        frame.extend_from_slice(&u24(width - 1));
        frame.extend_from_slice(&u24(height - 1));
        frame.extend_from_slice(&u24(100));
        frame.push(0);
        frame.extend(lossless_webp_chunk(width, height, color));
        body.extend(chunk(b"ANMF", &frame));
    }
    chunk(b"RIFF", &body)
}

fn all_of(pixels: &[u8], color: Rgba<u8>) -> bool {
    pixels.chunks(4).all(|pixel| pixel == color.0)
}

fn dropped(file: &ImageFile) -> Model {
    let mut model = model_with_sheet();
    drop_at(&mut model, file, 500., 400.);
    model
}

// 動くGIFを置くと、1枚目の絵だけが、止め絵として置かれる。
#[test]
fn animated_gif_is_placed_as_its_first_frame() {
    let model = dropped(&file("sample.gif", &animated_gif(4, 3)));

    let images = images_of(&model);
    assert_eq!((images[0].width(), images[0].height()), (4., 3.));
    assert!(all_of(images[0].pixels(), RED));
}

// 動くWebPを置くと、1枚目の絵だけが、止め絵として置かれる。
#[test]
fn animated_webp_is_placed_as_its_first_frame() {
    let model = dropped(&file("sample.webp", &animated_webp(4, 3)));

    let images = images_of(&model);
    assert_eq!((images[0].width(), images[0].height()), (4., 3.));
    assert!(all_of(images[0].pixels(), RED));
}

// BMP、GIF、WebPから置いた画像は、保存して開き直しても、同じ大きさと画素を持つ。
#[test]
fn bmp_gif_and_webp_images_are_saved_and_opened_with_their_pixels() {
    for format in [ImageFormat::Bmp, ImageFormat::Gif, ImageFormat::WebP] {
        let picture = RgbImage::from_fn(4, 3, |x, y| image::Rgb([x as u8 * 60, y as u8 * 80, 0]));
        let mut model = dropped(&file("sample.dat", &encoded(picture, format)));
        let before = images_of(&model)[0].pixels().clone();
        let (path, bytes) = save_to(&mut model, "sample.zine");

        let mut opened = Model::new(None);
        opened.handle(Event::SaveFileRead {
            path,
            bytes: Some(bytes),
        });

        let images = images_of(&opened);
        assert_eq!(
            (images[0].width(), images[0].height()),
            (4., 3.),
            "{format:?}"
        );
        assert_eq!(images[0].pixels(), &before, "{format:?}");
    }
}

// 台紙の行にドロップしたBMP、GIF、WebPのファイルは、置き方の選びを待つ背景画像になる。
#[test]
fn bmp_gif_and_webp_files_dropped_on_the_sheet_row_wait_as_background_images() {
    for format in [ImageFormat::Bmp, ImageFormat::Gif, ImageFormat::WebP] {
        let mut model = model_with_sheet();
        let bytes = encoded(RgbImage::new(30, 20), format);
        model.handle(Event::BackgroundImageDropped(vec![PathBuf::from(
            "sample.dat",
        )]));
        model.handle(Event::BackgroundImageHeadRead {
            path: PathBuf::from("sample.dat"),
            bytes: Some(bytes[..16].to_vec()),
        });

        model.handle(Event::BackgroundImageRead {
            path: PathBuf::from("sample.dat"),
            bytes: Some(bytes),
        });

        let image = model.pending_background_image().expect("an image waits");
        assert_eq!(
            (image.pixel_width(), image.pixel_height()),
            (30, 20),
            "{format:?}"
        );
    }
}

// 「選択」で選んだBMP、GIF、WebPのファイルも、置き方の選びを待つ背景画像になる。失敗は残らない。
#[test]
fn chosen_bmp_gif_and_webp_files_wait_as_background_images() {
    for format in [ImageFormat::Bmp, ImageFormat::Gif, ImageFormat::WebP] {
        let mut model = model_with_sheet();
        model.handle(Event::BackgroundImagePressed);
        model.handle(Event::BackgroundImagePathChosen(PathBuf::from(
            "sample.dat",
        )));

        model.handle(Event::BackgroundImageRead {
            path: PathBuf::from("sample.dat"),
            bytes: Some(encoded(RgbImage::new(30, 20), format)),
        });

        assert!(model.pending_background_image().is_some(), "{format:?}");
        assert!(!model.has_background_image_failed(), "{format:?}");
    }
}

// 「選択」で選んだファイルが、imageのクレートは読めても置ける形式でないTIFFのときは、背景画像を待たず、失敗が残る。
#[test]
fn chosen_tiff_file_is_refused_as_a_background_image() {
    let mut model = model_with_sheet();
    model.handle(Event::BackgroundImagePressed);
    model.handle(Event::BackgroundImagePathChosen(PathBuf::from(
        "sample.png",
    )));

    model.handle(Event::BackgroundImageRead {
        path: PathBuf::from("sample.png"),
        bytes: Some(encoded(RgbImage::new(30, 20), ImageFormat::Tiff)),
    });

    assert!(model.pending_background_image().is_none());
    assert!(model.has_background_image_failed());
}

pub(super) fn jpeg_turned_clockwise(width: u32, height: u32) -> Vec<u8> {
    let jpeg = encoded(RgbImage::new(width, height), ImageFormat::Jpeg);
    let mut payload = b"Exif\x00\x00MM\x00\x2a\x00\x00\x00\x08\x00\x01\x01\x12\x00\x03".to_vec();
    payload.extend_from_slice(&[0, 0, 0, 1, 0, 6, 0, 0, 0, 0, 0, 0]);
    let length = u16::try_from(payload.len() + 2).unwrap();
    let mut bytes = jpeg[..2].to_vec();
    bytes.extend_from_slice(&[0xff, 0xe1]);
    bytes.extend_from_slice(&length.to_be_bytes());
    bytes.extend(payload);
    bytes.extend_from_slice(&jpeg[2..]);
    bytes
}

// EXIFの向きが「時計回りに90度回す」のJPEGを置くと、回した画像が追加され、幅と高さも回した後の値になる。
#[test]
fn dropped_jpeg_is_added_turned_by_its_exif_orientation() {
    let model = dropped(&file("sample.jpg", &jpeg_turned_clockwise(64, 48)));

    let images = images_of(&model);
    assert_eq!((images[0].width(), images[0].height()), (48., 64.));
}
