use freya::prelude::*;
use sss_zine_core::Event as ModelEvent;
use sss_zine_dispatcher::{Dispatcher, Store};

use crate::{FileDialogs, backdrop, dialog_frame, message, open_failure_text, send};

const TITLE: &str = "sss-zine";

const NEW_SHEET: &str = "新規作成";

const OPEN_SAVED: &str = "保存したファイルを開く";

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
        let open_failure = store.read().model().open_failure();

        let mut dialog = dialog_frame()
            .child(label().font_size(20.).text(TITLE))
            .child(
                Button::new()
                    .on_press(move |_| creating.set(true))
                    .child(NEW_SHEET),
            )
            .child(
                Button::new()
                    .on_press(move |_| send(store, dispatcher, dialogs, ModelEvent::OpenPressed))
                    .child(OPEN_SAVED),
            );
        if let Some(failure) = open_failure {
            dialog = dialog.child(message(open_failure_text(failure)));
        }

        backdrop(dialog)
    }
}
