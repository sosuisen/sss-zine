use drawing_function_sdk::Text;
use drawing_function_sdk::metadata::{bytes, check, length};

fn text(name: &[Text], description: &[Text]) -> String {
    const LENGTH: usize = 1024;
    let length = length("example", name, description);
    assert!(length <= LENGTH);
    let all = bytes::<LENGTH>("example", name, description);
    assert!(all[length..].iter().all(|byte| *byte == 0));
    String::from_utf8(all[..length].to_vec()).unwrap()
}

const STAR: &[Text] = &[Text::new("en", "Star"), Text::new("ja", "星")];
const DRAWS: &[Text] = &[
    Text::new("en", "Draws a star."),
    Text::new("ja", "星を描きます。"),
];

// メタデータは、APIバージョンと、言語のタグと文字の組の配列の表示名と解説を持つJSONである。
#[test]
fn the_metadata_is_json_with_the_api_version_and_lists_of_texts_for_the_name_and_the_description() {
    assert_eq!(
        text(STAR, DRAWS),
        concat!(
            r#"{"api_version":1,"namespace":"example","#,
            r#""name":[{"language":"en","text":"Star"},{"language":"ja","text":"星"}],"#,
            r#""description":[{"language":"en","text":"Draws a star."},"#,
            r#"{"language":"ja","text":"星を描きます。"}]}"#,
        )
    );
}

// メタデータは、APIバージョンのあとに、名前空間を持つ。
#[test]
fn the_metadata_has_the_namespace_after_the_api_version() {
    const LENGTH: usize = length("sosuisen", STAR, &[]);
    const BYTES: [u8; LENGTH] = bytes("sosuisen", STAR, &[]);

    assert_eq!(
        str::from_utf8(&BYTES).unwrap(),
        concat!(
            r#"{"api_version":1,"namespace":"sosuisen","#,
            r#""name":[{"language":"en","text":"Star"},{"language":"ja","text":"星"}],"#,
            r#""description":[]}"#,
        )
    );
}

// 表示名と解説が空の配列でも、メタデータになる。
#[test]
fn an_empty_name_and_an_empty_description_still_make_metadata() {
    assert_eq!(
        text(&[], &[]),
        r#"{"api_version":1,"namespace":"example","name":[],"description":[]}"#
    );
}

