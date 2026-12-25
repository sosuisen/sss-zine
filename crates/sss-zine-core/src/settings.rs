use serde::Serialize;
use serde_json::Value;

use crate::{
    Language,
    dialog_position::{DialogPosition, DialogPositions},
    window_size::WindowSize,
};
use sss_zine_document::{
    FontSize, LetterSpacing, LineHeight, RgbColor, ShadowBlur, ShadowOffset, SheetSize, TextAlign,
    TextFormat, TextShadow,
};

#[derive(Serialize)]
struct SettingsFile<'a> {
    sheet_width: u32,
    sheet_height: u32,
    font_family: Option<&'a str>,
    font_size: u32,
    background: String,
    text_color: String,
    text_bold: bool,
    text_italic: bool,
    text_align: &'static str,
    text_shadow: bool,
    text_shadow_x: i32,
    text_shadow_y: i32,
    text_shadow_blur: u32,
    text_shadow_color: String,
    text_letter_spacing: i32,
    text_line_height: Option<u32>,
    keeps_ratio: bool,
    color_history: Vec<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    window_width: Option<f32>,
    #[serde(skip_serializing_if = "Option::is_none")]
    window_height: Option<f32>,
    #[serde(skip_serializing_if = "Option::is_none")]
    format_dialog_left: Option<f32>,
    #[serde(skip_serializing_if = "Option::is_none")]
    format_dialog_top: Option<f32>,
    #[serde(skip_serializing_if = "Option::is_none")]
    drawing_options_dialog_left: Option<f32>,
    #[serde(skip_serializing_if = "Option::is_none")]
    drawing_options_dialog_top: Option<f32>,
    language: &'static str,
    shows_start_screen: bool,
}

/// The largest number of colors that the color history keeps.
///
/// See [`Model::color_history`](crate::Model::color_history).
pub const COLOR_HISTORY_LIMIT: usize = 16;

pub(crate) struct Settings {
    pub(crate) last_sheet_size: Option<SheetSize>,
    pub(crate) last_font_family: Option<String>,
    pub(crate) last_font_size: FontSize,
    pub(crate) last_background: Option<RgbColor>,
    pub(crate) last_text_color: Option<RgbColor>,
    pub(crate) last_text_format: TextFormat,
    pub(crate) last_text_shadow: TextShadow,
    pub(crate) keeps_ratio: bool,
    pub(crate) color_history: Vec<RgbColor>,
    pub(crate) window_size: Option<WindowSize>,
    pub(crate) dialog_positions: DialogPositions,
    pub(crate) language: Option<Language>,
    pub(crate) shows_start_screen: bool,
}

pub(crate) struct Kept<'a> {
    pub(crate) sheet_size: SheetSize,
    pub(crate) font_family: Option<&'a str>,
    pub(crate) font_size: FontSize,
    pub(crate) background: RgbColor,
    pub(crate) text_color: RgbColor,
    pub(crate) text_format: TextFormat,
    pub(crate) text_shadow: TextShadow,
    pub(crate) keeps_ratio: bool,
    pub(crate) color_history: &'a [RgbColor],
    pub(crate) window_size: Option<WindowSize>,
    pub(crate) dialog_positions: DialogPositions,
    pub(crate) language: Language,
    pub(crate) shows_start_screen: bool,
}

impl Default for Settings {
    fn default() -> Self {
        Self {
            last_sheet_size: None,
            last_font_family: None,
            last_font_size: FontSize::default(),
            last_background: None,
            last_text_color: None,
            last_text_format: TextFormat::default(),
            last_text_shadow: TextShadow::default(),
            keeps_ratio: true,
            color_history: Vec::new(),
            window_size: None,
            dialog_positions: DialogPositions::default(),
            language: None,
            shows_start_screen: true,
        }
    }
}

pub(crate) fn read_settings(settings: &str) -> Settings {
    let Ok(file) = serde_json::from_str::<Value>(settings) else {
        return Settings::default();
    };
    let whole_number = |name| {
        file.get(name)
            .and_then(Value::as_u64)
            .and_then(|number| u32::try_from(number).ok())
    };
    Settings {
        last_sheet_size: whole_number("sheet_width")
            .zip(whole_number("sheet_height"))
            .and_then(|(width, height)| SheetSize::new(width, height).ok()),
        last_font_family: file
            .get("font_family")
            .and_then(Value::as_str)
            .filter(|family| !family.is_empty())
            .map(str::to_owned),
        last_font_size: whole_number("font_size")
            .and_then(|size| FontSize::new(size).ok())
            .unwrap_or_default(),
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
        last_text_shadow: read_shadow(&file),
        keeps_ratio: file
            .get("keeps_ratio")
            .and_then(Value::as_bool)
            .unwrap_or(true),
        color_history: read_color_history(&file),
        window_size: read_window_size(&file),
        dialog_positions: DialogPositions {
            format: read_dialog_position(&file, "format_dialog_left", "format_dialog_top"),
            drawing_options: read_dialog_position(
                &file,
                "drawing_options_dialog_left",
                "drawing_options_dialog_top",
            ),
        },
        language: file
            .get("language")
            .and_then(Value::as_str)
            .and_then(Language::from_tag),
        shows_start_screen: file
            .get("shows_start_screen")
            .and_then(Value::as_bool)
            .unwrap_or(true),
    }
}

