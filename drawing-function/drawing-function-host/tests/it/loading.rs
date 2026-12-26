use drawing_function_api::Localized;
use drawing_function_host::{Host, PluginProblem};

use crate::{METADATA, PROBE, plugin};

const EXPORTS: &str = "";

// 決まりに合うプラグインは読み込まれ、メタデータが返る。
#[test]
fn loads_a_plugin_and_returns_its_metadata() {
    let mut host = Host::new();

    let metadata = host.load("shapes/probe.wasm", PROBE).unwrap();

    assert_eq!(metadata.name[0], Localized::new("en", "Probe"));
    assert!(host.is_loaded("shapes/probe.wasm"));
    assert!(!host.is_loaded("probe.wasm"));
}

// メタデータが読めないプラグインは読み込まれない。
#[test]
fn does_not_load_a_plugin_without_metadata() {
    let mut host = Host::new();

    assert_eq!(
        host.load("a.wasm", b"not wasm"),
        Err(PluginProblem::Metadata)
    );
    assert!(!host.is_loaded("a.wasm"));
}

// 知らないAPIバージョンのプラグインは読み込まれない。
#[test]
fn does_not_load_a_plugin_of_an_unknown_api_version() {
    let next = plugin(
        r#"{"api_version":2,"namespace":"example","name":[{"language":"en","text":"Next"}],"description":[]}"#,
        EXPORTS,
    );

    assert_eq!(
        Host::new().load("a.wasm", &next),
        Err(PluginProblem::ApiVersion)
    );
}

// 何かをimportするプラグインは読み込まれない。
#[test]
fn does_not_load_a_plugin_with_an_import() {
    let importing = plugin(METADATA, r#"(import "clock" (func))"#);

    assert_eq!(
        Host::new().load("a.wasm", &importing),
        Err(PluginProblem::Imports)
    );
}

// usageとdrawをexportしないプラグインは読み込まれない。
#[test]
fn does_not_load_a_plugin_without_the_exports() {
    let empty = plugin(METADATA, "");

    assert_eq!(
        Host::new().load("a.wasm", &empty),
        Err(PluginProblem::Exports)
    );
}

// 検証に通らないコードを持つコンポーネントは読み込まれない。
#[test]
fn does_not_load_a_component_that_does_not_validate() {
    let broken = plugin(METADATA, "(core module (func (result i32)))");

    assert_eq!(
        Host::new().load("a.wasm", &broken),
        Err(PluginProblem::Compile)
    );
}

// 同じ場所のプラグインを2度読み込むと、最初のものが残る。アプリが終わるまで、読み直さないためである。
#[test]
fn keeps_the_first_plugin_of_a_location() {
    let mut host = Host::new();
    host.load("a.wasm", PROBE).unwrap();

    let second = host.load("a.wasm", b"not wasm");

    assert_eq!(
        second.map(|metadata| metadata.name[0].text.clone()),
        Ok("Probe".to_string())
    );
    assert!(host.usage("a.wasm", None).is_ok());
}

// usageとdrawの型がAPIと違うプラグインは読み込まれない。
#[test]
fn does_not_load_a_plugin_whose_exports_have_another_type() {
    let exports = r#"
        (core module $m (func (export "f")))
        (core instance $i (instantiate $m))
        (func (export "usage") (canon lift (core func $i "f")))
        (func (export "draw") (canon lift (core func $i "f")))
    "#;

    assert_eq!(
        Host::default().load("a.wasm", &plugin(METADATA, exports)),
        Err(PluginProblem::Exports)
    );
}
