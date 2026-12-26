use drawing_function_api::check_usage;
use drawing_function_sdk::call;
use drawing_function_sdk::{
    Arguments, Choice, ChoiceItem, Color, Draw, Field, FieldType, Invalid, Localized, Seed, Text,
    UsageInfo, ValidationError, Value, export,
};

use crate::argument;
use crate::sample::{self, Sample};

#[derive(Arguments)]
#[drawing_function(
    namespace = "example",
    name = "星",
    description = "頂点の数を選べる星を描きます。",
    plugin_version = 1
)]
struct Star {
    #[field(label = "頂点の数", min = 3, max = 20, default = 5)]
    points: i32,
    #[field(label = "線", default = Line::Solid)]
    line: Line,
    #[field(label = "色", default = "ffcc00")]
    fill: Color,
    #[field(label = "ゆらぎ")]
    seed: Seed,
}

#[derive(Choice)]
enum Line {
    #[label("実線")]
    Solid,
    #[label("破線")]
    Dashed,
}

impl Draw for Star {
    fn draw(&self) -> Result<String, Invalid> {
        if matches!(self.line, Line::Dashed) && self.points > 10 {
            return Err(Invalid::field(Self::FIELD.points, "破線では10までです。"));
        }
        Ok(format!(
            "{} {} {} {}",
            self.points,
            self.line.value(),
            self.fill.hex(),
            self.seed.0
        ))
    }
}

export!(Star);

fn field(name: &str, label: &str, field_type: FieldType) -> Field {
    Field {
        name: name.to_string(),
        label: vec![Localized::new("en", label)],
        field_type,
    }
}

fn items(pairs: &[(&str, &str)]) -> Vec<ChoiceItem> {
    pairs
        .iter()
        .map(|(value, label)| ChoiceItem {
            value: value.to_string(),
            label: vec![Localized::new("en", label)],
        })
        .collect()
}

// ADRの例のとおりに書いた描画関数は、属性に書いた名前、解説、プラグインバージョンと、構造体に書いた順のフィールドを持つ。名前はRustのフィールドの名前、選択の値は列挙子の名前のままで、ゆらぎには既定値がない。
#[test]
fn the_example_of_the_adr_has_its_attributes_and_the_fields_in_the_order_of_the_struct() {
    assert_eq!(
        Star::fields(),
        [
            field(
                "points",
                "頂点の数",
                FieldType::Integer {
                    min: 3,
                    max: 20,
                    default: 5
                }
            ),
            field(
                "line",
                "線",
                FieldType::Choice {
                    items: items(&[("Solid", "実線"), ("Dashed", "破線")]),
                    default: "Solid".to_string(),
                }
            ),
            field(
                "fill",
                "色",
                FieldType::Color {
                    default: "ffcc00".to_string()
                }
            ),
            field("seed", "ゆらぎ", FieldType::Seed { default: None }),
        ]
    );
    assert_eq!(
        (Star::NAME, Star::DESCRIPTION, Star::PLUGIN_VERSION),
        (
            &[Text::new("en", "星")][..],
            &[Text::new("en", "頂点の数を選べる星を描きます。")][..],
            1
        )
    );
}

// ADRの例のフィールドは、APIの確かめを通る。
#[test]
fn the_fields_of_the_example_of_the_adr_pass_the_check_of_the_api() {
    let usage = UsageInfo {
        plugin_version: Star::PLUGIN_VERSION,
        fields: Star::fields(),
    };

    assert_eq!(check_usage(&usage, None), Ok(()));
}

// ADRの例の描画関数は、値の入った構造体として引数を受け取り、描く。
#[test]
fn the_example_of_the_adr_draws_from_the_values_in_the_struct() {
    let values = [
        argument("points", Value::Integer(12)),
        argument("line", Value::Choice("Solid".to_string())),
        argument("fill", Value::Color("0A1b2c".to_string())),
        argument("seed", Value::Seed(42)),
    ];

    assert_eq!(
        call::draw::<Star>(1, &values, None),
        Ok("12 Solid 0a1b2c 42".to_string())
    );
}

