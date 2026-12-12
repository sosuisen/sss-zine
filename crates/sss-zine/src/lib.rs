//! The screen of sss-zine.
//!
//! This crate turns what the artist does into events for the model (`sss-zine-core`) and
//! draws the state of the model.

use std::path::PathBuf;

use freya::prelude::*;
use sss_zine_core::{Event as ModelEvent, Model, SHEET_SIZE_PRESETS, SheetSize, SheetSizePreset};

const NO_PRESET: &str = "ユーザー指定値";

const DIALOG_WIDTH: f32 = 360.;

/// Returns the root of the screen.
///
/// Shows the sheet size dialog until the sheet is made, and the sheet after that.
/// `settings_dir` is the folder that keeps the size of the last sheet.
pub fn root(settings_dir: PathBuf) -> impl IntoElement {
    let model = use_state(move || Model::new(settings_dir));

    let sheet_size = model.read().sheet().map(|sheet| sheet.size());
    match sheet_size {
        Some(size) => SheetView { size }.into_element(),
        None => SheetSizeDialog { model }.into_element(),
    }
}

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

fn invalid_size_text() -> String {
    format!(
        "横と縦は、1pxから{}pxまでの整数で入力してください。",
        SheetSize::MAX_SIDE
    )
}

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

const SHEET_MARGIN: f32 = 16.;

#[derive(PartialEq)]
struct SheetView {
    size: SheetSize,
}

impl Component for SheetView {
    fn render(&self) -> impl IntoElement {
        let size = self.size;
        let mut area = use_state(|| None::<(f32, f32)>);

        let measured = *area.read();
        let scale = measured.map(|(width, height)| {
            size.fit_scale(width - 2. * SHEET_MARGIN, height - 2. * SHEET_MARGIN)
        });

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
            sheet_area = sheet_area.child(
                rect()
                    .a11y_role(AccessibilityRole::Canvas)
                    .a11y_alt("台紙")
                    .width(Size::px(size.width() as f32 * scale))
                    .height(Size::px(size.height() as f32 * scale))
                    .background((255, 255, 255)),
            );
        }

        rect()
            .expanded()
            .background((90, 90, 90))
            .child(bar)
            .child(sheet_area)
    }
}
