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

        let width_focus = use_a11y();
        let height_focus = use_a11y();
        let is_width_focused = use_focus(width_focus)().is_focused();
        let is_height_focused = use_focus(height_focus)().is_focused();
        let mut was_focused = use_state(|| (false, false));
        use_side_effect_with_deps(
            &(is_width_focused, is_height_focused),
            move |&(is_width_focused, is_height_focused)| {
                let (was_width_focused, was_height_focused) = *was_focused.peek();
                if (was_width_focused && !is_width_focused)
                    || (was_height_focused && !is_height_focused)
                {
                    apply_size();
                }
                was_focused.set((is_width_focused, is_height_focused));
            },
        );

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
                side_input(width)
                    .a11y_id(width_focus)
                    .on_submit(move |_| apply_size()),
            ))
            .child(side_field(
                "縦",
                side_input(height)
                    .a11y_id(height_focus)
                    .on_submit(move |_| apply_size()),
            ));
        if parsed.is_err() {
            dialog = dialog.child(message(invalid_size_text()));
        }
        overlay(
            dialog.child(
                Button::new()
                    .on_press(move |_| {
                        apply_size();
                        shown.set(false);
                    })
                    .child("閉じる"),
            ),
        )
    }
}
