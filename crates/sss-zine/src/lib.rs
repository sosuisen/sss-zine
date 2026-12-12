//! The screen of sss-zine.
//!
//! This crate turns what the artist does into events for the model (`sss-zine-core`) and
//! draws the state of the model.

use std::path::PathBuf;

use freya::prelude::*;
use sss_zine_core::{
    Event as ModelEvent, ImageObject, Model, SHEET_SIZE_PRESETS, SheetSize, SheetSizePreset,
    sheet_point,
};

/// The text of the preset menu while the fields differ from every preset.
const NO_PRESET: &str = "ユーザー指定値";

/// The width of the sheet size dialog in pixels.
const DIALOG_WIDTH: f32 = 360.;

/// The root of the screen.
///
/// Shows the sheet size dialog until the sheet is made, and the sheet after that.
/// `settings_dir` is the folder that keeps the size of the last sheet.
pub fn root(settings_dir: PathBuf) -> impl IntoElement {
    let model = use_state(move || Model::new(settings_dir));

    let has_sheet = model.read().sheet().is_some();
    if has_sheet {
        SheetView { model }.into_element()
    } else {
        SheetSizeDialog { model }.into_element()
    }
}

/// The dialog at launch. The artist chooses the size of the sheet here.
///
/// Why a component and not a function: the dialog has its own state, and it is on the
/// screen only until the sheet is made. Hooks must not be called on a condition, so they
/// live in the scope of this component and not in the scope of `root`.
#[derive(PartialEq)]
struct SheetSizeDialog {
    model: State<Model>,
}

