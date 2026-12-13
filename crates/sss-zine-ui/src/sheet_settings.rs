use freya::prelude::*;
use sss_zine_dispatcher::{Dispatcher, Store};

use crate::{
    FileDialogs,
    background::{choose_background, color_of},
    dialog_frame, message, overlay, send,
    sheet_size_dialog::{background_row, invalid_size_text, preset_menu, side_field, side_input},
};
use sss_zine_core::{Event as ModelEvent, SheetSize};

#[derive(PartialEq)]
pub(crate) struct SheetSettingsDialog {
    pub(crate) store: State<Store>,
    pub(crate) dispatcher: State<Dispatcher>,
    pub(crate) dialogs: State<FileDialogs>,
    pub(crate) shown: State<bool>,
}

impl Component for SheetSettingsDialog {
    fn render(&self) -> impl IntoElement {
        let mut shown = self.shown;
        let store = self.store;
        let dispatcher = self.dispatcher;
        let dialogs = self.dialogs;
        let model = self.store.peek();
        let sheet = model
            .model()
            .sheet()
            .expect("contract: the settings dialog is shown on the sheet screen");
        let size = sheet.size();
        let current = color_of(sheet.background());
        drop(model);
        let mut background = use_state(move || current);
        let width = use_state(move || size.width().to_string());
        let height = use_state(move || size.height().to_string());
        let parsed = SheetSize::parse(&width.read(), &height.read());

        let apply_size = move || {
            if let Ok(size) = SheetSize::parse(&width.read(), &height.read()) {
                send(
                    store,
                    dispatcher,
                    dialogs,
                    ModelEvent::SheetSizeChanged(size),
                );
            }
        };

        let mut dialog = dialog_frame()
            .child(label().font_size(20.).text("台紙の設定"))
            .child(background_row(*background.read(), move |color| {
                background.set(color);
                choose_background(store, dispatcher, dialogs, color);
            }))
            .child(preset_menu(parsed.ok(), width, height, move |size| {
                send(
                    store,
                    dispatcher,
                    dialogs,
                    ModelEvent::SheetSizeChanged(size),
                );
            }))
            .child(side_field(
                "横",
                side_input(width).on_submit(move |_| apply_size()),
            ))
            .child(side_field(
                "縦",
                side_input(height).on_submit(move |_| apply_size()),
            ));
        if parsed.is_err() {
            dialog = dialog.child(message(invalid_size_text()));
        }
        overlay(
            dialog.child(
                Button::new()
                    .on_press(move |_| shown.set(false))
                    .child("閉じる"),
            ),
        )
    }
}
