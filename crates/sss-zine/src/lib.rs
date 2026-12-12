//! The screen of sss-zine.
//!
//! This crate turns what the artist does into events for the model (`sss-zine-core`) and
//! draws the state of the model.

use std::path::PathBuf;

use freya::prelude::*;
use sss_zine_core::{Event as ModelEvent, Model, SHEET_SIZE_PRESETS, SheetSize, SheetSizePreset};

/// The text shown while the fields do not hold a sheet size.
const INVALID_SIZE: &str = "横と縦は、1pxから16384pxまでの整数で入力してください。";

/// The text of the preset menu while the fields differ from every preset.
const NO_PRESET: &str = "規定値";

/// The width of the sheet size dialog in pixels.
const DIALOG_WIDTH: f32 = 360.;

/// The root of the screen.
///
/// Shows the sheet size dialog until the sheet is made, and the sheet after that.
/// `settings_dir` is the folder that keeps the size of the last sheet.
pub fn root(settings_dir: PathBuf) -> impl IntoElement {
    let model = use_state(move || Model::new(settings_dir));

    let sheet_size = model.read().sheet().map(|sheet| sheet.size());
    match sheet_size {
        Some(size) => sheet_view(size).into_element(),
        None => sheet_size_dialog(model).into_element(),
    }
}

fn sheet_size_dialog(mut model: State<Model>) -> impl IntoElement {
    let last = model.peek().last_sheet_size();
    let width = use_state(move || last.width().to_string());
    let height = use_state(move || last.height().to_string());

    let size = SheetSize::parse(&width.read(), &height.read());

    let on_create = move |_| {
        // The button is disabled while the fields are wrong, so `Err` does not come here.
        if let Ok(size) = SheetSize::parse(&width.read(), &height.read()) {
            model.write().handle(ModelEvent::CreateSheet(size));
        }
    };

    let mut dialog = rect()
        // Why a fixed width: the text of the preset menu changes with the chosen preset,
        // and a dialog that fits its content would change its width with it.
        .width(Size::px(DIALOG_WIDTH))
        .padding(24.)
        .spacing(12.)
        .corner_radius(8.)
        .background((255, 255, 255))
        .color((0, 0, 0))
        .child(label().font_size(20.).text("台紙サイズ"))
        .child(preset_menu(size.ok(), width, height))
        .child(side_field("横", width))
        .child(side_field("縦", height));
    if size.is_err() {
        dialog = dialog.child(label().color((200, 0, 0)).text(INVALID_SIZE));
    }
    dialog = dialog.child(
        Button::new()
            .enabled(size.is_ok())
            .on_press(on_create)
            .child("作成"),
    );

    rect()
        .expanded()
        .center()
        .background((90, 90, 90))
        .child(dialog)
}

/// The menu of the presets. Choosing a preset writes its size into the fields.
///
/// The menu shows the preset that has the size in the fields. `size` is that size, or
/// `None` while the fields do not hold a sheet size.
fn preset_menu(
    size: Option<SheetSize>,
    mut width: State<String>,
    mut height: State<String>,
) -> impl IntoElement {
    let selected = SHEET_SIZE_PRESETS
        .iter()
        .find(|preset| Some(preset.size()) == size);
    let selected_text = selected.map_or(NO_PRESET.to_string(), preset_text);

    Select::new()
        .selected_item(label().text(selected_text))
        .children(SHEET_SIZE_PRESETS.iter().map(|preset| {
            MenuItem::new()
                .selected(selected == Some(preset))
                .on_press(move |_| {
                    width.set(preset.size().width().to_string());
                    height.set(preset.size().height().to_string());
                })
                .child(preset_text(preset))
                .into_element()
        }))
}

fn preset_text(preset: &SheetSizePreset) -> String {
    let size = preset.size();
    format!("{} - {}x{}", preset.name(), size.width(), size.height())
}

fn side_field(name: &'static str, value: State<String>) -> impl IntoElement {
    rect()
        .horizontal()
        .cross_align(Alignment::Center)
        .spacing(8.)
        .child(label().text(name))
        .child(Input::new(value).width(Size::px(120.)))
        .child(label().text("px"))
}

fn sheet_view(size: SheetSize) -> impl IntoElement {
    rect()
        .expanded()
        .center()
        .spacing(8.)
        .background((90, 90, 90))
        .color((255, 255, 255))
        .child(label().text(format!("{}px × {}px", size.width(), size.height())))
        .child(
            rect()
                .width(Size::px(size.width() as f32))
                .height(Size::px(size.height() as f32))
                .background((255, 255, 255)),
        )
}
