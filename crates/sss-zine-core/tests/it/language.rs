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
