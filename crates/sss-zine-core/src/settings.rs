use serde::{Deserialize, Serialize};

use crate::SheetSize;

#[derive(Serialize, Deserialize)]
struct SettingsFile {
    sheet_width: u32,
    sheet_height: u32,
    #[serde(default)]
    font_family: Option<String>,
}

#[derive(Default)]
pub(crate) struct Settings {
    pub(crate) last_sheet_size: Option<SheetSize>,
    pub(crate) last_font_family: Option<String>,
}

pub(crate) fn read_settings(settings: &str) -> Option<Settings> {
    let file: SettingsFile = serde_json::from_str(settings).ok()?;
    Some(Settings {
        last_sheet_size: SheetSize::new(file.sheet_width, file.sheet_height).ok(),
        last_font_family: file.font_family,
    })
}

pub(crate) fn settings_of(last_sheet_size: SheetSize, last_font_family: Option<&str>) -> String {
    let file = SettingsFile {
        sheet_width: last_sheet_size.width(),
        sheet_height: last_sheet_size.height(),
        font_family: last_font_family.map(str::to_owned),
    };
    serde_json::to_string_pretty(&file).expect("two numbers and a font name always turn into JSON")
}
