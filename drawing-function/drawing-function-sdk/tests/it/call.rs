use drawing_function_sdk::call::{self, Refusal};
use drawing_function_sdk::{Argument, Arguments, Draw, Field, Invalid, UsageInfo, ValidationError};

use crate::sample::Sample;
use crate::values;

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
    let svg = call::draw::<Sample>(2, &values(3, 2.5, "dashed")).unwrap();

    assert_eq!(
        svg,
        r##"<svg xmlns="http://www.w3.org/2000/svg" width="30" height="10" viewBox="0 0 30 10"><rect width="30" height="10" fill="#0a1b2cff" data-line="dashed" data-scale="2.5" data-seed="42"/></svg>"##
    );
}

// 今と違うプラグインバージョンのdrawは、互換性がないと返す。引数は読まない。
#[test]
fn draw_with_another_version_says_incompatible_without_reading_the_arguments() {
    assert_eq!(call::draw::<Sample>(1, &[]), Err(Refusal::Incompatible));
    assert_eq!(call::draw::<Sample>(3, &[]), Err(Refusal::Incompatible));
}

// 描画関数が返したバリデーションエラーは、そのまま返る。
#[test]
fn draw_gives_the_validation_errors_of_the_drawing_function_as_they_are() {
    assert_eq!(
        call::draw::<Sample>(2, &values(11, 2.5, "dashed")),
        Err(Refusal::Invalid(vec![
            ValidationError {
                name: "count".to_string(),
                message: "破線では10までです。".to_string(),
            },
            ValidationError {
                name: "line".to_string(),
                message: "数が10を超えるときは実線にします。".to_string(),
            },
        ]))
    );
}

// 引数がフィールドに合わないときは、フィールドに結びつかないエラーを1件返す。
#[test]
fn draw_gives_one_error_of_no_field_when_the_arguments_do_not_fit_the_fields() {
    let Err(Refusal::Invalid(errors)) = call::draw::<Sample>(2, &[]) else {
        panic!("the arguments were accepted");
    };

    assert_eq!(errors.len(), 1);
    assert_eq!(errors[0].name, "");
    assert!(!errors[0].message.is_empty());
}

struct Unversioned;

impl Arguments for Unversioned {
    const NAME: &'static str = "";
    const DESCRIPTION: &'static str = "";
    const PLUGIN_VERSION: u32 = 1;

    fn fields() -> Vec<Field> {
        Vec::new()
    }

    fn read(_: &[Argument]) -> Option<Self> {
        Some(Self)
    }
}

impl Draw for Unversioned {
    fn draw(&self) -> Result<String, Invalid> {
        Ok("svg".to_string())
    }
}

// フィールドのない描画関数は、引数なしで描ける。
#[test]
fn a_drawing_function_without_fields_draws_from_no_arguments() {
    assert_eq!(call::draw::<Unversioned>(1, &[]), Ok("svg".to_string()));
}
