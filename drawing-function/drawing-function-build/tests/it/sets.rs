use drawing_function_api::{Argument, ChoiceItem, Field, FieldType, Localized, Value};
use drawing_function_build::{argument_sets, frame_sizes};

fn field(name: &str, field_type: FieldType) -> Field {
    Field {
        name: name.to_string(),
        label: vec![Localized::new("en", name)],
        field_type,
    }
}

fn item(value: &str) -> ChoiceItem {
    ChoiceItem {
        value: value.to_string(),
        label: vec![Localized::new("en", value)],
    }
}

fn fields() -> Vec<Field> {
    vec![
        field(
            "count",
            FieldType::Integer {
                min: 1,
                max: 9,
                default: 5,
            },
        ),
        field(
            "scale",
            FieldType::Float {
                min: 0.5,
                max: 4.0,
                default: 1.5,
            },
        ),
        field(
            "line",
            FieldType::Choice {
                items: vec![item("solid"), item("dashed"), item("dotted")],
                default: "dashed".to_string(),
            },
        ),
        field(
            "fill",
            FieldType::Color {
                default: "ffcc00".to_string(),
            },
        ),
        field("seed", FieldType::Seed { default: Some(7) }),
        field("noise", FieldType::Seed { default: None }),
    ]
}

fn set(count: i32, scale: f64, line: &str) -> Vec<Argument> {
    [
        ("count", Value::Integer(count)),
        ("scale", Value::Float(scale)),
        ("line", Value::Choice(line.to_string())),
        ("fill", Value::Color("ffcc00".to_string())),
        ("seed", Value::Seed(7)),
        ("noise", Value::Seed(0)),
    ]
    .into_iter()
    .map(|(name, value)| Argument {
        name: name.to_string(),
        value,
    })
    .collect()
}

// 最初の組は、すべての引数が既定値である。既定値のないseedは0になる。
#[test]
fn the_first_set_has_the_default_of_every_field_and_zero_for_a_seed_without_a_default() {
    assert_eq!(argument_sets(&fields())[0], set(5, 1.5, "dashed"));
}

// 残りの組は、フィールドの順に、1つの引数だけを変える。整数と小数は最小と最大、選択はすべての項目である。
#[test]
fn the_other_sets_change_one_argument_each_in_the_order_of_the_fields() {
    assert_eq!(
        argument_sets(&fields())[1..],
        [
            set(1, 1.5, "dashed"),
            set(9, 1.5, "dashed"),
            set(5, 0.5, "dashed"),
            set(5, 4.0, "dashed"),
            set(5, 1.5, "solid"),
            set(5, 1.5, "dashed"),
            set(5, 1.5, "dotted"),
        ]
    );
}

// フィールドのない描画関数の組は、空の組が1つである。
#[test]
fn a_drawing_function_without_fields_has_one_empty_set() {
    assert_eq!(argument_sets(&[]), [Vec::new()]);
}

// 枠の大きさの確かめは、幅と高さが1か16384である4つの組で描く。
#[test]
fn the_frame_sizes_of_the_check_are_the_four_corners_of_the_range() {
    let sizes: Vec<(f64, f64)> = frame_sizes()
        .iter()
        .map(|frame| (frame.width(), frame.height()))
        .collect();

    assert_eq!(
        sizes,
        [(1., 1.), (16384., 1.), (1., 16384.), (16384., 16384.)]
    );
}
