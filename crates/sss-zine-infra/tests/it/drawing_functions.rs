use std::{fs, path::Path};

use sss_zine_core::{DrawingFunction, DrawingFunctionMetadata, Event, FileEffect};
use sss_zine_infra::Infra;
use tempfile::TempDir;

const PROBE: &[u8] = include_bytes!("../../../drawing-function-host/tests/plugins/probe.wasm");

fn put(settings: &Path, location: &str, bytes: &[u8]) {
    let path = settings.join("drawing-functions").join(location);
    fs::create_dir_all(path.parent().unwrap()).unwrap();
    fs::write(path, bytes).unwrap();
}

fn probe_metadata() -> Option<DrawingFunctionMetadata> {
    Some(DrawingFunctionMetadata {
        name: "Probe".to_owned(),
        description: "Does what the test asks for.".to_owned(),
    })
}

fn read(infra: &Infra) -> Vec<DrawingFunction> {
    match infra.run(FileEffect::ReadDrawingFunctions) {
        Some(Event::DrawingFunctionsRead(functions)) => functions,
        answer => panic!("unexpected answer: {answer:?}"),
    }
}

// フォルダーを読むと、`drawing-functions`の中の`.wasm`のファイルが、サブフォルダーの中のものも含めて、場所の順に並ぶ。場所は、`/`で区切った相対パスである。各項目は、メタデータの名前と説明を持つ。
#[test]
fn reading_lists_the_plugins_in_the_folder_and_its_subfolders() {
    let dir = TempDir::new().unwrap();
    put(dir.path(), "star.wasm", PROBE);
    put(dir.path(), "shapes/round/circle.wasm", PROBE);

    let functions = read(&Infra::new(dir.path()));

    assert_eq!(
        functions,
        [
            DrawingFunction {
                plugin: "shapes/round/circle.wasm".to_owned(),
                metadata: probe_metadata(),
            },
            DrawingFunction {
                plugin: "star.wasm".to_owned(),
                metadata: probe_metadata(),
            },
        ]
    );
}
