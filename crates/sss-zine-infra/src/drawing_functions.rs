use std::{fs, path::Path};

use drawing_function_host::read_metadata;
use sss_zine_core::{DrawingFunction, DrawingFunctionMetadata};

const EXTENSION: &str = "wasm";

pub(crate) fn list(root: &Path) -> Vec<DrawingFunction> {
    let mut functions = Vec::new();
    add_folder(root, "", &mut functions);
    functions.sort_by(|a, b| a.plugin.cmp(&b.plugin));
    functions
}

fn add_folder(folder: &Path, prefix: &str, functions: &mut Vec<DrawingFunction>) {
    let Ok(entries) = fs::read_dir(folder) else {
        return;
    };
    for entry in entries.flatten() {
        let Ok(file_type) = entry.file_type() else {
            continue;
        };
        let Some(name) = entry.file_name().to_str().map(str::to_owned) else {
            continue;
        };
        let location = format!("{prefix}{name}");
        if file_type.is_dir() {
            add_folder(&entry.path(), &format!("{location}/"), functions);
        } else if file_type.is_file() && Path::new(&name).extension() == Some(EXTENSION.as_ref()) {
            functions.push(DrawingFunction {
                plugin: location,
                metadata: metadata(&entry.path()),
            });
        }
    }
}

fn metadata(path: &Path) -> Option<DrawingFunctionMetadata> {
    let metadata = read_metadata(&fs::read(path).ok()?).ok()?;
    Some(DrawingFunctionMetadata {
        name: metadata.name,
        description: metadata.description,
    })
}
