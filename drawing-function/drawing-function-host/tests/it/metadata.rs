use drawing_function_api::{Localized, limits};
use drawing_function_host::{Metadata, PluginProblem, read_metadata};

use crate::{METADATA, PROBE, plugin};

fn text(metadata: &str) -> Result<Metadata, PluginProblem> {
    read_metadata(&plugin(metadata, ""))
}

fn json(name: &str, description: &str) -> String {
    format!(
        r#"{{"api_version":1,"namespace":"example","name":{name},"description":{description}}}"#
    )
}

fn texts(pairs: &[(&str, &str)]) -> String {
    let texts: Vec<String> = pairs
        .iter()
        .map(|(language, text)| format!(r#"{{"language":"{language}","text":"{text}"}}"#))
        .collect();
    format!("[{}]", texts.join(","))
}

// コンポーネントの中のコアモジュールのカスタムセクションから、メタデータが読める。表示名と解説は、英語と日本語の文字のリストである。
#[test]
fn reads_the_metadata_of_a_plugin() {
    assert_eq!(
        read_metadata(PROBE),
        Ok(Metadata {
            api_version: 1,
            namespace: "example".to_string(),
            name: vec![
                Localized::new("en", "Probe"),
                Localized::new("ja", "プローブ"),
            ],
            description: vec![
                Localized::new("en", "Does what the test asks for."),
                Localized::new("ja", "テストが求めることをします。"),
            ],
        })
    );
}

// 表示名と解説は、言語のタグと文字の組のリストとして、書かれた順に読まれる。
#[test]
fn reads_the_name_and_the_description_as_lists_of_texts_in_each_language() {
    let metadata = text(&json(
        &texts(&[("en", "Star"), ("ja", "星")]),
        &texts(&[("ja-JP", "星を描きます。"), ("EN", "Draws a star.")]),
    ));

    assert_eq!(
        metadata,
        Ok(Metadata {
            api_version: 1,
            namespace: "example".to_string(),
            name: vec![Localized::new("en", "Star"), Localized::new("ja", "星")],
            description: vec![
                Localized::new("ja-JP", "星を描きます。"),
                Localized::new("EN", "Draws a star."),
            ],
        })
    );
}

// メタデータの名前空間が読める。
#[test]
fn reads_the_namespace_of_a_plugin() {
    let metadata = text(
        r#"{"api_version":1,"namespace":"sosuisen","name":[{"language":"en","text":"Star"}],"description":[]}"#,
    )
    .unwrap();

    assert_eq!(metadata.namespace, "sosuisen");
}

// 名前空間のないプラグインは、メタデータを読めない。
#[test]
fn rejects_a_plugin_without_a_namespace() {
    let metadata =
        text(r#"{"api_version":1,"name":[{"language":"en","text":"Star"}],"description":[]}"#);

    assert_eq!(metadata, Err(PluginProblem::Metadata));
}

// 名前空間が文字列でないプラグインと、名前空間が値の決まりに合わないプラグインは、メタデータを読めない。
#[test]
fn rejects_a_plugin_with_a_namespace_that_breaks_the_rule() {
    let with = |namespace: &str| {
        text(&format!(
            r#"{{"api_version":1,"namespace":{namespace},"name":[{{"language":"en","text":"Star"}}],"description":[]}}"#
        ))
    };
    let too_long = format!(r#""{}""#, "a".repeat(limits::NAMESPACE_BYTES + 1));

    for namespace in ["1", r#""""#, r#""Sosuisen""#, r#""-a""#, &too_long] {
        assert_eq!(with(namespace), Err(PluginProblem::Metadata), "{namespace}");
    }
    assert!(with(&format!(r#""{}""#, "a".repeat(limits::NAMESPACE_BYTES))).is_ok());
}

// 表にない項目は、メタデータでも文字の組でも無視される。解説のリストは空でもよい。
#[test]
fn ignores_the_keys_that_the_api_does_not_name() {
    let metadata = text(
        r#"{"api_version":1,"namespace":"example","name":[{"language":"ja","text":"星","x":1}],"description":[],"author":"x"}"#,
    );

    assert_eq!(
        metadata,
        Ok(Metadata {
            api_version: 1,
            namespace: "example".to_string(),
            name: vec![Localized::new("ja", "星")],
            description: Vec::new(),
        })
    );
}

// 知らないAPIバージョンでも、メタデータは読める。メニューに表示名を出すためである。
#[test]
fn reads_the_metadata_of_an_unknown_api_version() {
    let metadata =
        text(r#"{"api_version":2,"namespace":"example","name":[{"language":"en","text":"Next"}],"description":[]}"#)
            .unwrap();

    assert_eq!(metadata.api_version, 2);
    assert_eq!(metadata.name, [Localized::new("en", "Next")]);
}

// カスタムセクションのないプラグインは、メタデータを読めない。
#[test]
fn rejects_a_plugin_without_the_section() {
    let bare = wat::parse_str("(component (core module))").unwrap();

    assert_eq!(read_metadata(&bare), Err(PluginProblem::Metadata));
}

// カスタムセクションが2つあるプラグインは、メタデータを読めない。
#[test]
fn rejects_a_plugin_with_two_sections() {
    let twice = plugin(
        METADATA,
        r#"(core module (@custom "sosuisha:drawing-function" "{}"))"#,
    );

    assert_eq!(read_metadata(&twice), Err(PluginProblem::Metadata));
}

// JSONのオブジェクトでない中身、項目の足りない中身、型の違う中身は読めない。表示名や解説が文字列のものも読めない。
#[test]
fn rejects_metadata_that_does_not_fit_the_table() {
    let name = texts(&[("en", "N")]);
    for bad in [
        String::new(),
        "star".to_string(),
        "[1]".to_string(),
        format!(r#"{{"api_version":1,"namespace":"example","name":{name}}}"#),
        r#"{"api_version":1,"namespace":"example","description":[]}"#.to_string(),
        format!(r#"{{"namespace":"example","name":{name},"description":[]}}"#),
        format!(r#"{{"api_version":"1","namespace":"example","name":{name},"description":[]}}"#),
        format!(r#"{{"api_version":-1,"namespace":"example","name":{name},"description":[]}}"#),
        json("7", "[]"),
        json(r#""N""#, "[]"),
        json(&name, r#""""#),
        json(r#"[{"language":"en"}]"#, "[]"),
        json(r#"[{"text":"N"}]"#, "[]"),
        json(r#"[{"language":"en","text":7}]"#, "[]"),
    ] {
        assert_eq!(text(&bad), Err(PluginProblem::Metadata), "{bad}");
    }
}

// 表示名のリストが空のメタデータと、表示名か解説のどれかの言語の文字が空のメタデータは読めない。
#[test]
fn rejects_metadata_with_no_name_or_with_an_empty_text() {
    for bad in [
        json("[]", "[]"),
        json(&texts(&[("en", "")]), "[]"),
        json(&texts(&[("en", "Star"), ("ja", "")]), "[]"),
        json(&texts(&[("en", "Star")]), &texts(&[("en", "")])),
        json(
            &texts(&[("en", "Star")]),
            &texts(&[("en", "Draws a star."), ("ja", "")]),
        ),
    ] {
        assert_eq!(text(&bad), Err(PluginProblem::Metadata), "{bad}");
    }
}

// 表示名か解説の言語の数が16を超えるメタデータは読めない。16ちょうどは読める。
#[test]
fn rejects_metadata_with_more_texts_than_the_limit() {
    let many = |count: usize| {
        let languages: Vec<String> = (0..count).map(|index| format!("l{index}")).collect();
        let pairs: Vec<(&str, &str)> = languages.iter().map(|tag| (tag.as_str(), "t")).collect();
        texts(&pairs)
    };
    let fits = many(limits::TEXTS);
    let over = many(limits::TEXTS + 1);

    assert!(text(&json(&fits, &fits)).is_ok());
    assert_eq!(text(&json(&over, "[]")), Err(PluginProblem::Metadata));
    assert_eq!(text(&json(&fits, &over)), Err(PluginProblem::Metadata));
}

// 表示名か解説の、言語のタグか文字が1024バイトを超えるメタデータは読めない。上限ちょうどは読める。
#[test]
fn rejects_metadata_longer_than_the_limit() {
    let fits = "n".repeat(limits::TEXT_BYTES);
    let long = "n".repeat(limits::TEXT_BYTES + 1);
    let one = |language: &str, text: &str| texts(&[(language, text)]);

    assert!(text(&json(&one(&fits, &fits), &one(&fits, &fits))).is_ok());
    for bad in [
        json(&one("en", &long), "[]"),
        json(&one(&long, "N"), "[]"),
        json(&one("en", "N"), &one("en", &long)),
        json(&one("en", "N"), &one(&long, "d")),
    ] {
        assert_eq!(text(&bad), Err(PluginProblem::Metadata));
    }
}

// wasmでないバイト列は、メタデータを読めない。
#[test]
fn rejects_bytes_that_are_not_wasm() {
    assert_eq!(read_metadata(b"not wasm"), Err(PluginProblem::Metadata));
    assert_eq!(read_metadata(b""), Err(PluginProblem::Metadata));
}

// コンポーネントの最上位と、入れ子のコンポーネントの中のカスタムセクションは、メタデータとして読まれない。
#[test]
fn reads_only_the_section_of_a_core_module_of_the_component() {
    let section = METADATA.replace('"', "\\\"");
    let top = wat::parse_str(format!(
        r#"(component (@custom "sosuisha:drawing-function" "{section}"))"#
    ))
    .unwrap();
    let nested = wat::parse_str(format!(
        r#"(component (component (core module (@custom "sosuisha:drawing-function" "{section}"))))"#
    ))
    .unwrap();
    let module = wat::parse_str(format!(
        r#"(module (@custom "sosuisha:drawing-function" "{section}"))"#
    ))
    .unwrap();

    assert_eq!(read_metadata(&top), Err(PluginProblem::Metadata));
    assert_eq!(read_metadata(&nested), Err(PluginProblem::Metadata));
    assert_eq!(read_metadata(&module), Err(PluginProblem::Metadata));
}

// UTF-8でない中身は読めない。
#[test]
fn rejects_metadata_that_is_not_utf8() {
    let broken = wat::parse_str(
        r#"(component (core module (@custom "sosuisha:drawing-function" "{\"api_version\":1,\"namespace\":\"example\",\"name\":[{\"language\":\"en\",\"text\":\"\ff\"}],\"description\":[]}")))"#,
    )
    .unwrap();

    assert_eq!(read_metadata(&broken), Err(PluginProblem::Metadata));
}
