use color_picker::pointed_button;
use freya::{i18n::t, prelude::*};
use sss_zine_core::Event as ModelEvent;
use sss_zine_dispatcher::{Dispatcher, Store};

use crate::{FileDialogs, dialog_frame, send, top_overlay};

#[derive(PartialEq)]
pub(crate) struct MissingFontsDialog {
    pub(crate) store: State<Store>,
    pub(crate) dispatcher: State<Dispatcher>,
    pub(crate) dialogs: State<FileDialogs>,
}

impl Component for MissingFontsDialog {
    fn render(&self) -> impl IntoElement {
        let (store, dispatcher, dialogs) = (self.store, self.dispatcher, self.dialogs);
        let close = move || send(store, dispatcher, dialogs, ModelEvent::MissingFontsClosed);
        let names = store
            .read()
            .model()
            .missing_fonts()
            .iter()
            .map(|name| label().max_lines(1).text(name.clone()).into_element())
            .collect::<Vec<_>>();
        top_overlay(
            dialog_frame()
                .child(label().text(t!("missing-fonts")))
                .child(rect().spacing(4.).children(names))
                .child(
                    pointed_button()
                        .filled()
                        .on_press(move |_| close())
                        .child(t!("ok")),
                ),
        )
        .on_global_key_down(move |event: Event<KeyboardEventData>| {
            if event.key == Key::Named(NamedKey::Escape) {
                close();
            }
        })
    }
}
