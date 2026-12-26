//! The export of the plugin file into the plugin folder of the app.

use std::{
    ffi::OsStr,
    fmt,
    io::{self, BufRead, BufReader},
    path::{Path, PathBuf},
    process::{ChildStderr, Command, Stdio},
    sync::Arc,
};

use drawing_function_api::is_namespace;

use crate::model::{accepts_destination, destination_folder, last_lines};

const SETTINGS_DIR_NAME: &str = ".sss-zine";
const DRAWING_FUNCTIONS_DIR_NAME: &str = "drawing-functions";
const KEPT_LINES: usize = 12;
pub(crate) const REFUSED: &str =
    "Do not start with \"/\" or \"-\". Do not use \"..\", \"\\\" or \":\".";

type ExportFn = dyn Fn(&str) -> Result<PathBuf, String> + Send + Sync;

/// What the Export button of the preview window calls.
#[derive(Clone)]
pub struct Exporter {
    plugin_folder: PathBuf,
    export: Arc<ExportFn>,
}

impl Exporter {
    /// Returns an exporter that calls `export` with the subfolder of the destination.
    ///
    /// `plugin_folder` is the folder that the window shows as the root of the destination.
    /// `export` returns the path of the copied file, or the reason of the failure.
    #[must_use]
    pub fn new(
        plugin_folder: PathBuf,
        export: impl Fn(&str) -> Result<PathBuf, String> + Send + Sync + 'static,
    ) -> Self {
        Self {
            plugin_folder,
            export: Arc::new(export),
        }
    }

    /// Returns the exporter of the package `package` in the folder `manifest_dir`.
    ///
    /// It runs `cargo wasm` in `manifest_dir`. Then it copies the plugin file of the package,
    /// `dist/<namespace>.<package>.wasm`, into the destination under `plugin_folder`. The
    /// namespace is the one that `cargo wasm` gave the file.
    #[must_use]
    pub fn of_package(manifest_dir: &Path, package: &str, plugin_folder: PathBuf) -> Self {
        let (manifest_dir, package) = (manifest_dir.to_path_buf(), package.to_owned());
        let root = plugin_folder.clone();
        Self::new(plugin_folder, move |subfolder| {
            build(&manifest_dir)?;
            copy(
                &built_file(&manifest_dir.join("dist"), &package)?,
                &destination_folder(&root, subfolder),
            )
        })
    }

    /// Returns the folder that holds the destinations.
    #[must_use]
    pub fn plugin_folder(&self) -> &Path {
        &self.plugin_folder
    }

    /// Builds the plugin file and copies it into `subfolder` of the plugin folder.
    ///
    /// Returns the path of the copied file. This call blocks until the build ends.
    ///
    /// # Errors
    ///
    /// Returns the reason as a text when [`accepts_destination`] refuses `subfolder`, or when
    /// the build or the copy fails.
    pub fn export(&self, subfolder: &str) -> Result<PathBuf, String> {
        if !accepts_destination(subfolder) {
            return Err(REFUSED.to_owned());
        }
        (self.export)(subfolder)
    }
}

impl fmt::Debug for Exporter {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        formatter
            .debug_struct("Exporter")
            .field("plugin_folder", &self.plugin_folder)
            .finish_non_exhaustive()
    }
}

impl PartialEq for Exporter {
    fn eq(&self, other: &Self) -> bool {
        self.plugin_folder == other.plugin_folder && Arc::ptr_eq(&self.export, &other.export)
    }
}

/// Returns the plugin folder of the app: `.sss-zine/drawing-functions` in the home folder.
#[must_use]
pub fn plugin_folder() -> PathBuf {
    std::env::home_dir()
        .unwrap_or_default()
        .join(SETTINGS_DIR_NAME)
        .join(DRAWING_FUNCTIONS_DIR_NAME)
}

fn build(manifest_dir: &Path) -> Result<(), String> {
    let cannot_start = |error: io::Error| format!("Cannot start cargo: {error}");
    let cargo = std::env::var_os("CARGO").unwrap_or_else(|| "cargo".into());
    let mut child = Command::new(cargo)
        .arg("wasm")
        .current_dir(manifest_dir)
        .stdin(Stdio::null())
        .stdout(Stdio::null())
        .stderr(Stdio::piped())
        .spawn()
        .map_err(cannot_start)?;
    let errors = child.stderr.take().map(pass_on).unwrap_or_default();
    if child.wait().map_err(cannot_start)?.success() {
        Ok(())
    } else {
        Err(format!(
            "cargo wasm failed.\n{}",
            last_lines(&errors, KEPT_LINES)
        ))
    }
}

fn built_file(dist: &Path, package: &str) -> Result<PathBuf, String> {
    let ending = format!(".{package}.wasm");
    let has_a_namespace = |path: &PathBuf| {
        path.file_name()
            .and_then(OsStr::to_str)
            .and_then(|name| name.strip_suffix(&ending))
            .is_some_and(is_namespace)
    };
    std::fs::read_dir(dist)
        .into_iter()
        .flatten()
        .flatten()
        .map(|entry| entry.path())
        .filter(has_a_namespace)
        .min()
        .ok_or_else(|| {
            format!(
                "Cannot find the plugin file {}",
                dist.join(format!("*{ending}")).display()
            )
        })
}

fn pass_on(errors: ChildStderr) -> String {
    let mut all = String::new();
    for line in BufReader::new(errors).split(b'\n').map_while(Result::ok) {
        let line = String::from_utf8_lossy(&line);
        eprintln!("{line}");
        all.push_str(&line);
        all.push('\n');
    }
    all
}

fn copy(file: &Path, folder: &Path) -> Result<PathBuf, String> {
    std::fs::create_dir_all(folder)
        .map_err(|error| format!("Cannot make the folder {}: {error}", folder.display()))?;
    let copied = folder.join(file.file_name().unwrap_or_default());
    std::fs::copy(file, &copied)
        .map_err(|error| format!("Cannot copy {}: {error}", file.display()))?;
    Ok(copied)
}
