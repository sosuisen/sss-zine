//! The file access of sss-zine.
//!
//! This crate runs the effects that the model (`sss-zine-core`) returns.
//! It does not depend on the GUI library.

mod drawing_functions;
mod file_manager;

use std::{
    cell::RefCell,
    fmt,
    fs::{self, File},
    io::{self, Read, Write},
    path::{Path, PathBuf},
    rc::Rc,
};

use drawing_function_host::Host;
use sss_zine_core::{Event, FileEffect};
use tempfile::NamedTempFile;

type FolderOpener = dyn Fn(&Path) -> io::Result<()>;

const SETTINGS_FILE_NAME: &str = "settings.json";
const DRAWING_FUNCTIONS_DIR_NAME: &str = "drawing-functions";

/// The files that the app reads and writes, and the drawing function plugins that it runs.
///
/// A clone shares the compiled plugins with the original.
#[derive(Clone)]
pub struct Infra {
    settings_dir: PathBuf,
    host: Rc<RefCell<Host>>,
    folder_opener: Rc<FolderOpener>,
}

impl fmt::Debug for Infra {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        formatter
            .debug_struct("Infra")
            .field("settings_dir", &self.settings_dir)
            .finish_non_exhaustive()
    }
}

impl Infra {
    /// Makes the file access. `settings_dir` is the folder that keeps the settings file.
    ///
    /// It opens a folder in the file manager of the OS.
    pub fn new(settings_dir: impl Into<PathBuf>) -> Self {
        Self::with(settings_dir, file_manager::open)
    }

    /// Makes the file access that opens a folder with `folder_opener` instead of the file
    /// manager of the OS. `settings_dir` is the folder that keeps the settings file.
    #[cfg(feature = "testing")]
    pub fn with_folder_opener(
        settings_dir: impl Into<PathBuf>,
        folder_opener: impl Fn(&Path) -> io::Result<()> + 'static,
    ) -> Self {
        Self::with(settings_dir, folder_opener)
    }

    fn with(
        settings_dir: impl Into<PathBuf>,
        folder_opener: impl Fn(&Path) -> io::Result<()> + 'static,
    ) -> Self {
        Self {
            settings_dir: settings_dir.into(),
            host: Rc::default(),
            folder_opener: Rc::new(folder_opener),
        }
    }

    /// Returns the content of the settings file, or [`None`] when it cannot be read.
    pub fn read_settings(&self) -> Option<String> {
        fs::read_to_string(self.settings_file()).ok()
    }

    /// Runs an effect, and returns the event that answers it, if the effect has one.
    pub fn run(&self, effect: FileEffect) -> Option<Event> {
        match effect {
            FileEffect::WriteSettings(content) => {
                let _ = self.write_settings(&content);
                None
            }
            FileEffect::ReadFileHead { path, at, size } => {
                let bytes = read_head(&path, size);
                Some(Event::FileHeadRead { path, at, bytes })
            }
            FileEffect::ReadFile { path, at } => {
                let bytes = fs::read(&path).ok();
                Some(Event::FileRead { path, at, bytes })
            }
            FileEffect::ReadBackgroundImageHead { path, size } => {
                let bytes = read_head(&path, size);
                Some(Event::BackgroundImageHeadRead { path, bytes })
            }
            FileEffect::ReadBackgroundImage { path } => {
                let bytes = fs::read(&path).ok();
                Some(Event::BackgroundImageRead { path, bytes })
            }
            FileEffect::WriteSaveFile { path, bytes } => {
                let succeeded = replace_file(&path, &bytes).is_ok();
                Some(Event::SaveFileWritten { path, succeeded })
            }
            FileEffect::WriteExportFile { path, bytes } => {
                let succeeded = replace_file(&path, &bytes).is_ok();
                Some(Event::ExportFileWritten { path, succeeded })
            }
            FileEffect::ReadSaveFile { path, max_size } => {
                let bytes = read_within(&path, max_size);
                Some(Event::SaveFileRead { path, bytes })
            }
            FileEffect::ReadDrawingFunctions => Some(Event::DrawingFunctionsRead(
                drawing_functions::list(&self.drawing_functions_dir()),
            )),
            FileEffect::OpenDrawingFunctionsFolder => {
                let folder = self.drawing_functions_dir();
                let succeeded =
                    fs::create_dir_all(&folder).is_ok() && (self.folder_opener)(&folder).is_ok();
                Some(Event::DrawingFunctionsFolderOpened { succeeded })
            }
            FileEffect::CallUsage {
                plugin,
                plugin_version,
            } => Some(Event::UsageReturned(drawing_functions::usage(
                &mut self.host.borrow_mut(),
                &self.drawing_functions_dir(),
                &plugin,
                plugin_version,
            ))),
            FileEffect::CallDraw {
                plugin,
                plugin_version,
                arguments,
                frame,
            } => Some(Event::DrawReturned(drawing_functions::draw(
                &mut self.host.borrow_mut(),
                &self.drawing_functions_dir(),
                &plugin,
                plugin_version,
                &arguments,
                frame,
            ))),
        }
    }

    fn drawing_functions_dir(&self) -> PathBuf {
        self.settings_dir.join(DRAWING_FUNCTIONS_DIR_NAME)
    }

    fn settings_file(&self) -> PathBuf {
        self.settings_dir.join(SETTINGS_FILE_NAME)
    }

    fn write_settings(&self, content: &str) -> io::Result<()> {
        fs::create_dir_all(&self.settings_dir)?;
        fs::write(self.settings_file(), content)
    }
}

fn read_head(path: &Path, size: u64) -> Option<Vec<u8>> {
    let mut bytes = Vec::new();
    File::open(path)
        .ok()?
        .take(size)
        .read_to_end(&mut bytes)
        .ok()?;
    Some(bytes)
}

fn read_within(path: &Path, max_size: u64) -> Option<Vec<u8>> {
    let mut bytes = Vec::new();
    File::open(path)
        .ok()?
        .take(max_size.saturating_add(1))
        .read_to_end(&mut bytes)
        .ok()?;
    let size = u64::try_from(bytes.len()).ok()?;
    (size <= max_size).then_some(bytes)
}

fn replace_file(path: &Path, bytes: &[u8]) -> io::Result<()> {
    let mut file = NamedTempFile::new_in(path.parent().unwrap_or(path))?;
    file.write_all(bytes)?;
    file.persist(path)?;
    Ok(())
}
