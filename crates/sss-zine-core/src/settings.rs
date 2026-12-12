//! The settings that stay between launches.

use std::{fs, io, path::Path};

use serde::{Deserialize, Serialize};

use crate::SheetSize;

const FILE_NAME: &str = "settings.json";

/// The content of `settings.json`.
#[derive(Serialize, Deserialize)]
struct SettingsFile {
    sheet_width: u32,
    sheet_height: u32,
}

/// Reads the size of the last sheet from the settings folder.
///
/// A missing or broken file gives the default size. The file only saves typing, so a bad
/// file must not stop the launch.
pub(crate) fn load_last_sheet_size(dir: &Path) -> SheetSize {
    read(dir).unwrap_or_default()
}

fn read(dir: &Path) -> Option<SheetSize> {
    let text = fs::read_to_string(dir.join(FILE_NAME)).ok()?;
    let file: SettingsFile = serde_json::from_str(&text).ok()?;
    SheetSize::new(file.sheet_width, file.sheet_height).ok()
}

/// Writes the size of the last sheet to the settings folder. Makes the folder if needed.
pub(crate) fn save_last_sheet_size(dir: &Path, size: SheetSize) -> io::Result<()> {
    let file = SettingsFile {
        sheet_width: size.width(),
        sheet_height: size.height(),
    };
    fs::create_dir_all(dir)?;
    fs::write(dir.join(FILE_NAME), serde_json::to_string_pretty(&file)?)
}
