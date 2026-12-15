use drawing_function_sdk::metadata::{bytes, check, length};

fn text(name: &str, description: &str) -> String {
    const LENGTH: usize = 512;
    let length = length(name, description);
    assert!(length <= LENGTH);
    let all = bytes::<LENGTH>(name, description);
    assert!(all[length..].iter().all(|byte| *byte == 0));
    String::from_utf8(all[..length].to_vec()).unwrap()
}

// メタデータは、APIバージョン、表示名、解説を持つJSONである。
#[test]
fn the_metadata_is_json_with_the_api_version_the_name_and_the_description() {
    assert_eq!(
        text("星", "星を描きます。"),
        r#"{"api_version":1,"name":"星","description":"星を描きます。"}"#
    );
}

// 表示名と解説が空でも、メタデータになる。
#[test]
fn an_empty_name_and_an_empty_description_still_make_metadata() {
    assert_eq!(
        text("", ""),
        r#"{"api_version":1,"name":"","description":""}"#
    );
}

// 引用符と逆斜線は、JSONの決まりでエスケープされる。
#[test]
fn quotes_and_backslashes_are_escaped_as_json_asks() {
    assert_eq!(
        text(r#"a"b"#, r"c\d"),
        r#"{"api_version":1,"name":"a\"b","description":"c\\d"}"#
    );
}

// 制御文字は、\u00XXの形でエスケープされる。
#[test]
fn control_characters_are_escaped_in_the_u00xx_form() {
    assert_eq!(
        text("a\nb", "\u{0}\u{1f}\u{20}"),
        r#"{"api_version":1,"name":"a\u000ab","description":"\u0000\u001f "}"#
    );
}

// ちょうどの長さの配列にも書ける。
#[test]
fn fills_an_array_of_the_exact_length() {
    const NAME: &str = "a\"\n";
    const LENGTH: usize = length(NAME, "説明");
    const BYTES: [u8; LENGTH] = bytes(NAME, "説明");

    assert_eq!(
        str::from_utf8(&BYTES).unwrap(),
        r#"{"api_version":1,"name":"a\"\u000a","description":"説明"}"#
    );
}

// 決まりに合う表示名、解説、プラグインバージョンは、確かめを通る。上限ちょうどの長さも通る。
#[test]
fn a_name_a_description_and_a_plugin_version_that_fit_the_rules_pass_the_check() {
    check("星", "", 1);
    check(&"a".repeat(1024), &"b".repeat(1024), u32::MAX);
}

// 空の表示名は、確かめで止まる。
#[test]
#[should_panic(expected = "name")]
fn an_empty_name_stops_at_the_check() {
    check("", "", 1);
}

// 1024バイトを超える表示名は、確かめで止まる。
#[test]
#[should_panic(expected = "name")]
fn a_name_longer_than_1024_bytes_stops_at_the_check() {
    check(&"a".repeat(1025), "", 1);
}

// 1024バイトを超える解説は、確かめで止まる。
#[test]
#[should_panic(expected = "description")]
fn a_description_longer_than_1024_bytes_stops_at_the_check() {
    check("a", &"b".repeat(1025), 1);
}

// プラグインバージョンの0は、確かめで止まる。
#[test]
#[should_panic(expected = "plugin version")]
fn the_plugin_version_zero_stops_at_the_check() {
    check("a", "", 0);
}
