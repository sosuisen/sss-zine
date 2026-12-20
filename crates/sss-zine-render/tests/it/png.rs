use std::{collections::BTreeSet, error::Error};

use image::RgbaImage;
use sss_zine_document::{
    Frame, Object, ReadZineError, RgbColor, Sheet, SheetSize, WritingMode, write_zine,
};
use sss_zine_render::{MAX_PNG_SIDE, RenderError, Rendered, render_png};

use super::support::{
    GREEN, RED, WHITE, drawing_object, is_dark, is_near, plain_image, sheet_of, text_object,
};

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
    assert_eq!(rendered.png().to_vec(), rendered.into_png());
}

// 倍率2では、PNGは台紙の2倍の大きさになり、オブジェクトも2倍の位置と大きさに描かれる。
#[test]
fn png_at_scale_2_is_twice_as_large_as_the_sheet() {
    let rendered = rendered(&sky_sheet_with_a_red_square(), 2.).unwrap();

    assert_eq!((rendered.width(), rendered.height()), (200, 160));
    let picture = decoded(&rendered);
    assert_eq!(picture.dimensions(), (200, 160));
    for at in [(22, 22), (118, 118)] {
        assert_pixel(&picture, at, RED);
    }
    for at in [(17, 70), (123, 70), (70, 123), (199, 159)] {
        assert_pixel(&picture, at, SKY);
    }
}

// 端数の出る倍率では、PNGの幅と高さは、台紙の大きさに倍率を掛けて四捨五入した値になる。
#[test]
fn png_size_at_a_fractional_scale_is_rounded_to_the_nearest_pixel() {
    let rendered = rendered(&sheet_of(101, 82, Vec::new()), 0.3).unwrap();

    assert_eq!((rendered.width(), rendered.height()), (30, 25));
    assert_eq!(decoded(&rendered).dimensions(), (30, 25));
}

// 四捨五入すると0pxになる倍率では、PNGの辺は1pxになる。
#[test]
fn png_side_is_at_least_1_pixel() {
    let rendered = rendered(&sheet_of(100, 80, Vec::new()), 0.001).unwrap();

    assert_eq!((rendered.width(), rendered.height()), (1, 1));
    assert_eq!(decoded(&rendered).dimensions(), (1, 1));
}

// 非表示のオブジェクトは、PNGに描かれない。
#[test]
fn hidden_object_is_not_in_the_png() {
    let mut hidden = plain_image(1, Frame::whole(10, 10, 50, 50), RED);
    hidden.set_visible(false);

    let rendered = rendered(&sheet_of(100, 80, vec![hidden]), 1.).unwrap();

    assert_pixel(&decoded(&rendered), (35, 35), WHITE);
}

// 描画オブジェクトは、ファイルに保存したSVGで描かれる。描画関数のプラグインは、要らない。
#[test]
fn drawing_object_is_drawn_from_the_svg_in_the_file() {
    let drawing = drawing_object(
        1,
        Frame::whole(20, 10, 40, 30),
        r#"<svg xmlns="http://www.w3.org/2000/svg" width="20" height="20" viewBox="0 0 20 20"><rect width="20" height="20" fill="green"/></svg>"#,
    );

    let rendered = rendered(&sheet_of(100, 80, vec![drawing]), 1.).unwrap();

    let picture = decoded(&rendered);
    for at in [(22, 12), (57, 37), (40, 25)] {
        assert_pixel(&picture, at, GREEN);
    }
    for at in [(17, 25), (63, 25), (40, 43)] {
        assert_pixel(&picture, at, WHITE);
    }
}

fn text_with_font(id: u64, family: Option<&str>) -> Object {
    let mut text = text_object(
        id,
        Frame::whole(10, 10, 80, 30),
        20,
        WritingMode::HorizontalTb,
        "あ",
    );
    text.set_font_family(family.map(str::to_owned));
    Object::Text(text)
}