// 引用符と逆斜線は、タグでも文字でも、JSONの決まりでエスケープされる。
#[test]
fn quotes_and_backslashes_are_escaped_as_json_asks() {
    assert_eq!(
        text(&[Text::new("e\"n", r#"a"b"#)], &[Text::new("e\\n", r"c\d")]),
        concat!(
            r#"{"api_version":1,"namespace":"example","name":[{"language":"e\"n","text":"a\"b"}],"#,
            r#""description":[{"language":"e\\n","text":"c\\d"}]}"#,
        )
    );
}

// 制御文字は、\u00XXの形でエスケープされる。
#[test]
fn control_characters_are_escaped_in_the_u00xx_form() {
    assert_eq!(
        text(
            &[Text::new("en", "a\nb")],
            &[Text::new("en", "\u{0}\u{1f}\u{20}")]
        ),
        concat!(
            r#"{"api_version":1,"namespace":"example","name":[{"language":"en","text":"a\u000ab"}],"#,
            r#""description":[{"language":"en","text":"\u0000\u001f "}]}"#,
        )
    );
}

// ちょうどの長さの配列にも書ける。
#[test]
fn fills_an_array_of_the_exact_length() {
    const NAME: &[Text] = &[Text::new("en", "a\"\n")];
    const DESCRIPTION: &[Text] = &[Text::new("ja", "説明")];
    const LENGTH: usize = length("example", NAME, DESCRIPTION);
    const BYTES: [u8; LENGTH] = bytes("example", NAME, DESCRIPTION);

    assert_eq!(
        str::from_utf8(&BYTES).unwrap(),
        concat!(
            r#"{"api_version":1,"namespace":"example","name":[{"language":"en","text":"a\"\u000a"}],"#,
            r#""description":[{"language":"ja","text":"説明"}]}"#,
        )
    );
}

fn many(count: usize) -> Vec<Text> {
    let tags: &'static [String] = Vec::leak((0..count).map(|index| format!("l{index}")).collect());
    tags.iter().map(|tag| Text::new(tag, "t")).collect()
}

fn long(bytes: usize) -> &'static str {
    String::leak("a".repeat(bytes))
}

// 決まりに合う名前空間、表示名、解説、プラグインバージョンは、確かめを通る。空の解説、16の言語、上限ちょうどの長さも通る。
#[test]
fn a_namespace_a_name_a_description_and_a_plugin_version_that_fit_the_rules_pass_the_check() {
    check("example", STAR, &[], 1);
    check("example", STAR, DRAWS, u32::MAX);
    check("example", &many(16), &many(16), 1);
    let fits = [Text::new(long(1024), long(1024))];
    check("example", &fits, &fits, 1);
}

// 空の表示名の配列は、確かめで止まる。
#[test]
#[should_panic(expected = "name")]
fn an_empty_name_stops_at_the_check() {
    check("example", &[], &[], 1);
}

// 表示名のどれかの言語の文字が空なら、確かめで止まる。
#[test]
#[should_panic(expected = "name")]
fn an_empty_text_of_the_name_stops_at_the_check() {
    check(
        "example",
        &[Text::new("en", "Star"), Text::new("ja", "")],
        &[],
        1,
    );
}

// 解説のどれかの言語の文字が空なら、確かめで止まる。
#[test]
#[should_panic(expected = "description")]
fn an_empty_text_of_the_description_stops_at_the_check() {
    check("example", STAR, &[Text::new("en", "")], 1);
}

// 16を超える言語の表示名は、確かめで止まる。
#[test]
#[should_panic(expected = "name")]
fn a_name_in_more_than_16_languages_stops_at_the_check() {
    check("example", &many(17), &[], 1);
}

// 16を超える言語の解説は、確かめで止まる。
#[test]
#[should_panic(expected = "description")]
fn a_description_in_more_than_16_languages_stops_at_the_check() {
    check("example", STAR, &many(17), 1);
}

// 1024バイトを超える表示名の文字は、確かめで止まる。
#[test]
#[should_panic(expected = "name")]
fn a_name_longer_than_1024_bytes_stops_at_the_check() {
    check("example", &[Text::new("en", long(1025))], &[], 1);
}

// 1024バイトを超える表示名の言語のタグは、確かめで止まる。
#[test]
#[should_panic(expected = "name")]
fn a_language_tag_of_the_name_longer_than_1024_bytes_stops_at_the_check() {
    check("example", &[Text::new(long(1025), "Star")], &[], 1);
}

// 1024バイトを超える解説の文字は、確かめで止まる。
#[test]
#[should_panic(expected = "description")]
fn a_description_longer_than_1024_bytes_stops_at_the_check() {
    check("example", STAR, &[Text::new("en", long(1025))], 1);
}

// 1024バイトを超える解説の言語のタグは、確かめで止まる。
#[test]
#[should_panic(expected = "description")]
fn a_language_tag_of_the_description_longer_than_1024_bytes_stops_at_the_check() {
    check("example", STAR, &[Text::new(long(1025), "d")], 1);
}

// プラグインバージョンの0は、確かめで止まる。
#[test]
#[should_panic(expected = "plugin version")]
fn the_plugin_version_zero_stops_at_the_check() {
    check("example", STAR, &[], 0);
}

// 値の決まりに合わない名前空間は、確かめで止まる。
#[test]
#[should_panic(expected = "namespace")]
fn a_namespace_that_breaks_the_rule_stops_at_the_check() {
    check("Sosuisen", STAR, &[], 1);
}