impl Component for SheetSizeDialog {
    fn render(&self) -> impl IntoElement {
        let mut model = self.model;
        let last = model.peek().last_sheet_size();
        let width = use_state(move || last.width().to_string());
        let height = use_state(move || last.height().to_string());

        let size = SheetSize::parse(&width.read(), &height.read());

        let on_create = move |_| {
            let size = SheetSize::parse(&width.read(), &height.read())
                .expect("contract: the create button is disabled while the fields are wrong");
            model.write().handle(ModelEvent::CreateSheet(size));
        };

        let mut dialog = rect()
            // Why a fixed width: the text of the preset menu changes with the chosen
            // preset, and a dialog that fits its content would change its width with it.
            .width(Size::px(DIALOG_WIDTH))
            .padding(24.)
            .spacing(12.)
            .cross_align(Alignment::Center)
            .corner_radius(8.)
            .background((255, 255, 255))
            .color((0, 0, 0))
            .child(label().font_size(20.).text("台紙サイズ"))
            .child(preset_menu(size.ok(), width, height))
            .child(side_field("横", width))
            .child(side_field("縦", height));
        if size.is_err() {
            dialog = dialog.child(
                label()
                    .color((200, 0, 0))
                    .text_align(TextAlign::Center)
                    .text(invalid_size_text()),
            );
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
}

/// The text shown while the fields do not hold a sheet size.
fn invalid_size_text() -> String {
    format!(
        "横と縦は、1pxから{}pxまでの整数で入力してください。",
        SheetSize::MAX_SIDE
    )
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
    let selected = size.and_then(SheetSizePreset::matching);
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

fn side_field(name: &'static str, mut value: State<String>) -> impl IntoElement {
    // Only digits enter the field. Full-width digits enter as half-width digits.
    let on_validate = |validator: InputValidator| {
        let is_digits = SheetSize::side_input(&validator.text()).is_some();
        validator.set_valid(is_digits);
    };
    let setter = WritableSetter::new(value, move |text: String| {
        let digits = SheetSize::side_input(&text)
            .expect("contract: the field refuses text that is not digits");
        value.set(digits);
    });

    rect()
        .horizontal()
        .cross_align(Alignment::Center)
        .spacing(8.)
        .child(label().text(name))
        .child(
            Input::new(setter)
                .on_validate(on_validate)
                .width(Size::px(120.)),
        )
        .child(label().text("px"))
}

/// The space around the sheet in pixels.
const SHEET_MARGIN: f32 = 16.;

/// The screen after the sheet is made: a bar with the size and the scale, and the sheet
/// with its images under it.
///
/// The whole sheet is shown at the largest scale that fits the area under the bar.
/// The scale follows the size of the window.
///
/// An image file dropped on the window is added to the sheet. While a file is dragged over
/// the window, the sheet has a border. The border shows where the file goes.
#[derive(PartialEq)]
struct SheetView {
    model: State<Model>,
}

impl Component for SheetView {
    fn render(&self) -> impl IntoElement {
        let mut model = self.model;
        // The size of the area under the bar. It is not known before the first layout.
        let mut area = use_state(|| None::<(f32, f32)>);
        // The top left corner of the sheet in the window.
        let mut sheet_origin = use_state(|| None::<(f32, f32)>);
        let mut is_file_over = use_state(|| false);

        let model_ref = model.read();
        let sheet = model_ref
            .sheet()
            .expect("contract: the sheet screen is shown after the sheet is made");
        let size = sheet.size();

        let measured = *area.read();
        let scale = measured.map(|area| fit_scale(size, area));

        // Freya gives the cursor of a file event in physical pixels, and the areas of
        // `on_sized` in logical pixels. The display scale turns the first into the second.
        let display_scale = Platform::get().current_window().scale_factor;

        let on_file_drop = move |event: Event<FileEventData>| {
            is_file_over.set(false);
            let scale = (*area.peek()).map_or(0., |area| fit_scale(size, area));
            let at = (*sheet_origin.peek()).and_then(|origin| {
                let display_scale = *display_scale.peek();
                let cursor = (
                    (event.cursor.x / display_scale) as f32,
                    (event.cursor.y / display_scale) as f32,
                );
                sheet_point(cursor, origin, scale)
            });
            model.write().handle(ModelEvent::DropFiles {
                paths: event.file_paths.clone(),
                at,
            });
        };

        let mut bar = rect()
            .width(Size::fill())
            .horizontal()
            .spacing(16.)
            .padding(8.)
            .background((60, 60, 60))
            .color((255, 255, 255))
            .child(label().text(format!("{}px × {}px", size.width(), size.height())));
        let mut sheet_area = rect()
            .expanded()
            .center()
            .overflow(Overflow::Clip)
            .on_sized(move |event: Event<SizedEventData>| {
                area.set_if_modified(Some((event.area.width(), event.area.height())));
            });
        if let Some(scale) = scale {
            bar = bar.child(label().text(format!("{}%", (scale * 100.).round())));
            let mut sheet_rect = rect()
                .a11y_role(AccessibilityRole::Canvas)
                .a11y_alt("台紙")
                .width(Size::px(size.width() as f32 * scale))
                .height(Size::px(size.height() as f32 * scale))
                .background((255, 255, 255))
                // An image can stick out of the sheet. That part is not shown.
                .overflow(Overflow::Clip)
                .on_sized(move |event: Event<SizedEventData>| {
                    sheet_origin.set_if_modified(Some((event.area.min_x(), event.area.min_y())));
                })
                .children(sheet.images().iter().map(|image| image_view(image, scale)));
            if *is_file_over.read() {
                // Outside the sheet: an image that covers the sheet must not hide the border.
                sheet_rect = sheet_rect.border(
                    Border::new()
                        .fill((0, 120, 255))
                        .width(4.)
                        .alignment(BorderAlignment::Outer),
                );
            }
            sheet_area = sheet_area.child(sheet_rect);
        }

        rect()
            .expanded()
            .background((90, 90, 90))
            .on_file_drop(on_file_drop)
            .on_global_file_hover(move |_| is_file_over.set(true))
            .on_global_file_hover_cancelled(move |_| is_file_over.set(false))
            .child(bar)
            .child(sheet_area)
    }
}

// The scale at which the whole sheet fits the area under the bar, with the margin.
fn fit_scale(size: SheetSize, area: (f32, f32)) -> f32 {
    size.fit_scale(area.0 - 2. * SHEET_MARGIN, area.1 - 2. * SHEET_MARGIN)
}

// An image on the sheet, at the scale of the sheet.
fn image_view(image: &ImageObject, scale: f32) -> Element {
    rect()
        .key(image.id())
        .a11y_role(AccessibilityRole::Image)
        .a11y_alt("画像")
        .position(
            Position::new_absolute()
                .left(image.x() as f32 * scale)
                .top(image.y() as f32 * scale),
        )
        .width(Size::px(image.width() as f32 * scale))
        .height(Size::px(image.height() as f32 * scale))
        .child(
            ImageViewer::new(image.path().to_path_buf())
                .width(Size::fill())
                .height(Size::fill()),
        )
        .into_element()
}
