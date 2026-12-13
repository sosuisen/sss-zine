use freya::prelude::*;
use sss_zine_core::{Event as ModelEvent, SHEET_SIZE_PRESETS, Sheet, SheetSize, SheetSizePreset};
use sss_zine_dispatcher::{Dispatcher, Store};

use crate::{
    FileDialogs, backdrop,
    background::{background_picker, choose_background, color_of},
    dialog_frame, message, overlay, send,
};

const NO_PRESET: &str = "ユーザー指定値";

#[derive(Clone, Copy, PartialEq)]
pub(crate) enum SheetSizePurpose {
    Create,
    Resize,
}

#[derive(PartialEq)]
pub(crate) struct SheetSizeDialog {
    pub(crate) store: State<Store>,
    pub(crate) dispatcher: State<Dispatcher>,
    pub(crate) dialogs: State<FileDialogs>,
    pub(crate) shown: State<bool>,
    pub(crate) purpose: SheetSizePurpose,
}

impl Component for SheetSizeDialog {
    fn render(&self) -> impl IntoElement {
        let store = self.store;
        let dispatcher = self.dispatcher;
        let dialogs = self.dialogs;
        let mut shown = self.shown;
        let purpose = self.purpose;
        let model = store.peek();
        let first = match purpose {
            SheetSizePurpose::Create => model.model().last_sheet_size(),
            SheetSizePurpose::Resize => model
                .model()
                .sheet()
                .map_or(model.model().last_sheet_size(), Sheet::size),
        };
        let last_background = color_of(model.model().last_background());
        drop(model);
        let width = use_state(move || first.width().to_string());
        let height = use_state(move || first.height().to_string());
        let background = use_state(move || last_background);

        let size = SheetSize::parse(&width.read(), &height.read());

        let on_confirm = move |_| {
            let size = SheetSize::parse(&width.read(), &height.read())
                .expect("contract: the confirm button is disabled while the fields are wrong");
            match purpose {
                SheetSizePurpose::Create => {
                    create_sheet(store, dispatcher, dialogs, size, *background.read());
                }
                SheetSizePurpose::Resize => {
                    shown.set(false);
                    send(
                        store,
                        dispatcher,
                        dialogs,
                        ModelEvent::SheetSizeChanged(size),
                    );
                }
            }
        };

        let mut dialog = dialog_frame()
            .child(label().font_size(20.).text("台紙サイズ"))
            .child(preset_menu(size.ok(), width, height))
            .child(side_field("横", width))
            .child(side_field("縦", height));
        if purpose == SheetSizePurpose::Create {
            dialog = dialog.child(background_row(background));
        }
        if size.is_err() {
            dialog = dialog.child(message(invalid_size_text()));
        }
        dialog = dialog
            .child(
                Button::new()
                    .enabled(size.is_ok())
                    .on_press(on_confirm)
                    .child(match purpose {
                        SheetSizePurpose::Create => "作成",
                        SheetSizePurpose::Resize => "変更",
                    }),
            )
            .child(
                Button::new()
                    .on_press(move |_| shown.set(false))
                    .child("キャンセル"),
            );

        match purpose {
            SheetSizePurpose::Create => backdrop(dialog),
            SheetSizePurpose::Resize => overlay(dialog),
        }
    }
}

fn create_sheet(
    store: State<Store>,
    dispatcher: State<Dispatcher>,
    dialogs: State<FileDialogs>,
    size: SheetSize,
    background: Color,
) {
    if store.peek().model().sheet().is_some() {
        return;
    }
    send(
        store,
        dispatcher,
        dialogs,
        ModelEvent::SheetSizeChosen(size),
    );
    choose_background(store, dispatcher, dialogs, background);
}

fn background_row(background: State<Color>) -> Rect {
    rect()
        .horizontal()
        .cross_align(Alignment::Center)
        .spacing(8.)
        .child(label().text("背景色"))
        .child(background_picker(background))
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