// 機械にないフォントの名前は、名前の順に、1つずつ知らされる。そのフォントの文字は、既定のフォントで描かれる。
#[test]
fn fonts_that_the_machine_does_not_have_are_reported_once_each_in_sorted_order() {
    let sheet = sheet_of(
        100,
        80,
        vec![
            text_with_font(1, Some("No Such Font 4d1f B")),
            text_with_font(2, Some("No Such Font 4d1f A")),
            text_with_font(3, Some("No Such Font 4d1f B")),
            text_with_font(4, None),
        ],
    );

    let with_missing_fonts = rendered(&sheet, 1.).unwrap();

    assert_eq!(
        with_missing_fonts.missing_fonts(),
        ["No Such Font 4d1f A", "No Such Font 4d1f B"]
    );
    let with_default_font = rendered(
        &sheet_of(
            100,
            80,
            (1..=4).map(|id| text_with_font(id, None)).collect(),
        ),
        1.,
    )
    .unwrap();
    assert_eq!(with_missing_fonts.png(), with_default_font.png());
}

// フォントを選んでいない文字だけの台紙では、ないフォントは知らされない。
#[test]
fn text_without_a_font_family_reports_no_missing_font() {
    let rendered = rendered(&sheet_of(100, 80, vec![text_with_font(1, None)]), 1.).unwrap();

    assert_eq!(rendered.missing_fonts(), [""; 0]);
    assert!(
        decoded(&rendered)
            .pixels()
            .any(|pixel| is_dark([pixel.0[0], pixel.0[1], pixel.0[2]]))
    );
}

// ないファイルを渡すと、読めなかったというエラーになる。
#[test]
fn missing_file_is_a_read_error() {
    let folder = tempfile::tempdir().unwrap();

    let error = render_png(&folder.path().join("sample.zine"), 1.).unwrap_err();

    assert!(matches!(error, RenderError::Read(_)), "{error:?}");
}

// .zineのファイルでないものを渡すと、ドキュメントのクレートのエラーを持つエラーになる。
#[test]
fn file_that_is_not_a_zine_is_an_invalid_zine_error() {
    let folder = tempfile::tempdir().unwrap();
    let file = folder.path().join("sample.zine");
    std::fs::write(&file, "sample").unwrap();

    let error = render_png(&file, 1.).unwrap_err();

    assert!(
        matches!(error, RenderError::InvalidZine(ReadZineError::Invalid)),
        "{error:?}"
    );
}

// 倍率が0、負の数、数でない値、無限大のときは、倍率のエラーになる。
#[test]
fn scale_that_is_not_a_finite_number_above_0_is_an_error() {
    for scale in [0., -0., -1., f32::NAN, f32::INFINITY, f32::NEG_INFINITY] {
        let error = rendered(&sheet_of(100, 80, Vec::new()), scale).unwrap_err();

        assert!(
            matches!(error, RenderError::InvalidScale),
            "{scale}: {error:?}"
        );
    }
}

// PNGの幅か高さが上限を超える倍率は、大きすぎるというエラーになる。上限は、台紙の辺の上限と同じである。
#[test]
fn png_with_a_side_above_the_limit_is_an_error() {
    assert_eq!(MAX_PNG_SIDE, SheetSize::MAX_SIDE);
    let above = (MAX_PNG_SIDE + 1) as f32 / MAX_PNG_SIDE as f32;
    for (width, height) in [(MAX_PNG_SIDE, 1), (1, MAX_PNG_SIDE)] {
        let sheet = sheet_of(width, height, Vec::new());

        let at_the_limit = rendered(&sheet, 1.).unwrap();
        let error = rendered(&sheet, above).unwrap_err();

        assert_eq!(
            (at_the_limit.width(), at_the_limit.height()),
            (width, height)
        );
        assert!(matches!(error, RenderError::PngTooLarge), "{error:?}");
    }
    let error = rendered(&sheet_of(100, 80, Vec::new()), f32::MAX).unwrap_err();
    assert!(matches!(error, RenderError::PngTooLarge), "{error:?}");
}

