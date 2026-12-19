use std::path::Path;
use std::sync::LazyLock;

use drawing_function_host::{DrawFailure, Host, UsageFailure};
use drawing_function_sdk::call::{self, Refusal};
use drawing_function_sdk::{Arguments, Frame, Localized, ValidationError};

use crate::sample::Sample;
use crate::values;

// The sample is built once for all tests. It needs the wasm32-unknown-unknown target,
// which rust-toolchain.toml names.
static PLUGIN: LazyLock<Vec<u8>> = LazyLock::new(|| {
    let sample = Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/plugins/sample");
    drawing_function_build::component(&sample).unwrap_or_else(|failure| {
        panic!("{failure}; `rustup target add wasm32-unknown-unknown` adds a missing target")
    })
});

fn host() -> Host {
    let mut host = Host::new();
    host.load("sample.wasm", &PLUGIN).unwrap();
    host
}

// SDKで作ったプラグインを、ホストが読み込める。メタデータは、定義した英語と日本語の表示名と解説である。
#[test]
fn the_host_loads_a_plugin_made_with_the_sdk_and_reads_its_name_and_description() {
    let metadata = Host::new().load("sample.wasm", &PLUGIN).unwrap();

    assert_eq!(
        metadata.name,
        [
            Localized::new("ja", "見本 \"Sample\""),
            Localized::new("en", "Sample \"見本\""),
        ]
    );
    assert_eq!(
        metadata.description,
        [
            Localized::new("en", "A sample for the tests."),
            Localized::new("ja", "テスト用の\\見本です。"),
        ]
    );
}

// ホストのusageは、定義したフィールドと、今のプラグインバージョンを返す。
#[test]
fn usage_in_the_host_gives_the_defined_fields_and_the_current_plugin_version() {
    let usage = host().usage("sample.wasm", None).unwrap();

    assert_eq!(Some(usage.clone()), call::usage::<Sample>(None));
    assert_eq!(host().usage("sample.wasm", Some(2)), Ok(usage));
}

// ホストから古いプラグインバージョンを指定すると、互換性がないと返る。
#[test]
fn an_older_plugin_version_from_the_host_is_incompatible() {
    assert_eq!(
        host().usage("sample.wasm", Some(1)),
        Err(UsageFailure::Incompatible)
    );
    assert_eq!(
        host().draw("sample.wasm", 1, &values(3, 2.5, "dashed"), None),
        Err(DrawFailure::Incompatible)
    );
}

// ホストのdrawは、同じRustの関数を直接呼んだときと同じSVGを返す。
#[test]
fn draw_in_the_host_gives_the_same_svg_as_the_direct_call_of_the_rust_function() {
    let arguments = values(3, 2.5, "dashed");

    let drawing = host().draw("sample.wasm", 2, &arguments, None).unwrap();

    assert_eq!(Ok(drawing.svg), call::draw::<Sample>(2, &arguments, None));
    assert_eq!((drawing.size.width, drawing.size.height), (30.0, 10.0));
}

// ホストは、usageが返した既定値で描ける。
#[test]
fn the_host_draws_with_the_defaults_that_usage_gave() {
    let host = host();
    let usage = host.usage("sample.wasm", None).unwrap();
    let defaults: Vec<_> = usage
        .fields
        .iter()
        .map(|field| crate::argument(&field.name, field.field_type.default_value(0)))
        .collect();

    let drawing = host
        .draw("sample.wasm", usage.plugin_version, &defaults, None)
        .unwrap();

    assert_eq!(Ok(drawing.svg), call::draw::<Sample>(2, &defaults, None));
}

// 描画関数のバリデーションエラーは、フィールドの名前と文のまま、ホストに届く。
#[test]
fn the_validation_errors_reach_the_host_with_their_names_and_messages() {
    let arguments = values(11, 2.5, "dashed");
    let Err(Refusal::Invalid(expected)) = call::draw::<Sample>(2, &arguments, None) else {
        panic!("the arguments were accepted");
    };

    assert_eq!(expected.len(), 2);
    assert_eq!(
        host().draw("sample.wasm", 2, &arguments, None),
        Err(DrawFailure::Invalid(expected))
    );
}

// フィールドに結びつかないエラーも、ホストに届く。
#[test]
fn an_error_of_no_field_reaches_the_host() {
    assert_eq!(
        host().draw("sample.wasm", 2, &values(3, 0.0, "solid"), None),
        Err(DrawFailure::Invalid(vec![ValidationError {
            name: String::new(),
            message: vec![
                Localized::new("en", "The scale cannot be 0."),
                Localized::new("ja", "倍率が0では描けません。"),
            ],
        }]))
    );
}

// SDKで作ったプラグインは、ホストから受け取った枠の大きさで、小数も含めて、描画関数のdraw_in_frameを呼ぶ。
#[test]
fn a_plugin_made_with_the_sdk_draws_in_the_frame_size_from_the_host() {
    let arguments = values(3, 2.5, "dashed");
    let frame = Frame::new(300.25, 200.5);

    let drawing = host().draw("sample.wasm", 2, &arguments, frame).unwrap();

    assert_eq!(Ok(drawing.svg), call::draw::<Sample>(2, &arguments, frame));
    assert_eq!((drawing.size.width, drawing.size.height), (300.25, 200.5));
}
