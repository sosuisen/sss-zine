use freya::prelude::*;
use sss_zine_dispatcher::{Dispatcher, Store};

use crate::{
    FileDialogs,
    background::{background_image_failed_text, background_image_row, choose_background, color_of},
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
        let (has_failed, is_asking) = {
            let store_ref = store.read();
            let model = store_ref.model();
            (
                model.has_background_image_failed(),
                model.is_asking_background_image(),
            )
        };
        let mut background = use_state(move || current);
        let mut width = use_state(move || size.width().to_string());
        let mut height = use_state(move || size.height().to_string());
        use_side_effect_with_deps(&size, move |size| {
            width.set(size.width().to_string());
            height.set(size.height().to_string());
        });
        let parsed = SheetSize::parse(&width.read(), &height.read());

        let send_size = move |size| {
            send(
                store,
                dispatcher,
                dialogs,
                ModelEvent::SheetSizeChanged(size),
            );
        };
        let apply_size = move || {
            if let Ok(size) = SheetSize::parse(&width.read(), &height.read()) {
                send_size(size);
            }
        };

        let width_focus = use_a11y();
        let height_focus = use_a11y();
        use_apply_on_blur([width_focus, height_focus], apply_size);

        let mut dialog = dialog_frame()
            .child(label().font_size(20.).text("台紙の設定"))
            .child(background_row(*background.read(), move |color| {
                background.set(color);
                choose_background(store, dispatcher, dialogs, color);
            }))
            .child(background_image_row(store, dispatcher, dialogs))
            .child(preset_menu(parsed.ok(), width, height, send_size))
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
        if has_failed {
            dialog = dialog.child(message(background_image_failed_text()));
        }
        if parsed.is_err() {
            dialog = dialog.child(message(invalid_size_text()));
        }
        overlay(
            dialog.child(
                Button::new()
                    .outline()
                    .enabled(!is_asking)
                    .on_press(move |_| {
                        if store.peek().model().is_asking_background_image() {
                            return;
                        }
                        apply_size();
                        shown.set(false);
                    })
                    .child("閉じる"),
            ),
        )
    }
}

fn use_apply_on_blur(focuses: [AccessibilityId; 2], apply: impl Fn() + 'static) {
    let is_focused = focuses.map(|focus| use_focus(focus)().is_focused());
    let mut was_focused = use_state(|| [false; 2]);
    use_side_effect_with_deps(&is_focused, move |&is_focused| {
        let was = *was_focused.peek();
        if was.iter().zip(is_focused).any(|(was, is)| *was && !is) {
            apply();
        }
        was_focused.set(is_focused);
    });
}
