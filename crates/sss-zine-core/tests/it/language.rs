use sss_zine_core::{Event, Language, Model};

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
