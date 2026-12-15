//! Builds a drawing function plugin and checks it in the host.
//!
//! The `wasm` command of the plugin template calls [`run`].

mod cargo;
mod check;
mod failure;

use std::path::{Path, PathBuf};
use std::process::ExitCode;

pub use cargo::component;
pub use check::{Checked, argument_sets, check};
pub use failure::Failure;

/// Checks `plugin` and writes it to `dist` as `<package>.wasm`.
///
/// # Errors
///
/// Returns the reason when the plugin does not pass a check, or when the file cannot be
/// written. Nothing is written when a check does not pass.
pub fn write_checked(plugin: &[u8], package: &str, dist: &Path) -> Result<PathBuf, Failure> {
    check(plugin)?;
    let path = dist.join(format!("{package}.wasm"));
    std::fs::create_dir_all(dist)
        .and_then(|()| std::fs::write(&path, plugin))
        .map_err(Failure::Write)?;
    Ok(path)
}

/// Builds the plugin of the package in `manifest_dir`, checks it, and writes it to `dist`.
///
/// # Errors
///
/// Returns the reason when the build fails, when the plugin does not pass a check, or when
/// the file cannot be written. Nothing is written to `dist` then.
pub fn build(manifest_dir: &Path, package: &str, dist: &Path) -> Result<PathBuf, Failure> {
    write_checked(&component(manifest_dir)?, package, dist)
}

/// Runs the build command for the package in `manifest_dir` and says what happened.
///
/// The plugin file goes to the `dist` folder of the package.
pub fn run(manifest_dir: &str, package: &str) -> ExitCode {
    let manifest_dir = Path::new(manifest_dir);
    match build(manifest_dir, package, &manifest_dir.join("dist")) {
        Ok(path) => {
            println!("Wrote {}", path.display());
            ExitCode::SUCCESS
        }
        Err(failure) => {
            eprintln!("error: {failure}");
            ExitCode::FAILURE
        }
    }
}
