use freya::prelude::*;
use sss_zine_core::{BackgroundColor, Event as ModelEvent};
use sss_zine_dispatcher::{Dispatcher, Store};

use crate::{FileDialogs, send};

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

pub(crate) fn sheet_row(mut is_settings: State<bool>) -> Rect {
    rect()
        .horizontal()
        .width(Size::fill())
        .padding(8.)
        .spacing(8.)
        .cross_align(Alignment::Center)
        .background((60, 60, 60))
        .child(label().text("台紙"))
        .child(
            Button::new()
                .on_press(move |_| is_settings.set(true))
                .child("設定"),
        )
}
