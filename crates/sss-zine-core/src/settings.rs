use serde::{Deserialize, Serialize};

use crate::SheetSize;

#[derive(Serialize, Deserialize)]
struct SettingsFile {
    sheet_width: u32,
    sheet_height: u32,
}

pub(crate) fn last_sheet_size(settings: &str) -> Option<SheetSize> {
    let file: SettingsFile = serde_json::from_str(settings).ok()?;
    SheetSize::new(file.sheet_width, file.sheet_height).ok()
}

pub(crate) fn settings_of(last_sheet_size: SheetSize) -> String {
    let file = SettingsFile {
        sheet_width: last_sheet_size.width(),
        sheet_height: last_sheet_size.height(),
    };
    serde_json::to_string_pretty(&file).expect("a struct of two numbers always turns into JSON")
}
