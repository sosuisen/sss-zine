use std::fs;

use sss_zine_dispatcher::Dispatcher;
use sss_zine_infra::Infra;
use tempfile::TempDir;

const PROBE: &[u8] = include_bytes!("../../../drawing-function-host/tests/plugins/probe.wasm");

// 始めると、描画関数のフォルダーの一覧がモデルに入る。
#[test]
fn starting_reads_the_drawing_functions() {
    let dir = TempDir::new().unwrap();
    fs::create_dir_all(dir.path().join("drawing-functions")).unwrap();
    fs::write(dir.path().join("drawing-functions/star.wasm"), PROBE).unwrap();

    let store = Dispatcher::new(Infra::new(dir.path())).start();

    let plugins: Vec<&str> = store
        .model()
        .drawing_functions()
        .iter()
        .map(|function| function.plugin.as_str())
        .collect();
    assert_eq!(plugins, ["star.wasm"]);
}
