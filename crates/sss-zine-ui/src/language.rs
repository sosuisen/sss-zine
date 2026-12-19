use color_picker::ColorPickerTexts;
use freya::{i18n::*, prelude::*};
use sss_zine_core::Language;
use sss_zine_dispatcher::Store;

const ENGLISH: &str = include_str!("../i18n/en.ftl");
const JAPANESE: &str = include_str!("../i18n/ja.ftl");

pub(crate) fn use_language(store: State<Store>) {
    let mut i18n = use_init_i18n(|| {
        I18nConfig::new(language_id(store.peek().model().language()))
            .with_locale(Locale::new_static(language_id(Language::English), ENGLISH))
            .with_locale(Locale::new_static(
                language_id(Language::Japanese),
                JAPANESE,
            ))
            .with_fallback(language_id(Language::English))
    });
    let language = use_memo(move || store.read().model().language());
    use_side_effect(move || i18n.set_language(language_id(*language.read())));
}

/// Returns `text` without the marks that Fluent puts around each variable.
///
/// Fluent puts them to keep the direction of the text. Both languages run from left to right,
/// and the marks would show in the fields and in the tests.
pub(crate) fn without_isolation(text: String) -> String {
    text.replace(['\u{2068}', '\u{2069}'], "")
}

/// Returns the texts of the color panel in the language of the screen.
pub(crate) fn color_picker_texts() -> ColorPickerTexts {
    ColorPickerTexts {
        panel: t!("color-picker"),
        saturation_and_value: t!("saturation-and-value"),
        hue: t!("hue"),
        sliders: ["R", "G", "B"]
            .map(|channel| without_isolation(t!("color-slider", channel: channel))),
        eyedropper: t!("eyedropper"),
        history: t!("color-history"),
        history_color: t!("history-color"),
    }
}

fn language_id(language: Language) -> LanguageIdentifier {
    match language {
        Language::English => langid!("en"),
        Language::Japanese => langid!("ja"),
    }
}