// ADRの例の描画関数が、型つきの名前で返したエラーは、フィールドの名前を持つ。
#[test]
fn an_error_named_by_the_typed_name_holds_the_name_of_the_field() {
    let values = [
        argument("points", Value::Integer(12)),
        argument("line", Value::Choice("Dashed".to_string())),
        argument("fill", Value::Color("0a1b2c".to_string())),
        argument("seed", Value::Seed(42)),
    ];

    assert_eq!(
        call::draw::<Star>(1, &values, None),
        Err(call::Refusal::Invalid(vec![ValidationError {
            name: "points".to_string(),
            message: vec![Localized::new("en", "破線では10までです。")],
        }]))
    );
}

fn both(english: &str, japanese: &str) -> Vec<Localized> {
    vec![
        Localized::new("en", english),
        Localized::new("ja", japanese),
    ]
}

fn translated(name: &str, label: Vec<Localized>, field_type: FieldType) -> Field {
    Field {
        name: name.to_string(),
        label,
        field_type,
    }
}

// 見本のフィールドは、属性で指定した名前と値を使う。指定のない列挙子は、名前の大文字と小文字を変えずに値にする。ラベルは、英語と日本語の文字を持つ。
#[test]
fn the_sample_uses_the_given_names_and_values_and_keeps_the_case_of_the_others() {
    let item = |value: &str, english: &str, japanese: &str| ChoiceItem {
        value: value.to_string(),
        label: both(english, japanese),
    };
    assert_eq!(
        Sample::fields(),
        [
            translated(
                "count",
                both("Count", "数"),
                FieldType::Integer {
                    min: 1,
                    max: 20,
                    default: 5
                }
            ),
            translated(
                "scale",
                both("Scale", "倍率"),
                FieldType::Float {
                    min: 0.0,
                    max: 4.0,
                    default: 1.5
                }
            ),
            translated(
                "line",
                both("Line", "線"),
                FieldType::Choice {
                    items: vec![
                        item("solid", "Solid", "実線"),
                        item("dashed", "Dashed", "破線"),
                        item("Dotted", "Dotted", "点線"),
                    ],
                    default: "solid".to_string(),
                }
            ),
            translated(
                "fill",
                both("Fill", "色"),
                FieldType::Color {
                    default: "ffcc00".to_string()
                }
            ),
            translated(
                "seed",
                both("Seed", "ゆらぎ"),
                FieldType::Seed { default: Some(7) }
            ),
        ]
    );
}

// 選択の列挙子と値は、互いに行き来できる。項目にない値は、どの列挙子にもならない。
#[test]
fn a_choice_turns_into_its_value_and_back() {
    for line in [
        sample::Line::Solid,
        sample::Line::Dashed,
        sample::Line::Dotted,
    ] {
        assert_eq!(sample::Line::from_value(line.value()), Some(line));
    }
    assert_eq!(sample::Line::from_value("dotted"), None);
}

#[derive(Arguments)]
#[drawing_function(namespace = "example", name = "生の名前", plugin_version = 1)]
struct Raw {
    #[field(label = "種類", min = -5, max = -1, default = -3)]
    r#type: i32,
    #[field(label = "大きさ", min = -2.5, max = 1, default = 0)]
    size: f64,
}

// 生の識別子のフィールドは、r#を除いた名前で定義され、型つきの名前になり、読み取られる。
#[test]
fn a_raw_identifier_gives_the_name_without_its_prefix() {
    assert_eq!(Raw::fields()[0].name, "type");
    assert_eq!(
        Invalid::field(Raw::FIELD.r#type, "x").errors()[0].name,
        "type"
    );
    let raw = Raw::read(&[
        argument("type", Value::Integer(-2)),
        argument("size", Value::Float(0.5)),
    ])
    .unwrap();
    assert_eq!(raw.r#type, -2);
}

// 解説を省くと、解説は空である。
#[test]
fn a_description_left_out_is_empty() {
    assert!(Raw::DESCRIPTION.is_empty());
}

// 範囲と既定値には、負の数を書け、小数のフィールドには整数も書ける。
#[test]
fn limits_and_defaults_can_be_negative_and_a_float_can_be_written_as_an_integer() {
    assert_eq!(
        Raw::fields()[0].field_type,
        FieldType::Integer {
            min: -5,
            max: -1,
            default: -3
        }
    );
    assert_eq!(
        Raw::fields()[1].field_type,
        FieldType::Float {
            min: -2.5,
            max: 1.0,
            default: 0.0
        }
    );
    let raw = Raw::read(&[
        argument("type", Value::Integer(-2)),
        argument("size", Value::Float(0.5)),
    ])
    .unwrap();
    assert_eq!(raw.size, 0.5);
}
