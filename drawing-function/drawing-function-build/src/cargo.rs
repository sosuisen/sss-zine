use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};

use crate::Failure;

const TARGET: &str = "wasm32-unknown-unknown";

fn plugin_file(message: &str, manifest: &Path) -> Option<PathBuf> {
    let message: serde_json::Value = serde_json::from_str(message).ok()?;
    let is_plugin = message["reason"] == "compiler-artifact"
        && same_file(message["manifest_path"].as_str()?, manifest)
        && texts(&message["target"]["crate_types"]).any(|crate_type| crate_type == "cdylib");
    if !is_plugin {
        return None;
    }
    texts(&message["filenames"])
        .map(PathBuf::from)
        .find(|path| {
            path.extension()
                .is_some_and(|extension| extension == "wasm")
        })
}

fn texts(list: &serde_json::Value) -> impl Iterator<Item = &str> {
    list.as_array()
        .into_iter()
        .flatten()
        .filter_map(serde_json::Value::as_str)
}

fn same_file(path: &str, other: &Path) -> bool {
    match (std::fs::canonicalize(path), std::fs::canonicalize(other)) {
        (Ok(path), Ok(other)) => path == other,
        _ => false,
    }
}

fn module(manifest_dir: &Path) -> Result<Vec<u8>, Failure> {
    let cargo = std::env::var_os("CARGO").unwrap_or_else(|| "cargo".into());
    let manifest = manifest_dir.join("Cargo.toml");
    let output = Command::new(cargo)
        .args(["build", "--lib", "--release", "--target", TARGET])
        .arg("--message-format=json-render-diagnostics")
        .arg("--manifest-path")
        .arg(&manifest)
        .current_dir(manifest_dir)
        .env_remove("CARGO_TARGET_DIR")
        .env_remove("CARGO_BUILD_TARGET_DIR")
        .env_remove("CARGO_ENCODED_RUSTFLAGS")
        .env_remove("CARGO_BUILD_RUSTFLAGS")
        .env_remove("RUSTFLAGS")
        .env_remove("RUSTC_WRAPPER")
        .env_remove("RUSTC_WORKSPACE_WRAPPER")
        .stderr(Stdio::inherit())
        .output()
        .map_err(Failure::Start)?;
    if !output.status.success() {
        return Err(Failure::Cargo);
    }
    let path = String::from_utf8_lossy(&output.stdout)
        .lines()
        .filter_map(|message| plugin_file(message, &manifest))
        .next_back()
        .ok_or(Failure::NoPlugin)?;
    std::fs::read(path).map_err(|_| Failure::NoPlugin)
}

/// Returns the plugin of the package in `manifest_dir`, built and wrapped into a component.
///
/// The build is a release build of the library for `wasm32-unknown-unknown`.
/// It does not read the flags and the target folder that the environment variables of the
/// calling build name.
///
/// # Errors
///
/// Returns the reason when cargo does not build the package, when the build makes no plugin
/// file, or when the file cannot be wrapped into a component.
pub fn component(manifest_dir: &Path) -> Result<Vec<u8>, Failure> {
    let component = |module: &[u8]| {
        wit_component::ComponentEncoder::default()
            .module(module)?
            .validate(true)
            .encode()
    };
    component(&module(manifest_dir)?).map_err(|error| Failure::Component(format!("{error:#}")))
}
