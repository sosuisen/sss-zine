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
