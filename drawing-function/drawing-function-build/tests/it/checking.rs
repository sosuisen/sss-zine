use drawing_function_api::{FrameSize, SvgProblem, UsageProblem, Value};
use drawing_function_build::{Failure, check};
use drawing_function_host::{DrawFailure, PluginProblem, UsageFailure};

use crate::host_plugin;

fn mode(failure: &Failure) -> Option<&Value> {
    let Failure::Draw { arguments, .. } = failure else {
        return None;
    };
    arguments
        .iter()
        .find(|argument| argument.name == "mode")
        .map(|argument| &argument.value)
}

// ホストが読み込めないファイルは、読み込みの確かめで止まる。
#[test]
fn a_file_that_the_host_cannot_load_stops_at_the_load_check() {
    assert!(matches!(
        check(b"not a plugin"),
        Err(Failure::Load(PluginProblem::Metadata))
    ));
}

// usageが失敗するプラグインは、usageの確かめで止まる。
#[test]
fn a_plugin_whose_usage_fails_stops_at_the_usage_check() {
    assert!(matches!(
        check(&host_plugin("refusing.wasm")),
        Err(Failure::Usage(UsageFailure::Failed))
    ));
}

// すべて既定値の組でバリデーションエラーを返すプラグインは、その組で止まる。
#[test]
fn a_plugin_that_refuses_its_own_defaults_stops_at_the_set_of_defaults() {
    let failure = check(&host_plugin("invalid.wasm")).unwrap_err();

    assert!(matches!(
        &failure,
        Failure::Draw { failure: DrawFailure::Invalid(errors), .. } if errors.len() == 1
    ));
    assert_eq!(mode(&failure), Some(&Value::Choice("invalid".to_string())));
}

// すべて既定値の組で描けないSVGを返すプラグインは、その組で止まる。
#[test]
fn a_plugin_whose_defaults_give_an_svg_that_cannot_be_drawn_stops_at_the_set_of_defaults() {
    let failure = check(&host_plugin("sizeless.wasm")).unwrap_err();

    assert!(matches!(
        &failure,
        Failure::Draw {
            failure: DrawFailure::Svg(SvgProblem::Unreadable),
            ..
        }
    ));
    assert_eq!(mode(&failure), Some(&Value::Choice("no-size".to_string())));
}

// 1つの引数を変えた組で上限まで回るプラグインは、その組で止まる。止まった組の引数が分かる。
#[test]
fn a_plugin_that_runs_to_the_limit_for_one_changed_argument_stops_at_that_set() {
    let failure = check(&host_plugin("probe.wasm")).unwrap_err();

    assert!(matches!(
        &failure,
        Failure::Draw {
            failure: DrawFailure::Failed,
            ..
        }
    ));
    assert_eq!(mode(&failure), Some(&Value::Choice("loop".to_string())));
}

// 止まった理由の文は、どの確かめかと、渡した引数を言う。
#[test]
fn the_text_of_a_failure_names_the_check_and_the_arguments() {
    let text = check(&host_plugin("probe.wasm")).unwrap_err().to_string();

    assert!(
        text.starts_with("the draw check failed with these arguments:"),
        "{text}"
    );
    assert!(text.contains("limit of steps or of memory"), "{text}");
    assert!(text.contains("preview"), "{text}");
    assert!(text.contains("mode = loop"), "{text}");
    assert!(text.contains("points = 5"), "{text}");
    assert!(text.contains("ratio = 0.4"), "{text}");
    assert!(text.contains("fill = FFD700\n"), "{text}");
    assert!(text.contains("seed = 0"), "{text}");
}

// バリデーションエラーで止まったときの文は、エラーのフィールドと文を言う。
#[test]
fn the_text_of_a_refusal_names_the_field_and_the_message_of_each_error() {
    let text = check(&host_plugin("invalid.wasm")).unwrap_err().to_string();

    assert!(
        text.contains("points: round corners need 12 points or fewer"),
        "{text}"
    );
}

// 読み込みとusageで止まったときの文は、どの確かめかを言う。
#[test]
fn the_text_of_a_failure_before_drawing_names_the_check() {
    assert!(
        check(b"x")
            .unwrap_err()
            .to_string()
            .starts_with("the load check failed: the plugin has no metadata")
    );
    assert!(
        check(&host_plugin("refusing.wasm"))
            .unwrap_err()
            .to_string()
            .starts_with("the usage check failed: `usage` gave no fields")
    );
}

