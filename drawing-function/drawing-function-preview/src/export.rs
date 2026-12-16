//! The export of the plugin file into the plugin folder of the app.

use std::{
    fmt,
    path::{Path, PathBuf},
    process::{Command, Stdio},
    sync::Arc,
};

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
    /// It runs `cargo wasm` in `manifest_dir`. Then it copies `dist/<package>.wasm` into the
    /// destination under `plugin_folder`.
    #[must_use]
    pub fn of_package(manifest_dir: &Path, package: &str, plugin_folder: PathBuf) -> Self {
        let (manifest_dir, package) = (manifest_dir.to_path_buf(), package.to_owned());
        let root = plugin_folder.clone();
        Self::new(plugin_folder, move |subfolder| {
            build(&manifest_dir)?;
            copy(
                &manifest_dir.join("dist").join(format!("{package}.wasm")),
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
    let cargo = std::env::var_os("CARGO").unwrap_or_else(|| "cargo".into());
    let output = Command::new(cargo)
        .arg("wasm")
        .current_dir(manifest_dir)
        .stdin(Stdio::null())
        .output()
        .map_err(|error| format!("Cannot start cargo: {error}"))?;
    let errors = String::from_utf8_lossy(&output.stderr);
    eprint!("{errors}");
    if output.status.success() {
        Ok(())
    } else {
        Err(format!(
            "cargo wasm failed.\n{}",
            last_lines(&errors, KEPT_LINES)
        ))
    }
}

fn copy(file: &Path, folder: &Path) -> Result<PathBuf, String> {
    std::fs::create_dir_all(folder)
        .map_err(|error| format!("Cannot make the folder {}: {error}", folder.display()))?;
    let copied = folder.join(file.file_name().unwrap_or_default());
    std::fs::copy(file, &copied)
        .map_err(|error| format!("Cannot copy {}: {error}", file.display()))?;
    Ok(copied)
}
