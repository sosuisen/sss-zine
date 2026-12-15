use drawing_function_api::limits;
use drawing_function_host::{Metadata, PluginProblem, read_metadata};

use crate::{METADATA, PROBE, plugin};

fn text(metadata: &str) -> Result<Metadata, PluginProblem> {
    read_metadata(&plugin(metadata, ""))
}

// コンポーネントの中のコアモジュールのカスタムセクションから、メタデータが読める。
#[test]
fn reads_the_metadata_of_a_plugin() {
    assert_eq!(
        read_metadata(PROBE),
        Ok(Metadata {
            api_version: 1,
            name: "Probe".to_string(),
            description: "Does what the test asks for.".to_string(),
        })
    );
}

// 表にない項目は無視される。解説は空でもよい。
#[test]
fn ignores_the_keys_that_the_api_does_not_name() {
    let metadata = text(r#"{"api_version":1,"name":"星","description":"","author":"x"}"#);

    assert_eq!(
        metadata,
        Ok(Metadata {
            api_version: 1,
            name: "星".to_string(),
            description: String::new()
        })
    );
}

// 知らないAPIバージョンでも、メタデータは読める。メニューに表示名を出すためである。
#[test]
fn reads_the_metadata_of_an_unknown_api_version() {
    let metadata = text(r#"{"api_version":2,"name":"Next","description":"d"}"#).unwrap();

    assert_eq!((metadata.api_version, metadata.name.as_str()), (2, "Next"));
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

// JSONのオブジェクトでない中身、項目の足りない中身、型の違う中身は読めない。
#[test]
fn rejects_metadata_that_does_not_fit_the_table() {
    for bad in [
        "",
        "star",
        "[1]",
        r#"{"api_version":1,"name":"N"}"#,
        r#"{"api_version":1,"description":""}"#,
        r#"{"name":"N","description":""}"#,
        r#"{"api_version":"1","name":"N","description":""}"#,
        r#"{"api_version":-1,"name":"N","description":""}"#,
        r#"{"api_version":1,"name":7,"description":""}"#,
        r#"{"api_version":1,"name":"","description":""}"#,
    ] {
        assert_eq!(text(bad), Err(PluginProblem::Metadata), "{bad}");
    }
}

// 表示名か解説が長さの上限を超えるメタデータは読めない。上限ちょうどは読める。
#[test]
fn rejects_metadata_longer_than_the_limit() {
    let fits = "n".repeat(limits::TEXT_BYTES);
    let long = "n".repeat(limits::TEXT_BYTES + 1);
    let json = |name: &str, description: &str| {
        format!(r#"{{"api_version":1,"name":"{name}","description":"{description}"}}"#)
    };

    assert!(text(&json(&fits, &fits)).is_ok());
    assert_eq!(text(&json(&long, "")), Err(PluginProblem::Metadata));
    assert_eq!(text(&json("N", &long)), Err(PluginProblem::Metadata));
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
        r#"(component (core module (@custom "sosuisha:drawing-function" "{\"api_version\":1,\"name\":\"\ff\",\"description\":\"\"}")))"#,
    )
    .unwrap();

    assert_eq!(read_metadata(&broken), Err(PluginProblem::Metadata));
}
