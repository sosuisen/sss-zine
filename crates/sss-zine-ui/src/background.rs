use freya::prelude::*;
use sss_zine_core::{BackgroundColor, Event as ModelEvent};
use sss_zine_dispatcher::{Dispatcher, Store};

use crate::{FileDialogs, dialog_frame, send};

const PICKER: &str = "背景色の選択";
const PICKER_BORDER_COLOR: (u8, u8, u8) = (128, 128, 128);

pub(crate) fn color_of(background: BackgroundColor) -> Color {
    Color::from_rgb(background.red(), background.green(), background.blue())
}

pub(crate) fn background_of(color: Color) -> BackgroundColor {
    BackgroundColor::new(color.r(), color.g(), color.b())
}

pub(crate) fn background_picker(mut value: State<Color>) -> Rect {
    rect()
        .a11y_alt(PICKER)
        .corner_radius(4.)
        .border(
            Border::new()
                .fill(PICKER_BORDER_COLOR)
                .width(1.)
                .alignment(BorderAlignment::Outer),
        )
        .child(ColorPicker::new(move |color| value.set(color)).value(*value.read()))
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

pub(crate) fn sheet_row(mut is_changing: State<bool>) -> Rect {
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
                .on_press(move |_| is_changing.set(true))
                .child("背景色変更"),
        )
}

#[derive(PartialEq)]
pub(crate) struct BackgroundDialog {
    pub(crate) store: State<Store>,
    pub(crate) dispatcher: State<Dispatcher>,
    pub(crate) dialogs: State<FileDialogs>,
    pub(crate) is_changing: State<bool>,
}

impl Component for BackgroundDialog {
    fn render(&self) -> impl IntoElement {
        let store = self.store;
        let dispatcher = self.dispatcher;
        let dialogs = self.dialogs;
        let mut is_changing = self.is_changing;
        let current = color_of(
            store
                .peek()
                .model()
                .sheet()
                .expect("contract: the background dialog is shown on the sheet screen")
                .background(),
        );
        let value = use_state(move || current);

        rect()
            .position(Position::new_global().top(0.).left(0.))
            .width(Size::window_percent(100.))
            .height(Size::window_percent(100.))
            .layer(Layer::Overlay)
            .center()
            .background((0, 0, 0, 0.4))
            .child(
                dialog_frame()
                    .child(label().font_size(20.).text("背景色"))
                    .child(background_picker(value))
                    .child(
                        rect()
                            .horizontal()
                            .spacing(12.)
                            .child(
                                Button::new()
                                    .on_press(move |_| {
                                        is_changing.set(false);
                                        choose_background(
                                            store,
                                            dispatcher,
                                            dialogs,
                                            *value.read(),
                                        );
                                    })
                                    .child("OK"),
                            )
                            .child(
                                Button::new()
                                    .on_press(move |_| is_changing.set(false))
                                    .child("キャンセル"),
                            ),
                    ),
            )
    }
}
