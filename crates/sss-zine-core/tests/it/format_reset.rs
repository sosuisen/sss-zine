use sss_zine_core::{Model, TextSelectedEvent};
use sss_zine_document::{
    FontSize, LetterSpacing, LineHeight, RgbColor, ShadowBlur, ShadowOffset, TextAlign, TextObject,
    TextShadow,
};

use super::font_family::change_font_family;
use super::images::model_with_sheet;
use super::text::{add_text, texts_of};
use super::text_format::handle;

type Look = (
    RgbColor,
    bool,
    bool,
    TextAlign,
    i32,
    Option<u32>,
    TextShadow,
);

fn look_of(text: &TextObject) -> Look {
    (
        text.color(),
        text.is_bold(),
        text.is_italic(),
        text.align(),
        text.letter_spacing().get(),
        text.line_height().get(),
        text.shadow(),
    )
}

fn first_look() -> Look {
    let mut model = model_with_sheet();
    add_text(&mut model);
    look_of(&texts_of(&model)[0])
}

const RED: RgbColor = RgbColor::new(200, 30, 40);
const BLUE: RgbColor = RgbColor::new(10, 20, 250);

fn change_everything(model: &mut Model) {
    change_font_family(model, Some("Sample Sans"));
    let events = [
        TextSelectedEvent::FontSizeChanged(FontSize::parse("40").unwrap()),
        TextSelectedEvent::ColorChanged(RED),
        TextSelectedEvent::BoldChanged(true),
        TextSelectedEvent::ItalicChanged(true),
        TextSelectedEvent::AlignChanged(TextAlign::Center),
        TextSelectedEvent::LetterSpacingChanged(LetterSpacing::parse("12").unwrap()),
        TextSelectedEvent::LineHeightChanged(LineHeight::parse("60").unwrap()),
        TextSelectedEvent::ShadowChanged(true),
        TextSelectedEvent::ShadowXChanged(ShadowOffset::new(-20).unwrap()),
        TextSelectedEvent::ShadowYChanged(ShadowOffset::new(30).unwrap()),
        TextSelectedEvent::ShadowBlurChanged(ShadowBlur::new(40).unwrap()),
        TextSelectedEvent::ShadowColorChanged(BLUE),
    ];
    for event in events {
        handle(model, event);
    }
}

fn reset(model: &mut Model) -> Vec<sss_zine_core::Effect> {
    handle(model, TextSelectedEvent::FormatReset)
}

// 書式をリセットすると、選択されているテキストオブジェクトの色、太字、斜体、揃え、字間、行間、影は、初めての起動で足したテキストオブジェクトと同じ値に戻る。フォントとサイズは変わらない。
#[test]
fn reset_returns_the_format_to_the_first_values_and_keeps_the_font_and_the_size() {
    let mut model = model_with_sheet();
    add_text(&mut model);
    change_everything(&mut model);
    let changed = texts_of(&model)[0].clone();
    assert_ne!(look_of(&changed), first_look());

    reset(&mut model);

    let text = texts_of(&model)[0].clone();
    assert_eq!(look_of(&text), first_look());
    assert_eq!(text.font_family(), Some("Sample Sans"));
    assert_eq!(text.font_size(), 40);
    assert_eq!(text.text(), changed.text());
    assert_eq!(text.frame(), changed.frame());
}
