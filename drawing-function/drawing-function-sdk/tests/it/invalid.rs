use drawing_function_sdk::{Invalid, Localized, Message, ValidationError};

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

// エラーの文は、英語と日本語の文字を、書いた順に持てる。同じ言語を2回書くと、後の文字に置き換わる。
#[test]
fn a_message_holds_english_and_japanese_texts_in_the_order_written() {
    let message = Message::new().ja("仮").en("Too many.").ja("多すぎます。");

    assert_eq!(
        Invalid::field(Sample::FIELD.points, message).errors(),
        [ValidationError {
            name: "count".to_string(),
            message: vec![
                Localized::new("ja", "多すぎます。"),
                Localized::new("en", "Too many."),
            ],
        }]
    );
}

// 文字だけを渡したエラーの文は、英語の文字である。言語を1つも書かない文は、文字を持たない。
#[test]
fn a_plain_text_is_english_and_an_empty_message_has_no_text() {
    assert_eq!(
        Invalid::general("Too many.").errors()[0].message,
        [Localized::new("en", "Too many.")]
    );
    assert_eq!(Invalid::general(Message::new()).errors()[0].message, []);
}

// 組み立てた文字列（`String`と`&String`）も、英語の文として受け取る。
#[test]
fn built_strings_are_english_messages() {
    let count = 3;
    let text = format!("At most {count}.");
    let borrowed = Invalid::field(Sample::FIELD.points, &text);
    let owned = Invalid::general(text);

    for invalid in [owned, borrowed] {
        assert_eq!(
            invalid.errors()[0].message,
            [Localized::new("en", "At most 3.")]
        );
    }
}
