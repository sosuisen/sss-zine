use skia_safe::FontMgr;
use sss_zine_document::{
    Frame, LetterSpacing, LineHeight, Object, RgbColor, ShadowBlur, ShadowOffset, TextAlign,
    TextFormat, TextObject, TextShadow, WritingMode,
};
use sss_zine_render::{Caret, Resources};

use std::rc::Rc;

use super::support::{Ink, Picture, text_object};

const FRAME: Frame = Frame {
    x: sss_zine_document::Hundredths::from_pixels(20),
    y: sss_zine_document::Hundredths::from_pixels(20),
    width: sss_zine_document::Hundredths::from_pixels(160),
    height: sss_zine_document::Hundredths::from_pixels(160),
};

fn horizontal(frame: Frame, text: &str) -> TextObject {
    text_object(1, frame, 20, WritingMode::HorizontalTb, text)
}

fn vertical(text: &str) -> TextObject {
    text_object(1, FRAME, 20, WritingMode::VerticalRl, text)
}

fn ink_of(text: &TextObject) -> Ink {
    Picture::of_object(&Object::Text(text.clone()), 1.)
        .dark_ink()
        .unwrap_or_else(|| panic!("no ink: {text:?}"))
}

fn with_format(mut text: TextObject, change: impl FnOnce(&mut TextFormat)) -> TextObject {
    let mut format = text.format();
    change(&mut format);
    text.set_format(format);
    text
}

// 横書きの文字は、枠の左上から、右へ並ぶ。枠に収まる文字は、1行に描かれる。
#[test]
fn horizontal_text_starts_at_the_top_left_of_its_frame() {
    let ink = ink_of(&horizontal(FRAME, "あああ"));

    assert!((18..=30).contains(&ink.left), "{ink:?}");
    assert!((18..=40).contains(&ink.top), "{ink:?}");
    assert!((60..=85).contains(&ink.right), "{ink:?}");
    assert!(ink.bottom <= 55, "{ink:?}");
}

// 横書きの文字は、枠の幅で折り返す。幅が90pxの枠に、20pxの字を8つ入れると、2行になり、字は枠の右にはみ出さない。
#[test]
fn horizontal_text_wraps_at_the_width_of_its_frame() {
    let one_line = ink_of(&horizontal(FRAME, "ああああ"));

    let wrapped = ink_of(&horizontal(
        Frame::whole(20, 20, 90, 160),
        "ああああああああ",
    ));

    assert!(wrapped.right <= 112, "{wrapped:?}");
    assert!(
        wrapped.height() >= one_line.height() + 15,
        "{wrapped:?} {one_line:?}"
    );
    assert!(
        wrapped.height() <= one_line.height() * 2 + 30,
        "{wrapped:?} {one_line:?}"
    );
}

// 改行の文字のあとの字は、次の行に描かれる。
#[test]
fn character_after_a_line_break_is_drawn_on_the_next_line() {
    let one_line = ink_of(&horizontal(FRAME, "ああ"));

    let two_lines = ink_of(&horizontal(FRAME, "あ\nあ"));

    assert!(
        two_lines.width() < one_line.width(),
        "{two_lines:?} {one_line:?}"
    );
    assert!(
        two_lines.height() >= one_line.height() + 15,
        "{two_lines:?} {one_line:?}"
    );
}

// 横書きの文字は、枠の高さを超えても、すべて描かれる（ADR 007）。
#[test]
fn horizontal_text_is_drawn_past_the_height_of_its_frame() {
    let ink = ink_of(&horizontal(Frame::whole(20, 20, 50, 10), "ああああああ"));

    assert!(ink.bottom >= 55, "{ink:?}");
}

