use color_picker::ColorPickerTexts;
use freya::{i18n::*, prelude::*};
use sss_zine_core::Language;
use sss_zine_dispatcher::Store;

use crate::MenuBar;

const ENGLISH: &str = include_str!("../i18n/en.ftl");
const JAPANESE: &str = include_str!("../i18n/ja.ftl");

pub(crate) fn use_language(store: State<Store>, menu_bar: Option<MenuBar>) {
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
    use_side_effect(move || {
        let language = *language.read();
        i18n.set_language(language_id(language));
        if let Some(menu_bar) = &menu_bar {
            menu_bar.tell_language(language);
        }
    });
}

/// Returns `text` without the marks that Fluent puts around each variable.
///
/// Fluent puts them to keep the direction of the text. Both languages run from left to right,
/// and the marks would show in the fields and in the tests.
pub(crate) fn without_isolation(text: String) -> String {
    text.replace(['\u{2068}', '\u{2069}'], "")
}

/// Returns the name of the ▼ button that opens the slider of the field `name`.
pub(crate) fn slider_button_name(name: &str) -> String {
    without_isolation(t!("slider-of", name: name.to_owned()))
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

pub(crate) fn translations_of(language: Language) -> &'static str {
    match language {
        Language::English => ENGLISH,
        Language::Japanese => JAPANESE,
    }
}

pub(crate) fn language_id(language: Language) -> LanguageIdentifier {
    match language {
        Language::English => langid!("en"),
        Language::Japanese => langid!("ja"),
    }
}
