use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};

use crate::Failure;

const TARGET: &str = "wasm32-unknown-unknown";

fn plugin_file(message: &str) -> Option<PathBuf> {
    let message: serde_json::Value = serde_json::from_str(message).ok()?;
    if message["reason"] != "compiler-artifact" {
        return None;
    }
    message["filenames"]
        .as_array()?
        .iter()
        .filter_map(serde_json::Value::as_str)
        .map(PathBuf::from)
        .find(|path| {
            path.extension()
                .is_some_and(|extension| extension == "wasm")
        })
}

fn module(manifest_dir: &Path) -> Result<Vec<u8>, Failure> {
    let cargo = std::env::var_os("CARGO").unwrap_or_else(|| "cargo".into());
    // The flags and the folders of the build that runs this command belong to another target.
    let output = Command::new(cargo)
        .args(["build", "--lib", "--release", "--target", TARGET])
        .arg("--message-format=json-render-diagnostics")
        // Without the path, cargo would look for a package in the folders above.
        .arg("--manifest-path")
        .arg(manifest_dir.join("Cargo.toml"))
        .current_dir(manifest_dir)
        .env_remove("CARGO_TARGET_DIR")
        .env_remove("CARGO_BUILD_TARGET_DIR")
        .env_remove("CARGO_ENCODED_RUSTFLAGS")
        .env_remove("RUSTFLAGS")
        .env_remove("RUSTC_WRAPPER")
        .env_remove("RUSTC_WORKSPACE_WRAPPER")
        .stderr(Stdio::inherit())
        .output()
        .map_err(|_| Failure::Cargo)?;
    if !output.status.success() {
        return Err(Failure::Cargo);
    }
    let path = String::from_utf8_lossy(&output.stdout)
        .lines()
        .filter_map(plugin_file)
        .next_back()
        .ok_or(Failure::NoPlugin)?;
    std::fs::read(path).map_err(|_| Failure::NoPlugin)
}

/// Builds the plugin of the package in `manifest_dir` and returns it as a component.
///
/// The build is a release build of the library for `wasm32-unknown-unknown`.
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