// 右揃えの文字は枠の右に、中央揃えの文字は枠の中央に寄る。
#[test]
fn alignment_moves_the_line_inside_the_frame() {
    let aligned = |align| {
        ink_of(&with_format(horizontal(FRAME, "ああ"), |format| {
            format.align = align
        }))
    };

    let left = aligned(TextAlign::Left);
    let center = aligned(TextAlign::Center);
    let right = aligned(TextAlign::Right);

    assert!(left.right <= 70, "{left:?}");
    assert!(
        (70..=90).contains(&center.left) && (110..=130).contains(&center.right),
        "{center:?}"
    );
    assert!(
        right.left >= 130 && (170..=184).contains(&right.right),
        "{right:?}"
    );
}

// 行の高さを200%にすると、2行目は、自動のときより下に描かれる。
#[test]
fn line_height_moves_the_second_line_down() {
    let auto = ink_of(&horizontal(FRAME, "あ\nあ"));

    let high = ink_of(&with_format(horizontal(FRAME, "あ\nあ"), |format| {
        format.line_height = LineHeight::new(200).unwrap();
    }));

    assert!(high.bottom >= auto.bottom + 8, "{high:?} {auto:?}");
}

// 文字の間隔を100%にすると、2つの字の間が、フォントサイズの分だけ広がる。
#[test]
fn letter_spacing_widens_the_gap_between_two_characters() {
    let plain = ink_of(&horizontal(FRAME, "ああ"));

    let spaced = ink_of(&with_format(horizontal(FRAME, "ああ"), |format| {
        format.letter_spacing = LetterSpacing::new(100).unwrap();
    }));

    let widened = spaced.width() - plain.width();
    assert!((15..=25).contains(&widened), "{spaced:?} {plain:?}");
}

// 文字は、テキストオブジェクトの色で描かれる。
#[test]
fn text_is_drawn_in_its_color() {
    let mut text = horizontal(FRAME, "■");
    text.set_color(RgbColor::new(200, 30, 60));

    let mut picture = Picture::of_object(&Object::Text(text), 1.);

    let colored = picture.ink(|color| {
        color[0].abs_diff(200) <= 3 && color[1].abs_diff(30) <= 3 && color[2].abs_diff(60) <= 3
    });
    assert!(colored.is_some());
    assert!(picture.dark_ink().is_none());
}

// 影を付けると、文字の右下に、影の色で文字の形が描かれる。
#[test]
fn shadow_is_drawn_in_its_color_to_the_lower_right_of_the_text() {
    for mode in [WritingMode::HorizontalTb, WritingMode::VerticalRl] {
        let mut text = text_object(1, FRAME, 20, mode, "■");
        text.set_shadow(TextShadow::new(
            true,
            ShadowOffset::new(100).unwrap(),
            ShadowOffset::new(100).unwrap(),
            ShadowBlur::new(0).unwrap(),
            RgbColor::new(255, 0, 0),
        ));
        let mut picture = Picture::of_object(&Object::Text(text), 1.);

        let letter = picture.dark_ink().unwrap();
        let shadow = picture
            .ink(|color| color[0] > 200 && color[1] < 60 && color[2] < 60)
            .unwrap();

        assert!(
            (15..=25).contains(&(shadow.right - letter.right)),
            "{mode:?} {shadow:?} {letter:?}"
        );
        assert!(
            (15..=25).contains(&(shadow.bottom - letter.bottom)),
            "{mode:?} {shadow:?} {letter:?}"
        );
    }
}

// 倍率を2にすると、文字は、位置も大きさも2倍に描かれる。
#[test]
fn text_is_drawn_at_the_given_scale() {
    let text = horizontal(Frame::whole(20, 20, 70, 70), "ああ");
    let small = ink_of(&text);

    let large = Picture::of_object(&Object::Text(text), 2.)
        .dark_ink()
        .unwrap();

    assert!(
        (large.left - small.left * 2).abs() <= 4,
        "{large:?} {small:?}"
    );
    assert!(
        (large.top - small.top * 2).abs() <= 4,
        "{large:?} {small:?}"
    );
    assert!(
        (large.width() - small.width() * 2).abs() <= 4,
        "{large:?} {small:?}"
    );
    assert!(
        (large.height() - small.height() * 2).abs() <= 4,
        "{large:?} {small:?}"
    );
}

