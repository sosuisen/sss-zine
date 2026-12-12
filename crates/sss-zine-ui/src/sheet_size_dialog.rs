use freya::prelude::*;
use sss_zine_core::{Event as ModelEvent, SHEET_SIZE_PRESETS, SheetSize, SheetSizePreset};
use sss_zine_dispatcher::{Dispatcher, Store};

use crate::{SaveDialog, send};

const NO_PRESET: &str = "ユーザー指定値";

const DIALOG_WIDTH: f32 = 360.;

#[derive(PartialEq)]
pub(crate) struct SheetSizeDialog {
    pub(crate) store: State<Store>,
    pub(crate) dispatcher: State<Dispatcher>,
    pub(crate) save_dialog: State<SaveDialog>,
}

impl Component for SheetSizeDialog {
    fn render(&self) -> impl IntoElement {
        let store = self.store;
        let dispatcher = self.dispatcher;
        let save_dialog = self.save_dialog;
        let last = store.peek().model().last_sheet_size();
        let width = use_state(move || last.width().to_string());
        let height = use_state(move || last.height().to_string());

        let size = SheetSize::parse(&width.read(), &height.read());

        let on_create = move |_| {
            let size = SheetSize::parse(&width.read(), &height.read())
                .expect("contract: the create button is disabled while the fields are wrong");
            send(
                store,
                dispatcher,
                save_dialog,
                ModelEvent::SheetSizeChosen(size),
            );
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