// ビルドと書き込みで止まったときの文は、何が起きたかを言う。
#[test]
fn the_text_of_a_failure_of_the_build_or_of_the_writing_says_what_happened() {
    let write = Failure::Write(std::io::Error::other("disk"));

    assert!(Failure::Cargo.to_string().contains("cargo did not build"));
    assert!(
        Failure::Start(std::io::Error::other("missing"))
            .to_string()
            .contains("not be started: missing")
    );
    assert!(Failure::NoPlugin.to_string().contains("cdylib"));
    assert!(
        Failure::Component("broken".to_string())
            .to_string()
            .contains("component: broken")
    );
    assert!(write.to_string().contains("not written: disk"));
}

// 描けないSVGで止まったときの文は、SVGの何が合わないかを言う。
#[test]
fn the_text_of_a_failure_for_an_svg_says_what_is_wrong_with_the_svg() {
    let text = check(&host_plugin("sizeless.wasm"))
        .unwrap_err()
        .to_string();

    assert!(text.contains("`width` and `height`"), "{text}");
}

fn text(failure: Failure) -> String {
    failure.to_string()
}

// 読み込みで止まった理由ごとに、作者が直す所を言う文がある。
#[test]
fn each_reason_of_a_load_failure_has_a_text_that_says_what_to_fix() {
    assert!(text(Failure::Load(PluginProblem::ApiVersion)).contains("API version"));
    assert!(text(Failure::Load(PluginProblem::Compile)).contains("not a component"));
    assert!(text(Failure::Load(PluginProblem::Imports)).contains("imports something"));
    assert!(text(Failure::Load(PluginProblem::Exports)).contains("does not export"));
}

// usageが決まりに合わないフィールドを返したときの文は、破った決まりを言う。
#[test]
fn the_text_for_fields_that_break_a_rule_names_the_rule() {
    let failure = Failure::Usage(UsageFailure::Invalid(UsageProblem::Range));

    assert!(text(failure).contains("break a rule of the API: Range"));
}

// drawで止まった理由ごとに、文がある。
#[test]
fn each_reason_of_a_draw_failure_has_a_text() {
    let draw = |failure| {
        text(Failure::Draw {
            arguments: Vec::new(),
            frame: None,
            failure,
        })
    };

    assert!(draw(DrawFailure::Incompatible).contains("plugin version that `usage` gave"));
    assert!(draw(DrawFailure::Svg(SvgProblem::TooLong)).contains("longer than the limit"));
    assert!(draw(DrawFailure::Svg(SvgProblem::TooDeep)).contains("nested deeper"));
    assert!(
        draw(DrawFailure::Svg(SvgProblem::TooMuchToDraw)).contains("more to draw than the limit")
    );
}

// 初期値の引数で、枠の大きさのどれかで描けないプラグインは、その枠の大きさで止まる。止まった枠の大きさと引数が分かる。テスト用のプラグインは、2つ目の枠の大きさ（16384 x 1）だけで描けない。
#[test]
fn a_plugin_that_fails_in_one_frame_size_stops_at_that_frame_size() {
    let failure = check(&host_plugin("framed.wasm")).unwrap_err();

    let Failure::Draw {
        arguments,
        frame,
        failure,
    } = failure
    else {
        panic!("{failure:?}");
    };
    assert_eq!(frame, FrameSize::new(16384., 1.));
    assert_eq!(failure, DrawFailure::Svg(SvgProblem::TooMuchToDraw));
    assert_eq!(arguments[0].value, Value::Integer(5));
}

// 枠の大きさで止まったときの文は、その枠の幅と高さを言う。
#[test]
fn the_text_of_a_failure_in_a_frame_size_names_the_width_and_the_height() {
    let text = check(&host_plugin("framed.wasm")).unwrap_err().to_string();

    assert!(
        text.starts_with("the draw check failed in a frame of 16384 x 1 with these arguments:"),
        "{text}"
    );
    assert!(text.contains("points = 5"), "{text}");
}
