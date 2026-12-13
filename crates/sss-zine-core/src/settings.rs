use serde::Serialize;
use serde_json::Value;

use crate::SheetSize;

#[derive(Serialize)]
struct SettingsFile<'a> {
    sheet_width: u32,
    sheet_height: u32,
    font_family: Option<&'a str>,
}

#[derive(Default)]
pub(crate) struct Settings {
    pub(crate) last_sheet_size: Option<SheetSize>,
    pub(crate) last_font_family: Option<String>,
}

pub(crate) fn read_settings(settings: &str) -> Settings {
    let Ok(file) = serde_json::from_str::<Value>(settings) else {
        return Settings::default();
    };
    let side = |name| {
        file.get(name)
            .and_then(Value::as_u64)
            .and_then(|side| u32::try_from(side).ok())
    };
    Settings {
        last_sheet_size: side("sheet_width")
            .zip(side("sheet_height"))
            .and_then(|(width, height)| SheetSize::new(width, height).ok()),
        last_font_family: file
            .get("font_family")
            .and_then(Value::as_str)
            .filter(|family| !family.is_empty())
            .map(str::to_owned),
    }
}

pub(crate) fn settings_of(last_sheet_size: SheetSize, last_font_family: Option<&str>) -> String {
    let file = SettingsFile {
        sheet_width: last_sheet_size.width(),
        sheet_height: last_sheet_size.height(),
        font_family: last_font_family,
    };
    serde_json::to_string_pretty(&file).expect("two numbers and a font name always turn into JSON")
}
