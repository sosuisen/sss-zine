use drawing_function_api::{Argument, Value};

use crate::host_with_probe;

const EXPECTED_FLOATS: &str = include_str!("../expected/floats.svg");

fn draw(mode: &str) -> String {
    let arguments = [
        Argument {
            name: "mode".to_string(),
            value: Value::Choice(mode.to_string()),
        },
        Argument {
            name: "points".to_string(),
            value: Value::Integer(20),
        },
        Argument {
            name: "ratio".to_string(),
            value: Value::Float(0.37),
        },
    ];
    host_with_probe()
        .draw("probe.wasm", 1, &arguments)
        .unwrap()
        .svg
}

// プラグインの中で生まれたNaNは、どの機械でも同じビットの並びになる。
#[test]
fn a_nan_made_in_a_plugin_has_the_same_bits_on_every_machine() {
    let canonical = "7ff8000000000000";

    assert_eq!(
        draw("nan"),
        format!(
            r#"<svg xmlns="http://www.w3.org/2000/svg" width="1" height="1"><!-- {canonical} {canonical} {canonical} --></svg>"#
        )
    );
}

// 小数の計算（三角関数、平方根、べき乗、指数、対数）の結果は、どの機械でも、コミットしてある結果と1ビットも違わない。
#[test]
fn float_results_are_the_same_on_every_machine() {
    assert_eq!(draw("floats"), EXPECTED_FLOATS.trim_end());
}

// コミットしてある小数の計算の結果は、テスト用のプラグインから作り直せる。ふだんは回さない。
#[test]
#[ignore = "rewrites the committed result"]
fn rewrites_the_expected_floats() {
    let path = concat!(env!("CARGO_MANIFEST_DIR"), "/tests/expected/floats.svg");
    std::fs::write(path, draw("floats") + "\n").unwrap();
}