// どのエラーにも、ほかと違う文がある。読めなかったエラーは、元の入出力のエラーを原因として持つ。
#[test]
fn each_error_has_its_own_message_and_a_read_error_has_the_io_error_as_its_source() {
    let folder = tempfile::tempdir().unwrap();
    let read = render_png(&folder.path().join("sample.zine"), 1.).unwrap_err();
    let errors: [Box<dyn Error>; 7] = [
        Box::new(read),
        Box::new(RenderError::InvalidZine(ReadZineError::Invalid)),
        Box::new(RenderError::InvalidZine(ReadZineError::NewerVersion)),
        Box::new(RenderError::InvalidZine(ReadZineError::TooLarge)),
        Box::new(RenderError::InvalidScale),
        Box::new(RenderError::PngTooLarge),
        Box::new(RenderError::DrawingFailed),
    ];

    let messages: BTreeSet<String> = errors.iter().map(ToString::to_string).collect();

    assert_eq!(messages.len(), errors.len());
    assert!(messages.iter().all(|message| message.len() > 10));
    assert!(errors[0].source().unwrap().is::<std::io::Error>());
    assert!(errors[1..].iter().all(|error| error.source().is_none()));
}

// フォルダーを渡すと、読めなかったというエラーになる。
#[test]
fn folder_is_a_read_error() {
    let folder = tempfile::tempdir().unwrap();

    let error = render_png(folder.path(), 1.).unwrap_err();

    assert!(matches!(error, RenderError::Read(_)), "{error:?}");
}

// デバッグの表示は、PNGの幅と高さ、バイト数、ないフォントの名前を示す。PNGのバイト列は、並べない。
#[test]
fn debug_text_shows_the_sizes_and_the_missing_fonts_but_not_the_bytes_of_the_png() {
    let sheet = sheet_of(
        100,
        80,
        vec![text_with_font(1, Some("No Such Font 4d1f A"))],
    );
    let rendered = rendered(&sheet, 1.).unwrap();

    let text = format!("{rendered:?}");

    assert_eq!(
        text,
        format!(
            "Rendered {{ png: {} bytes, width: 100, height: 80, missing_fonts: [\"No Such Font 4d1f A\"] }}",
            rendered.png().len()
        )
    );
}

// 四捨五入して上限ちょうどになる辺は通り、上限を1px超える辺は、大きすぎるというエラーになる。
#[test]
fn side_that_rounds_to_the_limit_passes_and_one_that_rounds_above_it_is_an_error() {
    let sheet = sheet_of(MAX_PNG_SIDE, 1, Vec::new());
    let scale_to = |side: f32| side / MAX_PNG_SIDE as f32;

    let at_the_limit = rendered(&sheet, scale_to(MAX_PNG_SIDE as f32 + 0.4)).unwrap();
    let error = rendered(&sheet, scale_to(MAX_PNG_SIDE as f32 + 0.6)).unwrap_err();

    assert_eq!(at_the_limit.width(), MAX_PNG_SIDE);
    assert!(matches!(error, RenderError::PngTooLarge), "{error:?}");
}

fn heavy_drawing_with_an_edge_in_the_middle() -> Object {
    let rects: String = (0..600)
        .map(|index| format!(r#"<rect x="{}" width="1" height="80"/>"#, index % 10))
        .collect();
    drawing_object(
        1,
        Frame::whole(0, 0, 100, 80),
        &format!(
            r#"<svg xmlns="http://www.w3.org/2000/svg" width="100" height="80" viewBox="0 0 100 80">{rects}<rect width="50" height="80"/></svg>"#
        ),
    )
}

fn blurred_pixels_in_the_middle_row(rendered: &Rendered) -> usize {
    let picture = decoded(rendered);
    (0..picture.width())
        .map(|x| picture.get_pixel(x, picture.height() / 2).0)
        .filter(|[red, green, blue, _]| {
            let color = [*red, *green, *blue];
            !is_near(color, [0, 0, 0]) && !is_near(color, WHITE)
        })
        .count()
}

// 図形の多い重い描画オブジェクトも、倍率を上げたPNGで、縁がぼやけない。
#[test]
fn heavy_drawing_object_is_as_sharp_in_a_png_at_scale_3_as_at_scale_1() {
    let sheet = sheet_of(100, 80, vec![heavy_drawing_with_an_edge_in_the_middle()]);

    let at_scale_1 = rendered(&sheet, 1.).unwrap();
    let at_scale_3 = rendered(&sheet, 3.).unwrap();

    assert_eq!(blurred_pixels_in_the_middle_row(&at_scale_1), 0);
    assert_eq!(blurred_pixels_in_the_middle_row(&at_scale_3), 0);
    let picture = decoded(&at_scale_3);
    assert_pixel(&picture, (149, 120), [0, 0, 0]);
    assert_pixel(&picture, (150, 120), WHITE);
}
