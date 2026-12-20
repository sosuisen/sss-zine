use std::path::PathBuf;

use sss_zine_document::{BackgroundImage, BackgroundPlacement, Frame, RgbColor, Sheet, SheetSize};
use sss_zine_render::Resources;

use super::support::{
    BLUE, Picture, RED, WHITE, assert_color, decoded, plain, plain_image, sheet_of,
};

// 台紙は、背景色で塗られる。
#[test]
fn sheet_is_filled_with_its_background_color() {
    let sheet = Sheet::new(
        SheetSize::new(100, 80).unwrap(),
        Vec::new(),
        RgbColor::new(10, 120, 230),
        None,
    );

    let mut picture = Picture::of_sheet(&sheet, 1.);

    for at in [(0, 0), (99, 0), (0, 79), (99, 79), (50, 40)] {
        assert_color(&mut picture, at, [10, 120, 230]);
    }
}

// オブジェクトは、重ね順に下から描かれる。あとのオブジェクトが、前のオブジェクトを隠す。
#[test]
fn later_object_is_drawn_over_the_earlier_objects() {
    let under = plain_image(1, Frame::whole(10, 10, 50, 50), RED);
    let over = plain_image(2, Frame::whole(40, 10, 50, 50), BLUE);

    let mut picture = Picture::of_sheet(&sheet_of(100, 80, vec![under, over]), 1.);

    assert_color(&mut picture, (20, 30), RED);
    assert_color(&mut picture, (50, 30), BLUE);
    assert_color(&mut picture, (80, 30), BLUE);
}

// 非表示のオブジェクトは、描かれない。
#[test]
fn hidden_object_is_not_drawn() {
    let shown = plain_image(1, Frame::whole(10, 10, 50, 50), RED);
    let mut hidden = plain_image(2, Frame::whole(40, 10, 50, 50), BLUE);
    hidden.set_visible(false);

    let mut picture = Picture::of_sheet(&sheet_of(100, 80, vec![shown, hidden]), 1.);

    assert_color(&mut picture, (50, 30), RED);
    assert_color(&mut picture, (80, 30), WHITE);
}

fn sheet_with_background(placement: BackgroundPlacement) -> Sheet {
    let mut background =
        BackgroundImage::new(PathBuf::from("sample.png"), decoded(&plain(20, 20, RED)));
    background.set_placement(placement);
    Sheet::new(
        SheetSize::new(100, 80).unwrap(),
        vec![plain_image(1, Frame::whole(45, 0, 10, 80), BLUE)],
        RgbColor::WHITE,
        Some(background),
    )
}

// 原寸の背景画像は、台紙の中央に、画素の大きさで描かれる。そのまわりは、背景色である。
#[test]
fn background_image_at_its_pixel_size_is_drawn_at_the_center_of_the_sheet() {
    let mut picture = Picture::of_sheet(&sheet_with_background(BackgroundPlacement::Actual), 1.);

    assert_color(&mut picture, (42, 40), RED);
    assert_color(&mut picture, (58, 32), RED);
    assert_color(&mut picture, (58, 48), RED);
    assert_color(&mut picture, (37, 40), WHITE);
    assert_color(&mut picture, (63, 40), WHITE);
    assert_color(&mut picture, (42, 27), WHITE);
    assert_color(&mut picture, (42, 53), WHITE);
}

// 台紙に合わせた背景画像は、縦横比を保って、台紙に収まるいちばん大きい大きさで、中央に描かれる。
#[test]
fn fitted_background_image_is_drawn_as_large_as_the_sheet_holds() {
    let mut picture = Picture::of_sheet(&sheet_with_background(BackgroundPlacement::Fit), 1.);

    assert_color(&mut picture, (12, 2), RED);
    assert_color(&mut picture, (88, 77), RED);
    assert_color(&mut picture, (7, 40), WHITE);
    assert_color(&mut picture, (93, 40), WHITE);
}

// 背景画像は、オブジェクトの下に描かれる。
#[test]
fn objects_are_drawn_over_the_background_image() {
    let mut picture = Picture::of_sheet(&sheet_with_background(BackgroundPlacement::Actual), 1.);

    assert_color(&mut picture, (50, 40), BLUE);
    assert_color(&mut picture, (50, 5), BLUE);
}

// 倍率を渡すと、台紙は、背景画像もオブジェクトも、その倍率で描かれる。
#[test]
fn sheet_is_drawn_at_the_given_scale() {
    let mut picture = Picture::of_sheet(&sheet_with_background(BackgroundPlacement::Actual), 0.5);

    assert_color(&mut picture, (21, 20), RED);
    assert_color(&mut picture, (25, 20), BLUE);
    assert_color(&mut picture, (25, 2), BLUE);
    assert_color(&mut picture, (17, 20), WHITE);
    assert_color(&mut picture, (33, 20), WHITE);
    assert_color(&mut picture, (21, 12), WHITE);
    assert_color(&mut picture, (21, 28), WHITE);
}

// 倍率を渡すと、台紙の背景色は、その倍率の大きさに塗られる。その外には、塗られない。
#[test]
fn background_color_is_filled_at_the_given_scale() {
    let sheet = sheet_of(50, 40, Vec::new());
    let mut picture = Picture::new(140, 120);
    picture
        .canvas()
        .clear(skia_safe::Color::from_rgb(0, 0, 255));

    picture.draw_sheet(&sheet, 2., &Resources::with_system_fonts());

    assert_color(&mut picture, (95, 75), WHITE);
    assert_color(&mut picture, (105, 40), BLUE);
    assert_color(&mut picture, (50, 85), BLUE);
}

// 台紙からはみ出したオブジェクトは、台紙の外には描かれない。
#[test]
fn nothing_is_drawn_outside_the_sheet() {
    let sheet = sheet_of(
        100,
        80,
        vec![plain_image(1, Frame::whole(50, 40, 100, 100), RED)],
    );
    let mut picture = Picture::new(140, 120);
    picture
        .canvas()
        .clear(skia_safe::Color::from_rgb(0, 0, 255));

    picture.draw_sheet(&sheet, 1., &Resources::with_system_fonts());

    assert_color(&mut picture, (90, 70), RED);
    assert_color(&mut picture, (20, 20), WHITE);
    assert_color(&mut picture, (110, 70), BLUE);
    assert_color(&mut picture, (90, 90), BLUE);
}
