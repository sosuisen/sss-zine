use image::RgbaImage;
use sss_zine_document::{Frame, RgbColor, Sheet, SheetSize, write_zine};
use sss_zine_render::{RenderError, Rendered, render_png};

use super::support::{RED, is_near, plain_image};

const SKY: [u8; 3] = [10, 120, 230];

fn rendered(sheet: &Sheet, scale: f32) -> Result<Rendered, RenderError> {
    let folder = tempfile::tempdir().unwrap();
    let file = folder.path().join("sample.zine");
    std::fs::write(&file, write_zine(sheet, None)).unwrap();
    render_png(&file, scale)
}

fn decoded(rendered: &Rendered) -> RgbaImage {
    image::load_from_memory(rendered.png()).unwrap().to_rgba8()
}

fn assert_pixel(picture: &RgbaImage, (x, y): (u32, u32), expected: [u8; 3]) {
    let [red, green, blue, alpha] = picture.get_pixel(x, y).0;
    assert!(
        is_near([red, green, blue], expected) && alpha == 255,
        "at ({x}, {y}): {:?}, expected {expected:?}",
        [red, green, blue, alpha]
    );
}

fn sky_sheet_with_a_red_square() -> Sheet {
    Sheet::new(
        SheetSize::new(100, 80).unwrap(),
        vec![plain_image(1, Frame::whole(10, 10, 50, 50), RED)],
        RgbColor::new(SKY[0], SKY[1], SKY[2]),
        None,
    )
}

// 倍率1では、PNGは台紙と同じ大きさになり、背景色とオブジェクトが、台紙と同じ位置に描かれる。
#[test]
fn png_at_scale_1_has_the_size_of_the_sheet_and_shows_its_background_and_objects() {
    let rendered = rendered(&sky_sheet_with_a_red_square(), 1.).unwrap();

    assert_eq!((rendered.width(), rendered.height()), (100, 80));
    let picture = decoded(&rendered);
    assert_eq!(picture.dimensions(), (100, 80));
    for at in [(12, 12), (58, 58), (35, 35)] {
        assert_pixel(&picture, at, RED);
    }
    for at in [(0, 0), (99, 79), (5, 35), (65, 35), (35, 65)] {
        assert_pixel(&picture, at, SKY);
    }
}
