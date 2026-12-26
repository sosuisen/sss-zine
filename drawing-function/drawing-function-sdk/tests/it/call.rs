use drawing_function_sdk::call::{self, Refusal};
use drawing_function_sdk::{
    Argument, Arguments, Draw, Field, Frame, Invalid, Localized, Text, UsageInfo, ValidationError,
    Value,
};

use crate::sample::Sample;
use crate::{argument, values};

// バージョンを指定しないusageは、今のプラグインバージョンと、定義したフィールドを返す。
#[test]
fn usage_without_a_version_gives_the_current_plugin_version_and_the_fields() {
    assert_eq!(
        call::usage::<Sample>(None),
        Some(UsageInfo {
            plugin_version: 2,
            fields: Sample::fields(),
        })
    );
}

// 今のプラグインバージョンを指定したusageは、同じものを返す。
#[test]
fn usage_with_the_current_version_gives_the_same() {
    assert_eq!(call::usage::<Sample>(Some(2)), call::usage::<Sample>(None));
}

// 今と違うプラグインバージョンのusageは、何も返さない。
#[test]
fn usage_with_another_version_gives_nothing() {
    assert_eq!(call::usage::<Sample>(Some(1)), None);
    assert_eq!(call::usage::<Sample>(Some(3)), None);
}

// drawは、引数を読んで、描画関数が返したSVGを返す。
#[test]
fn draw_reads_the_arguments_and_gives_the_svg_of_the_drawing_function() {
    let svg = call::draw::<Sample>(2, &values(3, 2.5, "dashed"), None).unwrap();

    assert_eq!(
        svg,
        r##"<svg xmlns="http://www.w3.org/2000/svg" width="30" height="10" viewBox="0 0 30 10"><rect width="30" height="10" fill="#0a1b2c" data-line="dashed" data-scale="2.5" data-seed="42"/></svg>"##
    );
}

// 今と違うプラグインバージョンのdrawは、互換性がないと返す。引数は読まない。
#[test]
fn draw_with_another_version_says_incompatible_without_reading_the_arguments() {
    assert_eq!(
        call::draw::<Sample>(1, &[], None),
        Err(Refusal::Incompatible)
    );
    assert_eq!(
        call::draw::<Sample>(3, &[], None),
        Err(Refusal::Incompatible)
    );
}

// 描画関数が返したバリデーションエラーは、そのまま返る。
#[test]
fn draw_gives_the_validation_errors_of_the_drawing_function_as_they_are() {
    assert_eq!(
        call::draw::<Sample>(2, &values(11, 2.5, "dashed"), None),
        Err(Refusal::Invalid(vec![
            ValidationError {
                name: "count".to_string(),
                message: vec![
                    Localized::new("en", "A dashed line takes 10 at most."),
                    Localized::new("ja", "破線では10までです。"),
                ],
            },
            ValidationError {
                name: "line".to_string(),
                message: vec![
                    Localized::new("en", "Use a solid line above 10."),
                    Localized::new("ja", "数が10を超えるときは実線にします。"),
                ],
            },
        ]))
    );
}

fn refused(values: &[Argument]) -> Vec<(String, bool)> {
    let Err(Refusal::Invalid(errors)) = call::draw::<Sample>(2, values, None) else {
        panic!("the arguments were accepted");
    };
    errors
        .into_iter()
        .map(|error| (error.name, error.message.is_empty()))
        .collect()
}

fn named(names: &[&str]) -> Vec<(String, bool)> {
    names.iter().map(|name| (name.to_string(), false)).collect()
}

// 範囲の外の値は、そのフィールドのエラーになる。描画関数は呼ばれない。
#[test]
fn a_value_outside_the_range_is_an_error_of_that_field() {
    assert_eq!(refused(&values(0, 2.5, "solid")), named(&["count"]));
    assert_eq!(refused(&values(21, 2.5, "solid")), named(&["count"]));
    assert_eq!(refused(&values(3, 4.5, "solid")), named(&["scale"]));
}

// 項目にない選択の値は、そのフィールドのエラーになる。
#[test]
fn a_choice_value_that_is_not_among_the_items_is_an_error_of_that_field() {
    assert_eq!(refused(&values(3, 2.5, "dotted")), named(&["line"]));
}

// 型が違う値は、そのフィールドのエラーになる。
#[test]
fn a_value_of_another_type_is_an_error_of_that_field() {
    let mut values = values(3, 2.5, "solid");
    values[0].value = Value::Float(3.0);

    assert_eq!(refused(&values), named(&["count"]));
}

// 合わない値が2つ以上あれば、フィールドの順に、すべてがエラーになる。
#[test]
fn every_value_that_does_not_fit_is_an_error_in_the_order_of_the_fields() {
    assert_eq!(
        refused(&values(0, 9.0, "dotted")),
        named(&["count", "scale", "line"])
    );
}

// 引数がないフィールドは、そのフィールドのエラーになる。
#[test]
fn a_field_without_an_argument_is_an_error_of_that_field() {
    assert_eq!(
        refused(&[]),
        named(&["count", "scale", "line", "fill", "seed"])
    );
}

// 同じ名前の引数が2つあるフィールドは、そのフィールドのエラーになる。
#[test]
fn a_field_with_two_arguments_is_an_error_of_that_field() {
    let mut values = values(3, 2.5, "solid");
    values.push(argument("count", Value::Integer(4)));

    assert_eq!(refused(&values), named(&["count"]));
}

