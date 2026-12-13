use freya::prelude::*;
use sss_zine_core::{BackgroundColor, Event as ModelEvent, Model};
use sss_zine_dispatcher::{Dispatcher, Store};

use crate::{
    FileDialogs,
    icon_button::{Icon, IconButton},
    send,
};

const PICKER: &str = "背景色の選択";
const PICKER_BORDER_COLOR: (u8, u8, u8) = (128, 128, 128);

pub(crate) fn color_of(background: BackgroundColor) -> Color {
    Color::from_rgb(background.red(), background.green(), background.blue())
}

pub(crate) fn background_of(color: Color) -> BackgroundColor {
    BackgroundColor::new(color.r(), color.g(), color.b())
}

pub(crate) fn background_picker(value: Color, on_change: impl FnMut(Color) + 'static) -> Rect {
    rect()
        .a11y_role(AccessibilityRole::Group)
        .a11y_alt(PICKER)
        .corner_radius(4.)
        .border(
            Border::new()
                .fill(PICKER_BORDER_COLOR)
                .width(1.)
                .alignment(BorderAlignment::Outer),
        )
        .child(ColorPicker::new(on_change).value(value))
}

pub(crate) fn choose_background(
    store: State<Store>,
    dispatcher: State<Dispatcher>,
    dialogs: State<FileDialogs>,
    color: Color,
) {
    send(
        store,
        dispatcher,
        dialogs,
        ModelEvent::BackgroundColorChosen(background_of(color)),
    );
}

const BACKGROUND_IMAGE_FAILED: &str = "背景画像のファイルを読めませんでした。";

pub(crate) fn background_image_failed_text() -> &'static str {
    BACKGROUND_IMAGE_FAILED
}

pub(crate) fn background_image_row(
    store: State<Store>,
    dispatcher: State<Dispatcher>,
    dialogs: State<FileDialogs>,
) -> Rect {
    let store_ref = store.read();
    let model = store_ref.model();
    let is_busy = is_choosing_background_image(model);
    let has_image = model
        .sheet()
        .is_some_and(|sheet| sheet.background_image().is_some());
    drop(store_ref);
    rect()
        .horizontal()
        .cross_align(Alignment::Center)
        .spacing(8.)
        .child(label().text("背景画像"))
        .child(
            Button::new()
                .enabled(!is_busy)
                .on_press(move |_| select_background_image(store, dispatcher, dialogs))
                .child("選択"),
        )
        .child(
            Button::new()
                .enabled(has_image)
                .on_press(move |_| remove_background_image(store, dispatcher, dialogs))
                .child("外す"),
        )
}

fn is_choosing_background_image(model: &Model) -> bool {
    model.is_asking_background_image() || model.pending_background_image().is_some()
}

fn select_background_image(
    store: State<Store>,
    dispatcher: State<Dispatcher>,
    dialogs: State<FileDialogs>,
) {
    let is_busy = is_choosing_background_image(store.peek().model());
    if !is_busy {
        send(
            store,
            dispatcher,
            dialogs,
            ModelEvent::BackgroundImagePressed,
        );
    }
}

fn remove_background_image(
    store: State<Store>,
    dispatcher: State<Dispatcher>,
    dialogs: State<FileDialogs>,
) {
    let has_image = store
        .peek()
        .model()
        .sheet()
        .is_some_and(|sheet| sheet.background_image().is_some());
    if has_image {
        send(
            store,
            dispatcher,
            dialogs,
            ModelEvent::BackgroundImageRemoved,
        );
    }
}

pub(crate) fn sheet_row(mut is_settings: State<bool>) -> Rect {
    rect()
        .horizontal()
        .width(Size::fill())
        .padding(8.)
        .spacing(8.)
        .cross_align(Alignment::Center)
        .background((60, 60, 60))
        .child(label().text("台紙"))
        .child(IconButton::new(Icon::Settings, "設定", move |_| {
            is_settings.set(true);
        }))
}
