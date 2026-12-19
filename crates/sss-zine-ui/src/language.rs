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

fn language_id(language: Language) -> LanguageIdentifier {
    match language {
        Language::English => langid!("en"),
        Language::Japanese => langid!("ja"),
    }
}
