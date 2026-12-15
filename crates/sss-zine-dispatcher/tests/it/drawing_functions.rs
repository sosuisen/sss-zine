use std::fs;

use sss_zine_core::{Event, Object, SheetSize};
use sss_zine_dispatcher::Dispatcher;
use sss_zine_infra::Infra;
use tempfile::TempDir;

const PROBE: &[u8] =
    include_bytes!("../../../../drawing-function/drawing-function-host/tests/plugins/probe.wasm");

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

// 台紙があるときに描画関数を選ぶと、インフラがプラグインの`usage`と`draw`を呼び、描いた絵が描画オブジェクトとして台紙に入る。
#[test]
fn choosing_a_drawing_function_puts_its_drawing_on_the_sheet() {
    let dir = TempDir::new().unwrap();
    fs::create_dir_all(dir.path().join("drawing-functions")).unwrap();
    fs::write(dir.path().join("drawing-functions/star.wasm"), PROBE).unwrap();
    let dispatcher = Dispatcher::new(Infra::new(dir.path()));
    let mut store = dispatcher.start();
    dispatcher.dispatch(
        &mut store,
        Event::SheetSizeChosen(SheetSize::new(800, 600).unwrap()),
    );

    dispatcher.dispatch(
        &mut store,
        Event::DrawingFunctionChosen {
            plugin: "star.wasm".to_owned(),
            random: 7,
        },
    );

    let objects = store.model().sheet().unwrap().objects();
    let [Object::Drawing(drawing)] = objects else {
        panic!("unexpected objects: {objects:?}");
    };
    assert_eq!(drawing.plugin(), "star.wasm");
    assert_eq!(drawing.plugin_version(), 1);
    assert!(drawing.svg().is_some_and(|svg| svg.starts_with("<svg ")));
    assert_eq!((drawing.width(), drawing.height()), (200, 200));
}
