use color_picker::pointed_button;
use freya::{i18n::t, prelude::*};
use sss_zine_core::Event as ModelEvent;
use sss_zine_dispatcher::{Dispatcher, Store};

use crate::{
    FileDialogs, backdrop, check_box::start_screen_check_box, dialog_frame, message,
    open_failure_text, send,
};

const TITLE: &str = "sss-zine";
const BLANK_ROW: f32 = 20.;

#[derive(PartialEq)]
pub(crate) struct StartupDialog {
    pub(crate) store: State<Store>,
    pub(crate) dispatcher: State<Dispatcher>,
    pub(crate) dialogs: State<FileDialogs>,
    pub(crate) creating: State<bool>,
}

impl Component for StartupDialog {
    fn render(&self) -> impl IntoElement {
        let store = self.store;
        let dispatcher = self.dispatcher;
        let dialogs = self.dialogs;
        let mut creating = self.creating;
        let check_focus = use_a11y();
        let open_failure = store.read().model().open_failure();

        let mut dialog = dialog_frame()
            .child(label().font_size(20.).text(TITLE))
            .child(
                pointed_button()
                    .on_press(move |_| creating.set(true))
                    .child(t!("new-sheet")),
            )
            .child(
                pointed_button()
                    .on_press(move |_| send(store, dispatcher, dialogs, ModelEvent::OpenPressed))
                    .child(t!("open-saved")),
            );
        if let Some(failure) = open_failure {
            dialog = dialog.child(message(open_failure_text(failure)));
        }

        let at_startup = start_screen_check_box(
            t!("this-start-screen-at-startup"),
            check_focus,
            (store, dispatcher, dialogs),
        );
        backdrop(dialog.child(rect().padding((BLANK_ROW, 0., 0., 0.)).child(at_startup)))
    }
}
