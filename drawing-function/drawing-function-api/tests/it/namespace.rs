use drawing_function_api::{is_namespace, limits};

// 小文字、数字、「-」でできた、1文字から39文字の文字は、名前空間である。
#[test]
fn lower_case_letters_digits_and_hyphens_of_1_to_39_bytes_are_a_namespace() {
    assert!(is_namespace("sosuisen"));
    assert!(is_namespace("a"));
    assert!(is_namespace("0"));
    assert!(is_namespace("a-b--c9"));
    assert!(is_namespace(&"a".repeat(39)));
}

// 名前空間の長さの上限は、APIの文書の値と同じである。
#[test]
fn the_limit_of_a_namespace_is_the_value_of_the_api_document() {
    assert_eq!(limits::NAMESPACE_BYTES, 39);
}

// 空の文字と、40文字以上の文字は、名前空間でない。
#[test]
fn an_empty_text_and_a_text_of_40_bytes_are_not_a_namespace() {
    assert!(!is_namespace(""));
    assert!(!is_namespace(&"a".repeat(40)));
}

// 大文字、「_」、「.」、ASCIIでない文字を含む文字は、名前空間でない。
#[test]
fn a_text_with_another_character_is_not_a_namespace() {
    assert!(!is_namespace("Sosuisen"));
    assert!(!is_namespace("sosuiseN"));
    assert!(!is_namespace("so_suisen"));
    assert!(!is_namespace("so.suisen"));
    assert!(!is_namespace("so suisen"));
    assert!(!is_namespace("so/suisen"));
    assert!(!is_namespace("双"));
    assert!(!is_namespace("a{"));
    assert!(!is_namespace("a`"));
    assert!(!is_namespace("a:"));
}

// 「-」で始まる文字と、「-」で終わる文字は、名前空間でない。
#[test]
fn a_text_that_starts_or_ends_with_a_hyphen_is_not_a_namespace() {
    assert!(!is_namespace("-sosuisen"));
    assert!(!is_namespace("sosuisen-"));
    assert!(!is_namespace("-"));
}
