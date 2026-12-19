use drawing_function_sdk::{Invalid, Localized, ValidationError};

use crate::sample::Sample;

fn error(name: &str, message: &str) -> ValidationError {
    ValidationError {
        name: name.to_string(),
        message: vec![Localized::new("en", message)],
    }
}

// フィールドのエラーは、フィールドの名前と文を持つ。名前は、属性で指定した名前である。
#[test]
fn an_error_of_a_field_holds_the_name_of_the_field_and_the_message() {
    assert_eq!(
        Invalid::field(Sample::FIELD.points, "多すぎます。").errors(),
        [error("count", "多すぎます。")]
    );
}

// フィールドに結びつかないエラーは、名前が空である。
#[test]
fn an_error_of_no_field_has_an_empty_name() {
    assert_eq!(
        Invalid::general("描けません。").errors(),
        [error("", "描けません。")]
    );
}

// エラーをつなぐと、つないだ順に並ぶ。
#[test]
fn joined_errors_stay_in_the_order_of_joining() {
    let invalid = Invalid::field(Sample::FIELD.scale, "1")
        .and(Invalid::general("2"))
        .and(Invalid::field(Sample::FIELD.fill, "3"));

    assert_eq!(
        invalid.errors(),
        [error("scale", "1"), error("", "2"), error("fill", "3")]
    );
}
