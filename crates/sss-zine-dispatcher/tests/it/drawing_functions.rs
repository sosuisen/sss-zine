use std::fs;

use drawing_function_api::{Argument, Value};
use sss_zine_core::{DrawingSelectedEvent, Event};
use sss_zine_dispatcher::Dispatcher;
use sss_zine_document::{Object, RgbColor, SheetSize};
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
        Event::SheetSizeChosen {
            size: SheetSize::new(800, 600).unwrap(),
            background: RgbColor::WHITE,
        },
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
    assert_eq!((drawing.width(), drawing.height()), (200., 200.));
}

// 描画オブジェクトを選んでいるときに入力欄の値を変えると、インフラが`draw`を呼び、描画オブジェクトの引数とSVGが、新しい組に替わる。
#[test]
fn changing_a_value_of_the_selected_drawing_draws_it_again() {
    let dir = TempDir::new().unwrap();
    fs::create_dir_all(dir.path().join("drawing-functions")).unwrap();
    fs::write(dir.path().join("drawing-functions/star.wasm"), PROBE).unwrap();
    let dispatcher = Dispatcher::new(Infra::new(dir.path()));
    let mut store = dispatcher.start();
    dispatcher.dispatch(
        &mut store,
        Event::SheetSizeChosen {
            size: SheetSize::new(800, 600).unwrap(),
            background: RgbColor::WHITE,
        },
    );
    dispatcher.dispatch(
        &mut store,
        Event::DrawingFunctionChosen {
            plugin: "star.wasm".to_owned(),
            random: 7,
        },
    );

    dispatcher.dispatch_to_drawing(
        &mut store,
        DrawingSelectedEvent::ValueChanged {
            name: "points".to_owned(),
            value: Value::Integer(7),
        },
    );

    let drawing = store.model().sheet().unwrap().objects()[0]
        .as_drawing()
        .unwrap();
    assert!(drawing.arguments().contains(&Argument {
        name: "points".to_owned(),
        value: Value::Integer(7),
    }));
    let svg = drawing.svg().unwrap();
    assert_eq!(svg.matches(['M', 'L']).count(), 14, "{svg}");
}

// 描画オブジェクトの値を変えて取り消すと、前の引数とSVGに戻り、インフラがプラグインの`usage`を呼んで、描画関数のパネルができる。
#[test]
fn undo_gives_the_drawing_and_its_panel_back() {
    let dir = TempDir::new().unwrap();
    fs::create_dir_all(dir.path().join("drawing-functions")).unwrap();
    fs::write(dir.path().join("drawing-functions/star.wasm"), PROBE).unwrap();
    let dispatcher = Dispatcher::new(Infra::new(dir.path()));
    let mut store = dispatcher.start();
    dispatcher.dispatch(
        &mut store,
        Event::SheetSizeChosen {
            size: SheetSize::new(800, 600).unwrap(),
            background: RgbColor::WHITE,
        },
    );
    dispatcher.dispatch(
        &mut store,
        Event::DrawingFunctionChosen {
            plugin: "star.wasm".to_owned(),
            random: 7,
        },
    );
    let sheet = store.model().sheet().unwrap().clone();
    let panel = store.model().drawing_panel().cloned();
    dispatcher.dispatch_to_drawing(
        &mut store,
        DrawingSelectedEvent::ValueChanged {
            name: "points".to_owned(),
            value: Value::Integer(7),
        },
    );
    assert_ne!(store.model().sheet(), Some(&sheet));

    dispatcher.dispatch(&mut store, Event::UndoPressed { random: 9 });

    assert_eq!(store.model().sheet(), Some(&sheet));
    assert_eq!(store.model().drawing_panel().cloned(), panel);
}
