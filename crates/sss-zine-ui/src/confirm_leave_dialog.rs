use color_picker::pointed_button;
use freya::{i18n::t, prelude::*};
use sss_zine_core::Event as ModelEvent;
use sss_zine_dispatcher::{Dispatcher, Store};

use crate::{FileDialogs, dialog_frame, dismiss_button, send, top_overlay};

#[derive(PartialEq)]
pub(crate) struct ConfirmLeaveDialog {
    pub(crate) store: State<Store>,
    pub(crate) dispatcher: State<Dispatcher>,
    pub(crate) dialogs: State<FileDialogs>,
}

impl Component for ConfirmLeaveDialog {
    fn render(&self) -> impl IntoElement {
        let (store, dispatcher, dialogs) = (self.store, self.dispatcher, self.dialogs);
        let answer = move |event: ModelEvent| send(store, dispatcher, dialogs, event);
        let buttons = rect()
            .horizontal()
            .spacing(8.)
            .child(
                pointed_button()
                    .filled()
                    .on_press(move |_| answer(ModelEvent::LeaveSavePressed))
                    .child(t!("save")),
            )
            .child(
                pointed_button()
                    .on_press(move |_| answer(ModelEvent::LeaveDiscardPressed))
                    .child(t!("do-not-save")),
            )
            .child(
                dismiss_button()
                    .on_press(move |_| answer(ModelEvent::LeaveCancelPressed))
                    .child(t!("cancel")),
            );
        top_overlay(
            dialog_frame().width(Size::auto()).child(
                rect()
                    .spacing(12.)
                    .child(label().max_lines(1).text(t!("unsaved-question")))
                    .child(buttons),
            ),
        )
        .on_global_key_down(move |event: Event<KeyboardEventData>| {
            if event.key == Key::Named(NamedKey::Escape) {
                answer(ModelEvent::LeaveCancelPressed);
            }
        })
    }
}
