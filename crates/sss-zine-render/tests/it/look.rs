use sss_zine_document::{BlendMode, Frame, Object, Opacity, Rotation, WritingMode};

use super::support::{
    BLUE, Picture, RED, WHITE, assert_color, halves, image_object, plain, plain_image, sheet_of,
    text_object,
};

fn two_colors() -> Object {
    image_object(1, Frame::whole(60, 80, 80, 40), &halves(RED, BLUE))
}

// 不透明度が50%の画像は、下の色と半分ずつ混ざる。
#[test]
fn image_with_an_opacity_of_50_percent_is_mixed_half_with_what_is_under_it() {
    let mut image = plain_image(1, Frame::whole(20, 10, 40, 30), RED);
    image.set_opacity(Opacity::new(50).unwrap());

    let mut picture = Picture::of_object(&image, 1.);

    assert_color(&mut picture, (40, 25), [255, 128, 128]);
}

// 不透明度が0%の画像は、見えない。
#[test]
fn image_with_an_opacity_of_0_percent_is_not_seen() {
    let mut image = plain_image(1, Frame::whole(20, 10, 40, 30), RED);
    image.set_opacity(Opacity::new(0).unwrap());

    let mut picture = Picture::of_object(&image, 1.);

    assert_color(&mut picture, (40, 25), WHITE);
}

fn blended(blend: BlendMode) -> [u8; 3] {
    let under = image_object(
        1,
        Frame::whole(0, 0, 100, 80),
        &plain(10, 10, [100, 200, 255]),
    );
    let mut over = image_object(
        2,
        Frame::whole(20, 10, 40, 30),
        &plain(10, 10, [200, 100, 50]),
    );
    over.set_blend(blend);
    let mut picture = Picture::of_sheet(&sheet_of(100, 80, vec![under, over]), 1.);
    picture.color_at(40, 25)
}

// 合成方法が「通常」の画像は、下の色を隠す。「乗算」は、色ごとに掛け合わせる。「スクリーン」は、色ごとに、反転して掛け合わせて反転する。
#[test]
fn blend_mode_mixes_the_colors_of_an_image_with_what_is_under_it() {
    let near = |actual: [u8; 3], expected: [u8; 3]| {
        assert!(
            actual
                .iter()
                .zip(expected)
                .all(|(actual, expected)| actual.abs_diff(expected) <= 3),
            "{actual:?} {expected:?}"
        );
    };

    near(blended(BlendMode::Normal), [200, 100, 50]);
    near(blended(BlendMode::Multiply), [78, 78, 50]);
    near(blended(BlendMode::Screen), [222, 222, 255]);
}

// 不透明度が50%で「乗算」の画像は、乗算した色と下の色が、半分ずつ混ざる。
#[test]
fn opacity_and_blend_mode_work_together() {
    let under = image_object(
        1,
        Frame::whole(0, 0, 100, 80),
        &plain(10, 10, [100, 200, 255]),
    );
    let mut over = image_object(
        2,
        Frame::whole(20, 10, 40, 30),
        &plain(10, 10, [200, 100, 50]),
    );
    over.set_blend(BlendMode::Multiply);
    over.set_opacity(Opacity::new(50).unwrap());

    let mut picture = Picture::of_sheet(&sheet_of(100, 80, vec![under, over]), 1.);

    assert_color(&mut picture, (40, 25), [89, 139, 152]);
}

// 90°回した画像は、枠の中心のまわりに、時計回りに回って描かれる。左半分が赤、右半分が青の画像は、上が赤、下が青になる。
#[test]
fn image_turned_by_90_degrees_is_drawn_clockwise_around_the_center_of_its_frame() {
    let mut image = two_colors();
    image.set_rotation(Rotation::new(900).unwrap());

    let mut picture = Picture::of_object(&image, 1.);

    assert_color(&mut picture, (100, 75), RED);
    assert_color(&mut picture, (100, 125), BLUE);
    assert_color(&mut picture, (115, 130), BLUE);
    assert_color(&mut picture, (70, 100), WHITE);
    assert_color(&mut picture, (130, 100), WHITE);
}

// 回していない画像は、左が赤、右が青のままである。左右に反転すると、左が青、右が赤になる。
#[test]
fn image_flipped_horizontally_is_mirrored_left_to_right() {
    let mut plain = Picture::of_object(&two_colors(), 1.);
    let mut image = two_colors();
    image.set_flipped_horizontally(true);

    let mut flipped = Picture::of_object(&image, 1.);

    assert_color(&mut plain, (80, 100), RED);
    assert_color(&mut plain, (120, 100), BLUE);
    assert_color(&mut flipped, (80, 100), BLUE);
    assert_color(&mut flipped, (120, 100), RED);
    assert_color(&mut flipped, (50, 100), WHITE);
}

// 上下に反転した画像は、上下が入れ替わる。上半分だけに置いた赤は、下半分に描かれる。
#[test]
fn image_flipped_vertically_is_mirrored_top_to_bottom() {
    let picture = image::RgbaImage::from_fn(40, 40, |_, y| {
        image::Rgba(if y < 20 {
            [255, 0, 0, 255]
        } else {
            [0, 0, 255, 255]
        })
    });
    let mut image = image_object(1, Frame::whole(60, 60, 80, 80), &picture);
    image.set_flipped_vertically(true);

    let mut flipped = Picture::of_object(&image, 1.);

    assert_color(&mut flipped, (100, 80), BLUE);
    assert_color(&mut flipped, (100, 120), RED);
}

// 回して反転した画像は、反転してから回した絵になる。90°回して左右に反転すると、上が青、下が赤になる。
#[test]
fn image_turned_and_flipped_is_mirrored_in_its_own_frame_and_then_turned() {
    let mut image = two_colors();
    image.set_rotation(Rotation::new(900).unwrap());
    image.set_flipped_horizontally(true);

    let mut picture = Picture::of_object(&image, 1.);

    assert_color(&mut picture, (100, 75), BLUE);
    assert_color(&mut picture, (100, 125), RED);
}

// 180°回した縦書きのテキストは、枠の中心のまわりに回る。枠の右上から始まる文字は、枠の左下に描かれる。
#[test]
fn text_turned_by_180_degrees_is_drawn_from_the_opposite_corner() {
    let text = text_object(
        1,
        Frame::whole(40, 40, 120, 120),
        30,
        WritingMode::VerticalRl,
        "あ",
    );
    let mut upright = Picture::of_object(&Object::Text(text.clone()), 1.);
    let mut turned = Object::Text(text);
    turned.set_rotation(Rotation::new(1800).unwrap());

    let mut turned = Picture::of_object(&turned, 1.);

    let upright = upright.dark_ink().unwrap();
    let turned = turned.dark_ink().unwrap();
    assert!(upright.left >= 110 && upright.bottom <= 85, "{upright:?}");
    assert!(turned.right <= 90 && turned.top >= 115, "{turned:?}");
}

// 不透明度が30%のテキストは、枠の高さを超えた行も、薄く描かれる。
#[test]
fn translucent_text_is_drawn_also_below_its_frame() {
    let mut text = Object::Text(text_object(
        1,
        Frame::whole(10, 10, 60, 10),
        30,
        WritingMode::HorizontalTb,
        "ああああ",
    ));
    text.set_opacity(Opacity::new(30).unwrap());

    let mut picture = Picture::of_object(&text, 1.);

    let ink = picture
        .ink(|color| color.iter().all(|channel| *channel < 200))
        .unwrap();
    assert!(ink.bottom > 60, "{ink:?}");
    assert!(picture.dark_ink().is_none());
}
