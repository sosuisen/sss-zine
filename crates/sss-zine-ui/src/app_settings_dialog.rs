use freya::prelude::*;
use sss_zine_core::Event as ModelEvent;
use sss_zine_dispatcher::{Dispatcher, Store};

use crate::{
    FileDialogs, dialog_frame, dismiss_button, format_dialog::choice, is_dialog_escape, overlay,
    send,
};

const TITLE: &str = "アプリの設定";
const SHIFT_KEEPS_RATIO: &str = "Shiftで縦横の比を保つ";
const KEEPS_WITH_SHIFT: &str =
    "画像の四隅のハンドルは、Shiftを押している間だけ、縦横の比を保ちます。";
const KEEPS_WITHOUT_SHIFT: &str =
    "画像の四隅のハンドルは、Shiftを押している間だけ、縦横の比を保ちません。";
const CLOSE: &str = "閉じる";

#[derive(PartialEq)]
pub(crate) struct AppSettingsDialog {
    pub(crate) store: State<Store>,
    pub(crate) dispatcher: State<Dispatcher>,
    pub(crate) dialogs: State<FileDialogs>,
    pub(crate) shown: State<bool>,
}

impl Component for AppSettingsDialog {
    fn render(&self) -> impl IntoElement {
        let store = self.store;
        let dispatcher = self.dispatcher;
        let dialogs = self.dialogs;
        let mut shown = self.shown;
        let (keeps_ratio, was_confirming) = {
            let store_ref = store.read();
            let model = store_ref.model();
            (
                model.shift_keeps_ratio(),
                model.confirming_leave().is_some(),
            )
        };
        let focus = use_a11y();
        let note = if keeps_ratio {
            KEEPS_WITH_SHIFT
        } else {
            KEEPS_WITHOUT_SHIFT
        };

        overlay(
            dialog_frame()
                .child(label().font_size(20.).text(TITLE))
                .child(choice(
                    SHIFT_KEEPS_RATIO,
                    (AccessibilityRole::CheckBox, focus),
                    Some(keeps_ratio),
                    move || {
                        send(
                            store,
                            dispatcher,
                            dialogs,
                            ModelEvent::ShiftKeepsRatioChosen(!keeps_ratio),
                        );
                    },
                ))
                .child(label().text_align(TextAlign::Center).text(note))
                .child(
                    dismiss_button()
                        .on_press(move |_| shown.set_if_modified(false))
                        .child(CLOSE),
                ),
        )
        .on_global_key_down(move |event: Event<KeyboardEventData>| {
            if is_dialog_escape(&event, store, was_confirming, &[]) {
                shown.set_if_modified(false);
            }
        })
    }
}