// 縦書きの文字は、枠の右上から、下へ並ぶ。
#[test]
fn vertical_text_starts_at_the_top_right_of_its_frame() {
    let one = ink_of(&vertical("あ"));

    let two = ink_of(&vertical("ああ"));

    assert!(one.left >= 140 && one.right <= 182, "{one:?}");
    assert!((18..=30).contains(&one.top) && one.bottom <= 45, "{one:?}");
    assert!((two.left - one.left).abs() <= 1, "{two:?} {one:?}");
    assert!(
        (15..=25).contains(&(two.bottom - one.bottom)),
        "{two:?} {one:?}"
    );
}

// 縦書きで、改行の文字のあとの字は、左の列の一番上に描かれる。
#[test]
fn vertical_character_after_a_line_break_is_drawn_at_the_top_of_the_column_on_the_left() {
    let one = ink_of(&vertical("あ"));

    let two = ink_of(&vertical("あ\nあ"));

    assert!(two.left <= one.left - 15, "{two:?} {one:?}");
    assert!((two.bottom - one.bottom).abs() <= 1, "{two:?} {one:?}");
    assert_eq!(two.right, one.right);
}

// 縦書きの文字は、枠の高さで、左の列に折り返す。高さが50pxの枠に、20pxの字を4つ入れると、2列になる。
#[test]
fn vertical_text_wraps_into_the_column_on_the_left_at_the_height_of_its_frame() {
    let text = text_object(
        1,
        Frame::whole(20, 20, 160, 50),
        20,
        WritingMode::VerticalRl,
        "ああああ",
    );

    let ink = ink_of(&text);

    assert!(ink.bottom <= 72, "{ink:?}");
    assert!(ink.width() >= 35, "{ink:?}");
}

// 縦書きのレイアウトは、縦書きであることと、列の数と、字の位置を返す。横書きのレイアウトは、縦書きではないと返す。
#[test]
fn layout_of_a_vertical_text_tells_its_columns() {
    let resources = Resources::with_system_fonts();

    let layout = resources.text_layout(&vertical("ああ\nあ"), 1.);
    let geometry = layout.geometry();

    assert_eq!(geometry.line_count(), 2);
    assert_eq!(geometry.line_ends(0), (0, 2));
    assert_eq!(geometry.line_ends(1), (3, 4));
    assert!((geometry.em() - 20.).abs() < 0.01);
    assert!(geometry.is_vertical());
    assert!(
        !resources
            .text_layout(&horizontal(FRAME, "ああ"), 1.)
            .geometry()
            .is_vertical()
    );
}

// 横書きのレイアウトの高さは、行が増えると増える。縦書きのレイアウトの高さは、枠の高さである。
#[test]
fn layout_of_a_horizontal_text_is_as_high_as_its_lines() {
    let resources = Resources::with_system_fonts();

    let one = resources.text_layout(&horizontal(FRAME, "あ"), 1.).height();
    let two = resources
        .text_layout(&horizontal(FRAME, "あ\nあ"), 1.)
        .height();
    let scaled = resources.text_layout(&horizontal(FRAME, "あ"), 2.).height();

    assert!((20. ..=45.).contains(&one), "{one}");
    assert!((two - one * 2.).abs() <= 2., "{two} {one}");
    assert!((scaled - one * 2.).abs() <= 2., "{scaled} {one}");
    assert!((resources.text_layout(&vertical("あ"), 1.).height() - 160.).abs() < 0.01);
}

