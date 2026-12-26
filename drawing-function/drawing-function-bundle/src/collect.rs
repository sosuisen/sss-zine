use std::collections::HashSet;
use std::ffi::OsStr;
use std::io::ErrorKind;
use std::path::{Path, PathBuf};

use drawing_function_host::Host;

use crate::{Entry, LICENSES, Problem};

const LICENSE: &str = "LICENSE";

fn io(error: &std::io::Error, path: &Path) -> Problem {
    Problem::Io(format!("{}: {error}", path.display()))
}

fn plugin_file(download: &Path, entry: &Entry) -> Result<PathBuf, Problem> {
    let missing = || Problem::PluginFile(entry.repository.clone());
    let mut files = std::fs::read_dir(download)
        .map_err(|_| missing())?
        .flatten()
        .map(|file| file.path())
        .filter(|path| {
            path.extension()
                .is_some_and(|extension| extension == "wasm")
        });
    match (files.next(), files.next()) {
        (Some(file), None) => Ok(file),
        _ => Err(missing()),
    }
}

fn check(plugin: &[u8], entry: &Entry) -> Result<String, Problem> {
    let repository = || entry.repository.clone();
    let location = entry.repository.as_str();
    let mut host = Host::new();
    let metadata = host
        .load(location, plugin)
        .map_err(|problem| Problem::Load {
            repository: repository(),
            problem,
        })?;
    let usage = host
        .usage(location, None)
        .map_err(|failure| Problem::Usage {
            repository: repository(),
            failure,
        })?;
    if usage.plugin_version != entry.plugin_version {
        return Err(Problem::OtherVersion {
            repository: repository(),
            listed: entry.plugin_version,
            found: usage.plugin_version,
        });
    }
    if metadata.namespace != entry.owner().to_ascii_lowercase() {
        return Err(Problem::Namespace {
            repository: repository(),
            namespace: metadata.namespace,
        });
    }
    Ok(metadata.namespace)
}

fn stem<'a>(name: &'a str, namespace: &str) -> Option<&'a str> {
    let stem = name.strip_suffix(".wasm")?;
    let rest = stem.strip_prefix(namespace)?.strip_prefix('.')?;
    let is_name_character =
        |character: char| character.is_ascii_alphanumeric() || "_-".contains(character);
    (!rest.is_empty() && rest.chars().all(is_name_character)).then_some(stem)
}

fn write(path: &Path, content: &[u8]) -> Result<(), Problem> {
    let folder = path.parent().unwrap_or(path);
    std::fs::create_dir_all(folder)
        .and_then(|()| std::fs::write(path, content))
        .map_err(|error| io(&error, path))
}

/// Returns the plugin files that were put into the folder `bundle`, in the order of `entries`.
///
/// The download of the entry with the number `n` is the folder `n` in `downloads`. It holds the
/// plugin file of the Release and the `LICENSE` file of the repository. Each plugin is checked
/// in the host: it loads, its `usage` gives the plugin version of the entry, and its namespace
/// is the owner of the repository in lower case.
///
/// `bundle` is removed first. A plugin file goes into the folder of its entry, and its
/// license becomes `LICENSES/<file name without .wasm>-LICENSE`. After a problem, `bundle`
/// is removed again.
///
/// # Errors
///
/// Returns the first problem: a download without just one `.wasm` file or without a license that has text, a
/// plugin that does not pass a check, a plugin file that is not named
/// `<namespace>.<name>.wasm`, two plugin files whose names differ at most in case, or a file that cannot be
/// read or written.
///
/// # Panics
///
/// Panics when wasmtime cannot run on this machine.
pub fn collect(
    entries: &[Entry],
    downloads: &Path,
    bundle: &Path,
) -> Result<Vec<PathBuf>, Problem> {
    remove(bundle)?;
    let files = lay_out(entries, downloads, bundle);
    if files.is_err() {
        remove(bundle)?;
    }
    files
}

fn remove(bundle: &Path) -> Result<(), Problem> {
    match std::fs::remove_dir_all(bundle) {
        Err(error) if error.kind() != ErrorKind::NotFound => Err(io(&error, bundle)),
        _ => Ok(()),
    }
}

fn lay_out(entries: &[Entry], downloads: &Path, bundle: &Path) -> Result<Vec<PathBuf>, Problem> {
    let mut names = HashSet::new();
    let mut files = Vec::new();
    for (number, entry) in entries.iter().enumerate() {
        let download = downloads.join(number.to_string());
        let source = plugin_file(&download, entry)?;
        let license = std::fs::read(download.join(LICENSE))
            .ok()
            .filter(|license| !license.trim_ascii().is_empty())
            .ok_or_else(|| Problem::License(entry.repository.clone()))?;
        let plugin = std::fs::read(&source).map_err(|error| io(&error, &source))?;
        let namespace = check(&plugin, entry)?;
        let name = source
            .file_name()
            .and_then(OsStr::to_str)
            .unwrap_or_default();
        let stem = stem(name, &namespace).ok_or_else(|| Problem::FileName(name.to_string()))?;
        if !names.insert(name.to_ascii_lowercase()) {
            return Err(Problem::Twice(name.to_string()));
        }
        let file = bundle
            .join(entry.folder.as_deref().unwrap_or_default())
            .join(name);
        write(&file, &plugin)?;
        write(
            &bundle.join(LICENSES).join(format!("{stem}-{LICENSE}")),
            &license,
        )?;
        files.push(file);
    }
    Ok(files)
}