// どのフィールドの名前でもない引数は、フィールドに結びつかないエラーになる。
#[test]
fn an_argument_with_the_name_of_no_field_is_an_error_of_no_field() {
    let mut values = values(3, 2.5, "solid");
    values.push(argument("extra", Value::Integer(4)));
    values.push(argument("more", Value::Integer(5)));

    assert_eq!(refused(&values), named(&[""]));
}

// 合わない値と、余分な引数があれば、フィールドのエラーの後に、結びつかないエラーが並ぶ。
#[test]
fn the_error_of_no_field_comes_after_the_errors_of_the_fields() {
    let mut values = values(0, 2.5, "solid");
    values.push(argument("extra", Value::Integer(4)));

    assert_eq!(refused(&values), named(&["count", ""]));
}

struct Disagreeing;

impl Arguments for Disagreeing {
    const NAMESPACE: &'static str = "example";
    const NAME: &'static [Text] = &[];
    const DESCRIPTION: &'static [Text] = &[];
    const PLUGIN_VERSION: u32 = 1;

    fn fields() -> Vec<Field> {
        Vec::new()
    }

    fn read(_: &[Argument]) -> Option<Self> {
        None
    }
}

impl Draw for Disagreeing {
    fn draw(&self) -> Result<String, Invalid> {
        Ok("svg".to_string())
    }
}

// フィールドには合うのに読み取れない引数は、フィールドに結びつかないエラーを1件返す。
#[test]
fn arguments_that_fit_the_fields_but_cannot_be_read_give_one_error_of_no_field() {
    let Err(Refusal::Invalid(errors)) = call::draw::<Disagreeing>(1, &[], None) else {
        panic!("the arguments were accepted");
    };

    assert_eq!(errors.len(), 1);
    assert_eq!(errors[0].name, "");
    assert!(!errors[0].message.is_empty());
}

// 決まった名前のDrawingFunctionは、exportに渡した型である。
#[test]
fn the_fixed_name_drawing_function_is_the_exported_type() {
    assert_eq!(
        call::usage::<crate::sample::DrawingFunction>(None),
        call::usage::<Sample>(None)
    );
}

struct NoFields;

impl Arguments for NoFields {
    const NAMESPACE: &'static str = "example";
    const NAME: &'static [Text] = &[];
    const DESCRIPTION: &'static [Text] = &[];
    const PLUGIN_VERSION: u32 = 1;

    fn fields() -> Vec<Field> {
        Vec::new()
    }

    fn read(_: &[Argument]) -> Option<Self> {
        Some(Self)
    }
}

impl Draw for NoFields {
    fn draw(&self) -> Result<String, Invalid> {
        Ok("svg".to_string())
    }
}

// フィールドのない描画関数は、引数なしで描ける。
#[test]
fn a_drawing_function_without_fields_draws_from_no_arguments() {
    assert_eq!(call::draw::<NoFields>(1, &[], None), Ok("svg".to_string()));
}

struct Framed;

impl Arguments for Framed {
    const NAMESPACE: &'static str = "example";
    const NAME: &'static [Text] = &[];
    const DESCRIPTION: &'static [Text] = &[];
    const PLUGIN_VERSION: u32 = 1;

    fn fields() -> Vec<Field> {
        Vec::new()
    }

    fn read(_: &[Argument]) -> Option<Self> {
        Some(Self)
    }
}

impl Draw for Framed {
    fn draw(&self) -> Result<String, Invalid> {
        Ok("no frame".to_string())
    }

    fn draw_in_frame(&self, frame: Frame) -> Result<String, Invalid> {
        Ok(format!(
            "{} {} {}",
            frame.width(),
            frame.height(),
            frame.aspect_ratio()
        ))
    }
}

// 枠の大きさがあれば、drawは描画関数のdraw_in_frameを、その幅と高さと比で呼ぶ。
#[test]
fn draw_with_a_frame_size_calls_draw_in_frame_with_its_width_height_and_ratio() {
    assert_eq!(
        call::draw::<Framed>(1, &[], Frame::new(300., 200.)),
        Ok("300 200 1.5".to_string())
    );
}

// 枠の大きさがなければ、drawは描画関数のdrawを呼ぶ。
#[test]
fn draw_without_a_frame_size_calls_draw() {
    assert_eq!(
        call::draw::<Framed>(1, &[], None),
        Ok("no frame".to_string())
    );
}

// draw_in_frameを書かない描画関数は、枠の大きさがあっても、drawで描く。
#[test]
fn a_drawing_function_without_draw_in_frame_draws_with_draw_in_a_frame() {
    assert_eq!(
        call::draw::<NoFields>(1, &[], Frame::new(16384., 1.)),
        Ok("svg".to_string())
    );
}

// SDKが返す値のエラーの文は、英語と日本語の文字を持つ。
#[test]
fn the_errors_of_the_sdk_have_english_and_japanese_texts() {
    let Err(Refusal::Invalid(errors)) = call::draw::<Sample>(2, &values(0, 2.5, "solid"), None)
    else {
        panic!("the arguments were accepted");
    };

    let languages: Vec<&str> = errors[0]
        .message
        .iter()
        .map(|text| text.language.as_str())
        .collect();
    assert_eq!(languages, ["en", "ja"]);
}
