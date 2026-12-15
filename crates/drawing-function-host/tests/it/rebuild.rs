use std::path::Path;
use std::process::Command;

// テスト用のプラグインをビルドし直して、tests/plugins/probe.wasmに書く。ふだんは回さない。
#[test]
#[ignore = "rebuilds the committed plugin; needs the wasm32-unknown-unknown target"]
fn rebuilds_the_probe_plugin() {
    let plugins = Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/plugins");
    let status = Command::new(env!("CARGO"))
        .args(["build", "--release", "--target", "wasm32-unknown-unknown"])
        .current_dir(plugins.join("probe"))
        .env_remove("CARGO_TARGET_DIR")
        .env_remove("RUSTFLAGS")
        .env_remove("CARGO_ENCODED_RUSTFLAGS")
        .status()
        .unwrap();
    assert!(status.success());

    let module =
        std::fs::read(plugins.join("probe/target/wasm32-unknown-unknown/release/probe.wasm"))
            .unwrap();
    let component = wit_component::ComponentEncoder::default()
        .module(&module)
        .unwrap()
        .validate(true)
        .encode()
        .unwrap();
    std::fs::write(plugins.join("probe.wasm"), component).unwrap();
}
