//! Builds a drawing function plugin and checks it in the host.
//!
//! The `wasm` command of the plugin template calls [`run`].

mod cargo;
mod check;
mod failure;
mod github;

use std::io::ErrorKind;
use std::path::{Path, PathBuf};
use std::process::ExitCode;

pub use cargo::component;
pub use check::{Checked, argument_sets, check, frame_sizes};
pub use failure::Failure;
pub use github::Github;

/// A plugin file that passed the checks and was written.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Built {
    /// The place of the plugin file.
    pub path: PathBuf,
    /// What the checks found.
    pub checked: Checked,
}

/// Returns the plugin file that `plugin` was written to, after its checks:
/// `<namespace>.<package>.wasm` in `dist`.
///
/// The namespace is the one in the metadata of `plugin`. `owner` is the owner of the
/// repository of the plugin on GitHub, when the build runs there. Its letters are compared in
/// lower case, because a namespace has no upper-case letter.
///
/// # Errors
///
/// Returns the reason when the plugin does not pass a check, when `owner` is not the
/// namespace, or when the file cannot be written. Nothing is written when a check does not
/// pass.
///
/// # Panics
///
/// Panics when wasmtime cannot run on this machine.
pub fn write_checked(
    plugin: &[u8],
    package: &str,
    dist: &Path,
    owner: Option<&str>,
) -> Result<Built, Failure> {
    let checked = check(plugin)?;
    if let Some(owner) = owner.map(str::to_ascii_lowercase)
        && owner != checked.namespace
    {
        return Err(Failure::Owner {
            namespace: checked.namespace,
            owner,
        });
    }
    let path = dist.join(format!("{}.{package}.wasm", checked.namespace));
    std::fs::create_dir_all(dist)
        .and_then(|()| std::fs::write(&path, plugin))
        .map_err(Failure::Write)?;
    Ok(Built { path, checked })
}

fn clean(dist: &Path) -> Result<(), Failure> {
    let entries = match std::fs::read_dir(dist) {
        Ok(entries) => entries,
        Err(error) if error.kind() == ErrorKind::NotFound => return Ok(()),
        Err(error) => return Err(Failure::Clean(error)),
    };
    for entry in entries {
        let path = entry.map_err(Failure::Clean)?.path();
        if path
            .extension()
            .is_some_and(|extension| extension == "wasm")
        {
            std::fs::remove_file(path).map_err(Failure::Clean)?;
        }
    }
    Ok(())
}

/// Returns the plugin file of the package in `manifest_dir`, built, checked and written to
/// `dist`.
///
/// It first removes every `.wasm` file in `dist`. So `dist` holds no plugin file when it
/// fails, and no plugin file but the new one when it passes.
///
/// # Errors
///
/// Returns the reason when `dist` cannot be read, when a `.wasm` file cannot be removed, when
/// the build fails, when the plugin does not pass a check, when `owner` is not the namespace,
/// or when the file cannot be written. See [`write_checked`] for `owner`.
///
/// # Panics
///
/// Panics when wasmtime cannot run on this machine.
pub fn build(
    manifest_dir: &Path,
    package: &str,
    dist: &Path,
    owner: Option<&str>,
) -> Result<Built, Failure> {
    clean(dist)?;
    write_checked(&component(manifest_dir)?, package, dist, owner).inspect_err(|_| {
        let _ = clean(dist);
    })
}

/// Returns the exit code of the build command for the package in `manifest_dir`.
///
/// It is [`run_in`] with the values of GitHub Actions from the environment variables.
///
/// # Panics
///
/// Panics when wasmtime cannot run on this machine.
pub fn run(manifest_dir: &str, package: &str) -> ExitCode {
    let github = Github::read(|name| std::env::var_os(name));
    run_in(manifest_dir, package, &github)
}

/// Returns the exit code of the build command for the package in `manifest_dir`, with the
/// values `github` of GitHub Actions.
///
/// It builds and checks the plugin, and writes it to the `dist` folder of the package.
/// It fails when the owner of the repository is not the namespace of the plugin.
/// It adds the line `plugin_version=<plugin version>` to the output file of the step.
/// When it fails, the `dist` folder holds no plugin file.
/// It prints the place of the file and the number of draw checks, or the reason of the failure.
///
/// # Panics
///
/// Panics when wasmtime cannot run on this machine.
pub fn run_in(manifest_dir: &str, package: &str, github: &Github) -> ExitCode {
    let manifest_dir = Path::new(manifest_dir);
    let dist = manifest_dir.join("dist");
    let built = build(manifest_dir, package, &dist, github.owner.as_deref()).and_then(|built| {
        github
            .tell(&built)
            .inspect_err(|_| {
                let _ = clean(&dist);
            })
            .map(|()| built)
    });
    match built {
        Ok(Built { path, checked }) => {
            println!(
                "Drew \"{}\" with {} sets of arguments. It refused {} of them with validation errors. Drew it with the defaults in {} frame sizes.",
                checked.name, checked.sets, checked.refused, checked.frames
            );
            println!("Wrote {}", path.display());
            ExitCode::SUCCESS
        }
        Err(failure) => {
            eprintln!("error: {failure}");
            ExitCode::FAILURE
        }
    }
}
