use drawing_function_api::{FieldType, Localized, UsageProblem};
use drawing_function_host::{Host, UsageFailure};

use crate::host_with_probe;

// 版を省略したusageは、今のプラグインバージョンとフィールドを返す。
#[test]
fn usage_without_a_version_returns_the_current_version_and_the_fields() {
    let usage = host_with_probe().usage("probe.wasm", None).unwrap();

    let names: Vec<&str> = usage
        .fields
        .iter()
        .map(|field| field.name.as_str())
        .collect();
    assert_eq!(usage.plugin_version, 1);
    assert_eq!(names, ["mode", "points", "ratio", "fill", "seed"]);
    assert_eq!(usage.fields[1].label, [Localized::new("en", "POINTS")]);
    assert_eq!(
        usage.fields[1].field_type,
        FieldType::Integer {
            min: 3,
            max: 20,
            default: 5
        }
    );
    assert_eq!(
        usage.fields[2].field_type,
        FieldType::Float {
            min: 0.1,
            max: 1.0,
            default: 0.4
        }
    );
    assert_eq!(
        usage.fields[3].field_type,
        FieldType::Color {
            default: "FFD700".to_string()
        }
    );
    assert_eq!(
        usage.fields[4].field_type,
        FieldType::Seed { default: None }
    );
    assert!(
        matches!(&usage.fields[0].field_type, FieldType::Choice { items, default }
        if default == "star" && items[1].value == "loop" && items[1].label == [Localized::new("en", "LOOP")])
    );
}

// 今の版を渡したusageは、版を省略したusageと同じ結果を返す。
#[test]
fn usage_with_the_current_version_returns_the_same_as_without_a_version() {
    let host = host_with_probe();

    assert_eq!(
        host.usage("probe.wasm", Some(1)),
        host.usage("probe.wasm", None)
    );
}

// プラグインが互換性がないと返した版は、互換性がないと分かる。
#[test]
fn usage_tells_an_incompatible_version() {
    assert_eq!(
        host_with_probe().usage("probe.wasm", Some(5)),
        Err(UsageFailure::Incompatible)
    );
}

// 決まりに合わない中身を返したusageは、合わない点と一緒に失敗になる。
#[test]
fn usage_fails_when_the_plugin_returns_fields_that_break_a_rule() {
    let host = host_with_probe();

    assert_eq!(
        host.usage("probe.wasm", Some(2)),
        Err(UsageFailure::Invalid(UsageProblem::FieldName))
    );
    assert_eq!(
        host.usage("probe.wasm", Some(4)),
        Err(UsageFailure::Invalid(UsageProblem::PluginVersion))
    );
}

// 止まらないusageは、fuelの上限で失敗になる。
#[test]
fn usage_fails_when_the_plugin_does_not_stop() {
    assert_eq!(
        host_with_probe().usage("probe.wasm", Some(3)),
        Err(UsageFailure::Failed)
    );
}

// 読み込んでいない場所のusageは失敗になる。
#[test]
fn usage_fails_for_a_plugin_that_is_not_loaded() {
    assert_eq!(
        Host::new().usage("probe.wasm", None),
        Err(UsageFailure::NotLoaded)
    );
}

// 版を省略したusageに、互換性がないと返すプラグインは、失敗になる。版を渡したときは、互換性がないと分かる。
#[test]
fn usage_without_a_version_fails_when_the_plugin_says_incompatible() {
    let host = crate::host_with(crate::REFUSING);

    assert_eq!(host.usage("probe.wasm", None), Err(UsageFailure::Failed));
    assert_eq!(
        host.usage("probe.wasm", Some(1)),
        Err(UsageFailure::Incompatible)
    );
}

// 最初から上限より大きいメモリーを求めるプラグインは、usageもdrawも失敗になる。
#[test]
fn a_call_fails_when_the_plugin_starts_with_too_much_memory() {
    let host = crate::host_with(crate::GREEDY);

    assert_eq!(host.usage("probe.wasm", None), Err(UsageFailure::Failed));
    assert_eq!(
        host.draw("probe.wasm", 1, &[], None),
        Err(drawing_function_host::DrawFailure::Failed)
    );
}
