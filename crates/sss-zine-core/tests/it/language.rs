use sss_zine_core::{Effect, Event, FileEffect, Language, Model};

fn written_settings(effects: &[Effect]) -> String {
    effects
        .iter()
        .find_map(|effect| match effect {
            Effect::File(FileEffect::WriteSettings(content)) => Some(content.clone()),
            _ => None,
        })
        .expect("the settings are written")
}

fn started(settings: Option<&str>, os_language: Option<&str>) -> Model {
    let mut model = Model::new(settings);
    model.handle(Event::Started {
        os_language: os_language.map(str::to_owned),
    });
    model
}

// 設定の`language`が`"ja"`なら、言語は日本語である。
#[test]
fn language_in_the_settings_is_used() {
    let model = started(Some(r#"{"language": "ja"}"#), Some("en-US"));

    assert_eq!(model.language(), Language::Japanese);
}

// 設定に`language`がなく、OSの言語が`ja-JP`なら、言語は日本語になり、それを設定のファイルに書く。次の起動では、OSの言語が英語でも、日本語のままである。
#[test]
fn japanese_os_gives_japanese_and_it_is_written_to_the_settings() {
    let mut model = Model::new(None);

    let effects = model.handle(Event::Started {
        os_language: Some("ja-JP".to_owned()),
    });

    assert_eq!(model.language(), Language::Japanese);
    let settings = written_settings(&effects);
    assert_eq!(
        started(Some(&settings), Some("en-US")).language(),
        Language::Japanese
    );
}

// 設定の`language`が`"en"`なら、OSの言語が日本語でも、言語は英語である。設定のファイルは書かない。
#[test]
fn english_in_the_settings_wins_over_a_japanese_os() {
    let mut model = Model::new(Some(r#"{"language": "en"}"#));

    let effects = model.handle(Event::Started {
        os_language: Some("ja-JP".to_owned()),
    });

    assert_eq!(model.language(), Language::English);
    assert_eq!(effects, [Effect::File(FileEffect::ReadDrawingFunctions)]);
}

// 設定に`language`がなく、OSの言語が日本語でないか、読めないなら、言語は英語になる。
#[test]
fn other_or_unknown_os_language_gives_english() {
    for os_language in [Some("en-US"), Some("fr-FR"), Some("j"), None] {
        assert_eq!(
            started(None, os_language).language(),
            Language::English,
            "{os_language:?}"
        );
    }
}

// 設定の`language`が`"en"`と`"ja"`のどちらでもないときは、ないものとして、OSの言語で決める。
#[test]
fn unknown_language_in_the_settings_is_read_as_none() {
    for settings in [
        r#"{"language": "fr"}"#,
        r#"{"language": "JA"}"#,
        r#"{"language": 1}"#,
        r#"{"language": null}"#,
    ] {
        assert_eq!(
            started(Some(settings), Some("ja-JP")).language(),
            Language::Japanese,
            "{settings}"
        );
    }
}

// 言語を選ぶと、言語が変わり、設定のファイルに書く。次の起動でも、選んだ言語である。
#[test]
fn chosen_language_is_written_to_the_settings() {
    let mut model = started(None, Some("en-US"));

    let effects = model.handle(Event::LanguageChosen(Language::Japanese));

    assert_eq!(model.language(), Language::Japanese);
    let settings = written_settings(&effects);
    assert_eq!(
        started(Some(&settings), Some("en-US")).language(),
        Language::Japanese
    );
}

// OSの言語のタグは、「-」か「_」より前の部分で比べる。`ja`、`ja-JP`、`ja_JP.UTF-8`は日本語で、`jam`（ジャマイカ・クレオール語）は英語になる。
#[test]
fn os_language_is_compared_before_the_region() {
    for (os_language, language) in [
        ("ja", Language::Japanese),
        ("ja-JP", Language::Japanese),
        ("ja_JP.UTF-8", Language::Japanese),
        ("jam", Language::English),
        ("jam-JM", Language::English),
    ] {
        assert_eq!(
            started(None, Some(os_language)).language(),
            language,
            "{os_language}"
        );
    }
}
