use std::{
    fs,
    path::{Component, Path, PathBuf},
};

use drawing_function_api::{Argument, FrameSize, UsageInfo, localized_text};
use drawing_function_host::{
    DrawFailure as HostDrawFailure, Host, UsageFailure as HostUsageFailure, read_metadata,
};
use sss_zine_core::{DrawFailure, Drawing, DrawingFunction, DrawingFunctionMetadata, UsageFailure};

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
        if name.contains('\\') {
            continue;
        }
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
        name: localized_text(&metadata.name, "en")?.to_owned(),
        description: localized_text(&metadata.description, "en")
            .unwrap_or_default()
            .to_owned(),
    })
}

pub(crate) fn usage(
    host: &mut Host,
    root: &Path,
    location: &str,
    plugin_version: Option<u32>,
) -> Result<UsageInfo, UsageFailure> {
    load(host, root, location)?;
    host.usage(location, plugin_version)
        .map_err(|failure| match failure {
            HostUsageFailure::Incompatible => UsageFailure::Incompatible,
            _ => UsageFailure::Unusable,
        })
}

pub(crate) fn draw(
    host: &mut Host,
    root: &Path,
    location: &str,
    plugin_version: u32,
    arguments: &[Argument],
    frame: Option<FrameSize>,
) -> Result<Drawing, DrawFailure> {
    load(host, root, location).map_err(|_| DrawFailure::Failed)?;
    host.draw(location, plugin_version, arguments, frame)
        .map(|drawing| Drawing {
            svg: drawing.svg,
            size: drawing.size,
        })
        .map_err(|failure| match failure {
            HostDrawFailure::Invalid(errors) => DrawFailure::Invalid(errors),
            _ => DrawFailure::Failed,
        })
}

fn load(host: &mut Host, root: &Path, location: &str) -> Result<(), UsageFailure> {
    if host.is_loaded(location) {
        return Ok(());
    }
    let path = path_inside(root, location).ok_or(UsageFailure::Unusable)?;
    let bytes = fs::read(path).map_err(|_| UsageFailure::Unusable)?;
    host.load(location, &bytes)
        .map(|_| ())
        .map_err(|_| UsageFailure::Unusable)
}

fn path_inside(root: &Path, location: &str) -> Option<PathBuf> {
    let mut path = root.to_path_buf();
    for part in location.split('/') {
        if part.contains('\\') || !is_name(part) {
            return None;
        }
        path.push(part);
        if fs::symlink_metadata(&path).ok()?.file_type().is_symlink() {
            return None;
        }
    }
    Some(path)
}

fn is_name(part: &str) -> bool {
    matches!(
        Path::new(part).components().collect::<Vec<_>>()[..],
        [Component::Normal(_)]
    )
}