// 機械にないフォントの文字は、既定のフォントで描かれ、リソースは、そのフォントの名前を覚える。フォントを選んでいない文字では、何も覚えない。
#[test]
fn missing_font_is_drawn_with_the_default_font_and_its_name_is_reported() {
    let resources = Resources::with_system_fonts();
    let plain = horizontal(FRAME, "あ");
    let mut named = plain.clone();
    named.set_font_family(Some("No Such Font 4d1f".to_owned()));
    let mut picture = Picture::new(200, 200);

    picture.draw_object(&Object::Text(plain.clone()), 1., &resources);
    assert_eq!(resources.missing_fonts(), [""; 0]);
    let default_ink = picture.dark_ink().unwrap();
    let mut picture = Picture::new(200, 200);
    picture.draw_object(&Object::Text(named), 1., &resources);

    assert_eq!(resources.missing_fonts(), ["No Such Font 4d1f"]);
    assert_eq!(picture.dark_ink().unwrap(), default_ink);
}

fn ink_at_double_scale(text: TextObject) -> Ink {
    let mut picture = Picture::new(400, 400);
    picture.draw_object(&Object::Text(text), 2., &Resources::with_system_fonts());
    picture.dark_ink().unwrap()
}

// 倍率を2にしても、横書きの文字は、枠の幅で折り返す。幅が90pxの枠に、20pxの字を8つ入れると、2行のままである。
#[test]
fn horizontal_text_wraps_at_the_width_of_its_frame_at_a_scale() {
    let text = horizontal(Frame::whole(10, 10, 90, 160), "ああああああああ");

    let ink = ink_at_double_scale(text);

    assert!(ink.width() >= 130 && ink.right <= 204, "{ink:?}");
    assert!(ink.height() <= 130, "{ink:?}");
}

// 倍率を2にしても、縦書きの文字は、枠の高さで折り返す。高さが50pxの枠に、20pxの字を4つ入れると、1列に2つずつ並ぶ。
#[test]
fn vertical_text_wraps_at_the_height_of_its_frame_at_a_scale() {
    let text = text_object(
        1,
        Frame::whole(10, 10, 160, 50),
        20,
        WritingMode::VerticalRl,
        "ああああ",
    );

    let ink = ink_at_double_scale(text);

    assert!((85..=124).contains(&ink.bottom), "{ink:?}");
}

// 影のぼかしを50%にすると、影は、文字のまわりに、フォントサイズの半分ほど広がる。
#[test]
fn blur_spreads_the_shadow_around_the_text() {
    for mode in [WritingMode::HorizontalTb, WritingMode::VerticalRl] {
        let mut text = text_object(1, Frame::whole(80, 80, 100, 100), 20, mode, "■");
        text.set_shadow(TextShadow::new(
            true,
            ShadowOffset::new(0).unwrap(),
            ShadowOffset::new(0).unwrap(),
            ShadowBlur::new(50).unwrap(),
            RgbColor::new(255, 0, 0),
        ));
        let mut picture = Picture::of_object(&Object::Text(text), 1.);

        let letter = picture.dark_ink().unwrap();
        let shadow = picture
            .ink(|color| i32::from(color[0]) - i32::from(color[1]) > 5)
            .unwrap();

        assert!(
            (4..=20).contains(&(letter.left - shadow.left)),
            "{mode:?} {shadow:?} {letter:?}"
        );
        assert!(
            (4..=20).contains(&(shadow.bottom - letter.bottom)),
            "{mode:?} {shadow:?} {letter:?}"
        );
    }
}

// テキストオブジェクトのレイアウトは、テキストオブジェクトが変わるまで、同じものが返る。
#[test]
fn layout_is_kept_until_the_text_object_changes() {
    let resources = Resources::with_system_fonts();
    let mut text = horizontal(FRAME, "あ");
    let first = resources.text_layout(&text, 1.);

    assert!(Rc::ptr_eq(&first, &resources.text_layout(&text, 1.)));
    text.set_text("ああ".to_owned());
    assert!(!Rc::ptr_eq(&first, &resources.text_layout(&text, 1.)));
}

