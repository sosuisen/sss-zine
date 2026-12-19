use drawing_function_api::{ChoiceItem, FieldType, Localized, Value};

fn each_type() -> Vec<FieldType> {
    vec![
        FieldType::Integer {
            min: 3,
            max: 20,
            default: 5,
        },
        FieldType::Float {
            min: 0.5,
            max: 2.0,
            default: 1.0,
        },
        FieldType::Choice {
            items: vec![ChoiceItem {
                value: "round".to_string(),
                label: vec![Localized::new("en", "Round")],
            }],
            default: "round".to_string(),
        },
        FieldType::Color {
            default: "FFD700".to_string(),
        },
        FieldType::Seed { default: Some(7) },
    ]
}

// 5つの型のどれでも、初期値は、フィールドの型と同じケースの値になる。
#[test]
fn the_default_value_has_the_case_of_the_field_type() {
    let defaults: Vec<Value> = each_type()
        .iter()
        .map(|field_type| field_type.default_value(0))
        .collect();

    assert_eq!(
        defaults,
        vec![
            Value::Integer(5),
            Value::Float(1.0),
            Value::Choice("round".to_string()),
            Value::Color("FFD700".to_string()),
            Value::Seed(7),
        ]
    );
}

// 初期値のないseedの初期値は、渡した乱数になる。初期値があれば、乱数は使われない。
#[test]
fn a_seed_without_a_default_takes_the_random_number() {
    assert_eq!(
        FieldType::Seed { default: None }.default_value(42),
        Value::Seed(42)
    );
    assert_eq!(
        FieldType::Seed { default: Some(7) }.default_value(42),
        Value::Seed(7)
    );
}

// フィールドの型と違うケースの値は、どの組み合わせでも受け付けられない。
#[test]
fn a_value_of_another_case_is_not_accepted() {
    let types = each_type();
    for (index, field_type) in types.iter().enumerate() {
        for (other_index, other) in types.iter().enumerate() {
            let value = other.default_value(0);
            assert_eq!(
                field_type.accepts(&value),
                index == other_index,
                "{field_type:?} {value:?}"
            );
        }
    }
}

// 整数は、最小値から最大値までが受け付けられる。
#[test]
fn an_integer_is_accepted_from_the_minimum_to_the_maximum() {
    let integer = FieldType::Integer {
        min: 3,
        max: 20,
        default: 5,
    };

    assert!(!integer.accepts(&Value::Integer(2)));
    assert!(integer.accepts(&Value::Integer(3)));
    assert!(integer.accepts(&Value::Integer(20)));
    assert!(!integer.accepts(&Value::Integer(21)));
}

// 小数は、最小値から最大値までが受け付けられる。NaNは受け付けられない。
#[test]
fn a_float_is_accepted_from_the_minimum_to_the_maximum() {
    let float = FieldType::Float {
        min: 0.5,
        max: 2.0,
        default: 1.0,
    };

    assert!(!float.accepts(&Value::Float(0.49)));
    assert!(float.accepts(&Value::Float(0.5)));
    assert!(float.accepts(&Value::Float(2.0)));
    assert!(!float.accepts(&Value::Float(2.01)));
    assert!(!float.accepts(&Value::Float(f64::NAN)));
}

// 列挙は、項目の値と同じ文字列だけが受け付けられる。大文字と小文字を区別する。
#[test]
fn a_choice_is_accepted_only_when_it_is_the_value_of_an_item() {
    let choice = &each_type()[2];

    assert!(choice.accepts(&Value::Choice("round".to_string())));
    assert!(!choice.accepts(&Value::Choice("Round".to_string())));
    assert!(!choice.accepts(&Value::Choice("sharp".to_string())));
}

// colorは、16進数6桁だけが受け付けられる。大文字と小文字を区別しない。不透明度を足した8桁は受け付けられない。
#[test]
fn a_color_is_accepted_only_as_six_hex_digits() {
    let color = FieldType::Color {
        default: "000000".to_string(),
    };

    assert!(color.accepts(&Value::Color("ffd7AB".to_string())));
    for bad in ["FFD70", "FFD7000", "FFD700FF", "FFD70G", "#FFD70"] {
        assert!(!color.accepts(&Value::Color(bad.to_string())), "{bad}");
    }
}

// seedは、u32のどの値も受け付けられる。
#[test]
fn a_seed_is_accepted_for_every_value() {
    let seed = FieldType::Seed { default: None };

    assert!(seed.accepts(&Value::Seed(0)));
    assert!(seed.accepts(&Value::Seed(u32::MAX)));
}

// 小数は、最大値が無限大でも、有限でない値は受け付けられない。
#[test]
fn a_float_that_is_not_finite_is_never_accepted() {
    let float = FieldType::Float {
        min: f64::NEG_INFINITY,
        max: f64::INFINITY,
        default: 0.0,
    };

    assert!(float.accepts(&Value::Float(1.0)));
    assert!(!float.accepts(&Value::Float(f64::INFINITY)));
    assert!(!float.accepts(&Value::Float(f64::NEG_INFINITY)));
}

// 整数と小数のフィールドは、最小値と最大値を「3 – 20」の形の文字にする。小数は、要る桁だけを出す。
#[test]
fn a_number_field_gives_its_range_as_text() {
    let types = each_type();

    assert_eq!(types[0].range_text().as_deref(), Some("3 – 20"));
    assert_eq!(types[1].range_text().as_deref(), Some("0.5 – 2"));
    let negative = FieldType::Integer {
        min: -10,
        max: -1,
        default: -5,
    };
    assert_eq!(negative.range_text().as_deref(), Some("-10 – -1"));
}

// 選択、色、seedのフィールドには、範囲の文字がない。
#[test]
fn a_field_that_is_no_number_has_no_range_text() {
    for field_type in &each_type()[2..] {
        assert_eq!(field_type.range_text(), None, "{field_type:?}");
    }
}

// 小数は、12文字までなら普通の形で、それより長いときは指数の形で出る。負の0は、0と出る。
#[test]
fn a_long_float_of_a_range_is_written_with_an_exponent() {
    let range = |min: f64, max: f64| {
        FieldType::Float {
            min,
            max,
            default: min,
        }
        .range_text()
    };

    assert_eq!(range(-0.25, 0.000_001).as_deref(), Some("-0.25 – 0.000001"));
    assert_eq!(range(-0.0, 1e21).as_deref(), Some("0 – 1e21"));
    assert_eq!(
        range(123_456_789.12, 123_456_789.125).as_deref(),
        Some("123456789.12 – 1.23456789125e8")
    );
    assert_eq!(
        range(f64::MIN, 1e-300).as_deref(),
        Some("-1.7976931348623157e308 – 1e-300")
    );
}
