use std::path::Path;
use std::process::Command;

fn build(arguments: &[&str], rustflags: &str, output: &str) {
    let plugins = Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/plugins");
    let status = Command::new(env!("CARGO"))
        .args(["build", "--release", "--target", "wasm32-unknown-unknown"])
        .args(arguments)
        .current_dir(plugins.join("probe"))
        .env_remove("CARGO_TARGET_DIR")
        .env_remove("CARGO_ENCODED_RUSTFLAGS")
        .env("RUSTFLAGS", rustflags)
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
    std::fs::write(plugins.join(output), component).unwrap();
}

// コミットしてあるテスト用のプラグインは、tests/plugins/probeのソースから作り直せる。ふだんは回さない。
#[test]
#[ignore = "rebuilds the committed plugins; needs the wasm32-unknown-unknown target"]
fn rebuilds_the_test_plugins() {
    build(&["--features", "refusing"], "", "refusing.wasm");
    build(&[], "-C link-arg=--initial-memory=134217728", "greedy.wasm");
    build(&["--features", "invalid"], "", "invalid.wasm");
    build(&["--features", "sizeless"], "", "sizeless.wasm");
    build(&["--features", "looping"], "", "looping.wasm");
    build(&["--features", "wide"], "", "wide.wasm");
    build(&["--features", "framed"], "", "framed.wasm");
    build(&["--features", "colored"], "", "colored.wasm");
    build(&["--features", "short"], "", "short.wasm");
    build(&["--features", "ranges"], "", "ranges.wasm");
    build(&["--features", "tight"], "", "tight.wasm");
    build(&[], "", "probe.wasm");
}
