use drawing_function_sdk::metadata::{bytes, length};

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
