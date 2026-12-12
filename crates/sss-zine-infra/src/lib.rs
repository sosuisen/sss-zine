//! The file access of sss-zine.
//!
//! This crate runs the effects that the model (`sss-zine-core`) returns.
//! It does not depend on the GUI library.

use std::{fs, io, path::PathBuf};

use sss_zine_core::{Event, FileEffect};

const SETTINGS_FILE_NAME: &str = "settings.json";

/// The files that the app reads and writes.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Infra {
    settings_dir: PathBuf,
}

impl Infra {
    /// Makes the file access. `settings_dir` is the folder that keeps the settings file.
    pub fn new(settings_dir: impl Into<PathBuf>) -> Self {
        Self {
            settings_dir: settings_dir.into(),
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
            FileEffect::ReadFile { path, at } => {
                let bytes = fs::read(&path).ok();
                Some(Event::FileRead { path, at, bytes })
            }
            FileEffect::WriteSaveFile { path, bytes } => {
                let succeeded = fs::write(&path, bytes).is_ok();
                Some(Event::SaveFileWritten { path, succeeded })
            }
        }
    }

    fn settings_file(&self) -> PathBuf {
        self.settings_dir.join(SETTINGS_FILE_NAME)
    }

    fn write_settings(&self, content: &str) -> io::Result<()> {
        fs::create_dir_all(&self.settings_dir)?;
        fs::write(self.settings_file(), content)
    }
}
