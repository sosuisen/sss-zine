use sss_zine_document::Frame;
use sss_zine_render::Resources;

use super::support::{
    BLUE, Picture, RED, WHITE, assert_color, halves, image_object, plain_image, sheet_of,
};

// 画像は、枠の位置と大きさに描かれる。枠の外には、描かれない。
#[test]
fn image_is_drawn_in_its_frame() {
    let image = plain_image(1, Frame::whole(20, 10, 40, 30), RED);

    let mut picture = Picture::of_object(&image, 1.);

    assert_color(&mut picture, (40, 25), RED);
    assert_color(&mut picture, (22, 12), RED);
    assert_color(&mut picture, (57, 37), RED);
    assert_color(&mut picture, (17, 25), WHITE);
    assert_color(&mut picture, (63, 25), WHITE);
    assert_color(&mut picture, (40, 7), WHITE);
    assert_color(&mut picture, (40, 43), WHITE);
}

// 画像の画素は、枠の幅と高さに合わせて、縦横比を保たずに引き伸ばされる。
#[test]
fn pixels_of_an_image_are_stretched_to_the_frame() {
    let image = image_object(1, Frame::whole(10, 10, 160, 20), &halves(RED, BLUE));

    let mut picture = Picture::of_object(&image, 1.);

    assert_color(&mut picture, (50, 20), RED);
    assert_color(&mut picture, (130, 20), BLUE);
    assert_color(&mut picture, (50, 28), RED);
    assert_color(&mut picture, (50, 33), WHITE);
}

// 倍率を渡すと、画像は、位置も大きさも、その倍率で描かれる。
#[test]
fn image_is_drawn_at_the_given_scale() {
    let image = plain_image(1, Frame::whole(20, 10, 40, 30), RED);

    let mut picture = Picture::of_object(&image, 2.);

    assert_color(&mut picture, (44, 24), RED);
    assert_color(&mut picture, (116, 76), RED);
    assert_color(&mut picture, (36, 50), WHITE);
    assert_color(&mut picture, (124, 50), WHITE);
    assert_color(&mut picture, (80, 84), WHITE);
}

// 同じ画素を持つ画像を、同じリソースで何度描いても、同じ絵になる。
#[test]
fn image_drawn_again_with_the_same_resources_looks_the_same() {
    let image = plain_image(1, Frame::whole(20, 10, 40, 30), RED);
    let sheet = sheet_of(100, 80, vec![image]);
    let resources = Resources::with_system_fonts();
    let mut picture = Picture::new(100, 80);

    picture.draw_sheet(&sheet, 1., &resources);
    picture.draw_sheet(&sheet, 1., &resources);

    assert_color(&mut picture, (40, 25), RED);
    assert_color(&mut picture, (70, 25), WHITE);
}