fn read_window_size(file: &Value) -> Option<WindowSize> {
    let side = |name| file.get(name).and_then(Value::as_f64);
    let (width, height) = side("window_width").zip(side("window_height"))?;
    WindowSize::new(width as f32, height as f32).ok()
}

fn read_dialog_position(file: &Value, left: &str, top: &str) -> Option<DialogPosition> {
    let distance = |name| file.get(name).and_then(Value::as_f64);
    let (left, top) = distance(left).zip(distance(top))?;
    DialogPosition::new(left as f32, top as f32).ok()
}

fn read_color_history(file: &Value) -> Vec<RgbColor> {
    let codes = file.get("color_history").and_then(Value::as_array);
    let colors = codes
        .into_iter()
        .flatten()
        .filter_map(Value::as_str)
        .filter_map(RgbColor::from_hex);
    let mut history = Vec::new();
    for color in colors {
        if !history.contains(&color) {
            history.push(color);
        }
    }
    history.truncate(COLOR_HISTORY_LIMIT);
    history
}

fn flag(file: &Value, name: &str) -> bool {
    file.get(name).and_then(Value::as_bool).unwrap_or_default()
}

fn read_shadow(file: &Value) -> TextShadow {
    let default = TextShadow::default();
    let offset = |name: &str| {
        file.get(name)
            .and_then(Value::as_i64)
            .and_then(|percent| i32::try_from(percent).ok())
            .and_then(|percent| ShadowOffset::new(percent).ok())
            .unwrap_or_default()
    };
    TextShadow::new(
        flag(file, "text_shadow"),
        offset("text_shadow_x"),
        offset("text_shadow_y"),
        file.get("text_shadow_blur")
            .and_then(Value::as_u64)
            .and_then(|percent| u32::try_from(percent).ok())
            .and_then(|percent| ShadowBlur::new(percent).ok())
            .unwrap_or_default(),
        file.get("text_shadow_color")
            .and_then(Value::as_str)
            .and_then(RgbColor::from_hex)
            .unwrap_or(default.color()),
    )
}

pub(crate) fn settings_of(kept: &Kept) -> String {
    let file = SettingsFile {
        sheet_width: kept.sheet_size.width(),
        sheet_height: kept.sheet_size.height(),
        font_family: kept.font_family,
        font_size: kept.font_size.get(),
        background: kept.background.to_hex(),
        text_color: kept.text_color.to_hex(),
        text_bold: kept.text_format.bold,
        text_italic: kept.text_format.italic,
        text_align: kept.text_format.align.name(),
        text_shadow: kept.text_shadow.is_on(),
        text_shadow_x: kept.text_shadow.x().get(),
        text_shadow_y: kept.text_shadow.y().get(),
        text_shadow_blur: kept.text_shadow.blur().get(),
        text_shadow_color: kept.text_shadow.color().to_hex(),
        text_letter_spacing: kept.text_format.letter_spacing.get(),
        text_line_height: kept.text_format.line_height.get(),
        keeps_ratio: kept.keeps_ratio,
        color_history: kept
            .color_history
            .iter()
            .map(|color| color.to_hex())
            .collect(),
        window_width: kept.window_size.map(WindowSize::width),
        window_height: kept.window_size.map(WindowSize::height),
        format_dialog_left: kept.dialog_positions.format.map(DialogPosition::left),
        format_dialog_top: kept.dialog_positions.format.map(DialogPosition::top),
        drawing_options_dialog_left: kept
            .dialog_positions
            .drawing_options
            .map(DialogPosition::left),
        drawing_options_dialog_top: kept
            .dialog_positions
            .drawing_options
            .map(DialogPosition::top),
        language: kept.language.tag(),
        shows_start_screen: kept.shows_start_screen,
    };
    serde_json::to_string_pretty(&file)
        .expect("numbers, a font name and colors always turn into JSON")
}