// 縦書きのキャレットの高さは、その列の中で、前にある字の数だけ下がる。次の列の先頭では、0に戻る。
#[test]
fn caret_of_a_vertical_text_goes_down_by_one_character_in_its_column() {
    let resources = Resources::with_system_fonts();

    let layout = resources.text_layout(&vertical("ああ\nああ"), 1.);
    let geometry = layout.geometry();

    let heights = [0, 1, 3, 4, 5].map(|index| geometry.caret_offset(Caret::at(index)));
    for (height, expected) in heights.into_iter().zip([0., 20., 0., 20., 40.]) {
        assert!((height - expected).abs() < 0.01, "{heights:?}");
    }
}

// 縦書きの中の半角の英字は、横に寝かせて置かれ、字の幅の分だけ下へ進む。全角の字は、フォントサイズの分だけ進む。
#[test]
fn latin_letter_in_a_vertical_text_takes_its_own_width() {
    let resources = Resources::with_system_fonts();

    let layout = resources.text_layout(&vertical("あi"), 1.);
    let end = layout.geometry().caret_offset(Caret::at(2));

    assert!((20.5..35.).contains(&end), "{end}");
}

// 縦書きの漢字の「一」は、寝かせずに、横の線のまま描かれる。
#[test]
fn kanji_in_a_vertical_text_is_drawn_upright() {
    let ink = ink_of(&vertical("一"));

    assert!(ink.width() > ink.height() * 2, "{ink:?}");
}

// 縦書きで行の高さを200%にすると、列の間隔は、フォントサイズの2倍になる。
#[test]
fn line_height_sets_the_distance_between_the_columns_of_a_vertical_text() {
    let resources = Resources::with_system_fonts();
    let text = with_format(vertical("あ\nあ"), |format| {
        format.line_height = LineHeight::new(200).unwrap();
    });

    let layout = resources.text_layout(&text, 1.);
    let geometry = layout.geometry();

    let first = geometry.caret_bar(Caret::at(0)).unwrap().0;
    let second = geometry.caret_bar(Caret::at(2)).unwrap().0;
    assert!((first - second - 40.).abs() < 0.01, "{first} {second}");
}

// 機械にないフォントの縦書きの文字は、フォントを選んでいない縦書きの文字と、同じ所に同じ大きさで描かれる。
#[test]
fn vertical_text_of_a_missing_font_is_drawn_as_without_a_font() {
    let plain = vertical("あい");
    let mut named = plain.clone();
    named.set_font_family(Some("No Such Font 4d1f".to_owned()));

    assert_eq!(ink_of(&named), ink_of(&plain));
}

fn sample_boxes(resources: &Resources, family: Option<String>) -> Vec<(f32, f32, f32, f32)> {
    let mut text = horizontal(FRAME, "Sample");
    text.set_font_family(family);
    resources
        .text_layout(&text, 1.)
        .geometry()
        .cell_boxes((0, 6))
}

// この機械にあるフォントの名前を、大文字と小文字だけ変えて指定しても、文字は、そのフォントで描かれる。ないフォントとしては覚えない。確かめるフォントには、既定のフォントと字の幅が違うものを選ぶ。そういうフォントが1つもない機械では、確かめられないので、失敗にする。
#[test]
fn font_named_in_another_case_is_drawn_with_that_font() {
    let resources = Resources::with_system_fonts();
    let plain = sample_boxes(&resources, None);
    let family = FontMgr::default()
        .family_names()
        .filter(|name| !name.starts_with('.') && name.is_ascii())
        .filter(|name| name.to_lowercase() != *name)
        .find(|name| sample_boxes(&resources, Some(name.clone())) != plain)
        .expect("the machine has a font that is not as wide as the default font");

    let expected = sample_boxes(&resources, Some(family.clone()));
    let boxes = sample_boxes(&resources, Some(family.to_lowercase()));

    assert_eq!(boxes, expected, "{family}");
    assert_eq!(resources.missing_fonts(), [""; 0], "{family}");
}
