use drawing_function_sdk::{Color, Seed, Value, arguments};

use crate::{argument, values};

// 名前で、それぞれの型の値を取り出せる。
#[test]
fn reads_the_value_of_each_type_by_its_name() {
    let values = values(3, 2.5, "dashed");

    assert_eq!(arguments::integer(&values, "count"), Some(3));
    assert_eq!(arguments::float(&values, "scale"), Some(2.5));
    assert_eq!(arguments::choice(&values, "line"), Some("dashed"));
    assert_eq!(arguments::color(&values, "fill"), Color::parse("0a1b2cff"));
    assert_eq!(arguments::seed(&values, "seed"), Some(Seed(42)));
}

// 名前のない引数は、取り出せない。
#[test]
fn reads_nothing_for_a_name_that_is_not_among_the_arguments() {
    let values = values(3, 2.5, "dashed");

    assert_eq!(arguments::integer(&values, "missing"), None);
    assert_eq!(arguments::float(&values, "missing"), None);
    assert_eq!(arguments::choice(&values, "missing"), None);
    assert_eq!(arguments::color(&values, "missing"), None);
    assert_eq!(arguments::seed(&values, "missing"), None);
}

// 型が違う引数は、取り出せない。
#[test]
fn reads_nothing_when_the_value_has_another_type() {
    let values = values(3, 2.5, "dashed");

    assert_eq!(arguments::integer(&values, "scale"), None);
    assert_eq!(arguments::float(&values, "count"), None);
    assert_eq!(arguments::choice(&values, "fill"), None);
    assert_eq!(arguments::color(&values, "line"), None);
    assert_eq!(arguments::seed(&values, "count"), None);
}

// 色の決まりに合わない色の値は、取り出せない。
#[test]
fn reads_no_color_from_a_color_value_that_breaks_the_rule_of_colors() {
    let values = [argument("fill", Value::Color("red".to_string()))];

    assert_eq!(arguments::color(&values, "fill"), None);
}
