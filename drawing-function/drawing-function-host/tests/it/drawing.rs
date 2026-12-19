use drawing_function_api::{
    Argument, FrameSize, Localized, SvgProblem, SvgSize, ValidationError, Value,
};
use drawing_function_host::{DrawFailure, Drawing, Host};

use crate::host_with_probe;

fn arguments(mode: &str, points: i32) -> Vec<Argument> {
    vec![
        Argument {
            name: "mode".to_string(),
            value: Value::Choice(mode.to_string()),
        },
        Argument {
            name: "points".to_string(),
            value: Value::Integer(points),
        },
        Argument {
            name: "seed".to_string(),
            value: Value::Seed(7),
        },
    ]
}

fn draw(mode: &str) -> Result<Drawing, DrawFailure> {
    host_with_probe().draw("probe.wasm", 1, &arguments(mode, 5), None)
}

// drawは、SVGと、そのルートの幅と高さを返す。
#[test]
fn draw_returns_the_svg_and_its_size() {
    let drawing = draw("star").unwrap();

    assert!(drawing.svg.starts_with("<svg "));
    assert!(drawing.svg.contains("M100.000,0.000 L123.511,67.639 "));
    assert_eq!(
        drawing.size,
        SvgSize {
            width: 200.0,
            height: 200.0
        }
    );
}

// drawは、SVGの描く量も返す。星のSVGは、ルートとパスの2である。
#[test]
fn draw_returns_the_drawing_amount_of_the_svg() {
    assert_eq!(draw("star").unwrap().amount, 2);
}

// drawは、引数の値をプラグインに渡す。同じ引数からは、同じSVGが返る。
#[test]
fn draw_passes_the_arguments_to_the_plugin() {
    let host = host_with_probe();
    let corners = |points: i32| {
        let drawing = host
            .draw("probe.wasm", 1, &arguments("star", points), None)
            .unwrap();
        drawing.svg.matches(" L").count() + 1
    };

    assert_eq!(corners(5), 10);
    assert_eq!(corners(7), 14);
    assert_eq!(
        host.draw("probe.wasm", 1, &arguments("star", 7), None),
        host.draw("probe.wasm", 1, &arguments("star", 7), None)
    );
}

// drawは、呼び出しのたびにインスタンスを作り直す。プラグインは、前の呼び出しの状態を読めない。
#[test]
fn draw_starts_from_a_fresh_instance_every_time() {
    let host = host_with_probe();
    let calls = || {
        host.draw("probe.wasm", 1, &arguments("calls", 5), None)
            .unwrap()
            .size
            .width
    };

    assert_eq!((calls(), calls()), (1.0, 1.0));
}

// プラグインが互換性がないと返した版は、互換性がないと分かる。
#[test]
fn draw_tells_an_incompatible_version() {
    let failure = host_with_probe().draw("probe.wasm", 2, &arguments("star", 5), None);

    assert_eq!(failure, Err(DrawFailure::Incompatible));
}

// プラグインが返したバリデーションエラーは、名前とメッセージのまま返る。
#[test]
fn draw_returns_the_validation_errors_of_the_plugin() {
    let errors = vec![ValidationError {
        name: "points".to_string(),
        message: vec![Localized::new(
            "en",
            "round corners need 12 points or fewer",
        )],
    }];

    assert_eq!(draw("invalid"), Err(DrawFailure::Invalid(errors)));
}

// 空のバリデーションエラーの並び、長さの上限を超える名前やメッセージ、多すぎるバリデーションエラーは、失敗になる。
#[test]
fn draw_fails_for_validation_errors_that_break_a_rule() {
    assert_eq!(draw("empty-invalid"), Err(DrawFailure::Failed));
    assert_eq!(draw("long-message"), Err(DrawFailure::Failed));
    assert_eq!(draw("long-name"), Err(DrawFailure::Failed));
    assert_eq!(draw("many-errors"), Err(DrawFailure::Failed));
}

// 止まらないdrawは、fuelの上限で失敗になる。
#[test]
fn draw_fails_when_the_plugin_does_not_stop() {
    assert_eq!(draw("loop"), Err(DrawFailure::Failed));
}

// メモリーを取り続けるdrawは、メモリーの上限で失敗になる。
#[test]
fn draw_fails_when_the_plugin_takes_too_much_memory() {
    assert_eq!(draw("memory"), Err(DrawFailure::Failed));
}

// 幅と高さを読めないSVG、深すぎるSVG、長すぎるSVG、描く量が上限を超えるSVGは、理由と一緒に失敗になる。
#[test]
fn draw_fails_for_an_svg_that_the_host_must_not_draw() {
    assert_eq!(
        draw("no-size"),
        Err(DrawFailure::Svg(SvgProblem::Unreadable))
    );
    assert_eq!(draw("deep"), Err(DrawFailure::Svg(SvgProblem::TooDeep)));
    assert_eq!(draw("long"), Err(DrawFailure::Svg(SvgProblem::TooLong)));
    assert_eq!(
        draw("heavy"),
        Err(DrawFailure::Svg(SvgProblem::TooMuchToDraw))
    );
}

// 読み込んでいない場所のdrawは失敗になる。
#[test]
fn draw_fails_for_a_plugin_that_is_not_loaded() {
    assert_eq!(
        Host::new().draw("probe.wasm", 1, &[], None),
        Err(DrawFailure::NotLoaded)
    );
}

// drawは、小数とcolorの値もプラグインに渡す。
#[test]
fn draw_passes_a_float_and_a_color_to_the_plugin() {
    let mut arguments = arguments("star", 5);
    arguments.push(Argument {
        name: "ratio".to_string(),
        value: Value::Float(1.0),
    });
    arguments.push(Argument {
        name: "fill".to_string(),
        value: Value::Color("0080fF".to_string()),
    });

    let drawing = host_with_probe()
        .draw("probe.wasm", 1, &arguments, None)
        .unwrap();

    assert!(drawing.svg.contains("L158.779,19.098 "));
    assert!(drawing.svg.contains(r##"fill="#0080fF""##));
}

// drawは、枠の大きさを、小数も含めて、プラグインに渡す。
#[test]
fn draw_passes_the_frame_size_to_the_plugin() {
    let frame = FrameSize::new(300.25, 200.5);

    let drawing = host_with_probe()
        .draw("probe.wasm", 1, &arguments("frame", 5), frame)
        .unwrap();

    assert!(
        drawing.svg.contains("<!-- frame 300.25x200.5 -->"),
        "{}",
        drawing.svg
    );
}

// 枠の大きさを渡さないdrawでは、プラグインに、枠の大きさがないと伝わる。
#[test]
fn draw_without_a_frame_size_tells_the_plugin_that_there_is_none() {
    let drawing = host_with_probe()
        .draw("probe.wasm", 1, &arguments("frame", 5), None)
        .unwrap();

    assert!(
        drawing.svg.contains("<!-- frame none -->"),
        "{}",
        drawing.svg
    );
}
