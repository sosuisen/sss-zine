use serde::Serialize;
use serde_json::Value;

use crate::{LetterSpacing, LineHeight, RgbColor, SheetSize, TextAlign, text_format::TextFormat};

#[derive(Serialize)]
struct SettingsFile<'a> {
    sheet_width: u32,
    sheet_height: u32,
    font_family: Option<&'a str>,
    background: String,
    text_color: String,
    text_bold: bool,
    text_italic: bool,
    text_align: &'static str,
    text_letter_spacing: i32,
    text_line_height: Option<u32>,
}

#[derive(Default)]
pub(crate) struct Settings {
    pub(crate) last_sheet_size: Option<SheetSize>,
    pub(crate) last_font_family: Option<String>,
    pub(crate) last_background: Option<RgbColor>,
    pub(crate) last_text_color: Option<RgbColor>,
    pub(crate) last_text_format: TextFormat,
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
        last_background: file
            .get("background")
            .and_then(Value::as_str)
            .and_then(RgbColor::from_hex),
        last_text_color: file
            .get("text_color")
            .and_then(Value::as_str)
            .and_then(RgbColor::from_hex),
        last_text_format: TextFormat {
            bold: flag(&file, "text_bold"),
            italic: flag(&file, "text_italic"),
            align: file
                .get("text_align")
                .and_then(Value::as_str)
                .and_then(TextAlign::from_name)
                .unwrap_or_default(),
            letter_spacing: file
                .get("text_letter_spacing")
                .and_then(Value::as_i64)
                .and_then(|percent| i32::try_from(percent).ok())
                .and_then(|percent| LetterSpacing::new(percent).ok())
                .unwrap_or_default(),
            line_height: file
                .get("text_line_height")
                .and_then(Value::as_u64)
                .and_then(|percent| u32::try_from(percent).ok())
                .and_then(|percent| LineHeight::new(percent).ok())
                .unwrap_or_default(),
        },
    }
}

fn flag(file: &Value, name: &str) -> bool {
    file.get(name).and_then(Value::as_bool).unwrap_or_default()
}

pub(crate) fn settings_of(
    last_sheet_size: SheetSize,
    last_font_family: Option<&str>,
    last_background: RgbColor,
    last_text_color: RgbColor,
    last_text_format: TextFormat,
) -> String {
    let file = SettingsFile {
        sheet_width: last_sheet_size.width(),
        sheet_height: last_sheet_size.height(),
        font_family: last_font_family,
        background: last_background.to_hex(),
        text_color: last_text_color.to_hex(),
        text_bold: last_text_format.bold,
        text_italic: last_text_format.italic,
        text_align: last_text_format.align.name(),
        text_letter_spacing: last_text_format.letter_spacing.get(),
        text_line_height: last_text_format.line_height.get(),
    };
    serde_json::to_string_pretty(&file)
        .expect("numbers, a font name and a color always turn into JSON")
}
