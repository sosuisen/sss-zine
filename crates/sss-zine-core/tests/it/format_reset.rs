use sss_zine_core::{Event, Model, TextSelectedEvent};
use sss_zine_document::{
    FontSize, LetterSpacing, LineHeight, RgbColor, ShadowBlur, ShadowOffset, TextAlign, TextObject,
    TextShadow,
};

use super::font_family::change_font_family;
use super::images::model_with_sheet;
use super::saving::written;
use super::text::{add_text, texts_of};
use super::text_format::{handle, model_after_launch, written_settings};
use super::undoing::{count_undos, state, undo};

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

// 書式のリセットで変わるのは、選択されているテキストオブジェクトだけである。
#[test]
fn reset_changes_only_the_selected_text_object() {
    let mut model = model_with_sheet();
    add_text(&mut model);
    change_everything(&mut model);
    add_text(&mut model);
    let other = texts_of(&model)[0].clone();

    reset(&mut model);

    let texts = texts_of(&model);
    assert_eq!(texts[0], other);
    assert_eq!(look_of(&texts[1]), first_look());
}

// 書式をリセットしたあとに足したテキストオブジェクトは、リセットした書式を持つ。フォントとサイズは、最後に選んだものである。次の起動でも同じである。
#[test]
fn text_added_after_a_reset_has_the_first_format_with_the_last_font_and_size() {
    let mut model = model_with_sheet();
    add_text(&mut model);
    change_everything(&mut model);

    let settings = written_settings(&reset(&mut model));

    let mut launched = model_after_launch(&settings);
    for model in [&mut model, &mut launched] {
        add_text(model);
        let text = texts_of(model).last().unwrap().clone();
        assert_eq!(look_of(&text), first_look());
        assert_eq!(text.font_family(), Some("Sample Sans"));
        assert_eq!(text.font_size(), 40);
    }
}

// 書式のリセットは、取り消しの1回で元に戻る。
#[test]
fn reset_is_undone_in_one_step() {
    let mut model = model_with_sheet();
    add_text(&mut model);
    change_everything(&mut model);
    let before = state(&model);

    reset(&mut model);
    undo(&mut model);

    assert_eq!(state(&model), before);
}

// 初めの書式のままのテキストオブジェクトで書式をリセットしても、取り消しの段は増えない。
#[test]
fn reset_of_a_text_with_the_first_format_adds_no_undo_step() {
    let mut model = model_with_sheet();
    add_text(&mut model);
    let mut untouched = model.clone();

    reset(&mut model);

    assert_eq!(count_undos(&mut model), count_undos(&mut untouched));
}

// 初めの書式のままのテキストオブジェクトで書式をリセットしても、設定のファイルに書く中身を返す。保存していない変更にも、描き手の操作にも数えないので、保存の失敗は消えない。
#[test]
fn reset_of_a_text_with_the_first_format_is_not_an_unsaved_change_and_keeps_the_save_failure() {
    let mut model = model_with_sheet();
    add_text(&mut model);
    written(&mut model, true);
    let saved_sheet = model.sheet().cloned();
    written(&mut model, false);

    let effects = reset(&mut model);

    written_settings(&effects);
    assert_eq!(model.sheet().cloned(), saved_sheet);
    assert!(!model.has_unsaved_changes());
    assert!(model.has_save_failed());
}

// 初めの書式のままのテキストオブジェクトで書式をリセットしても、次に足すテキストオブジェクトは、初めの書式になる。ほかのテキストオブジェクトで選んだ書式は、引き継がない。
#[test]
fn reset_of_a_text_with_the_first_format_still_resets_the_format_of_the_next_text() {
    let mut model = model_with_sheet();
    let plain = add_text(&mut model);
    add_text(&mut model);
    change_everything(&mut model);
    model.handle(Event::ObjectClicked(plain));

    reset(&mut model);
    add_text(&mut model);

    assert_eq!(look_of(texts_of(&model).last().unwrap()), first_look());
}
