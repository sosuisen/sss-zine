use color_picker::pointed_button;
use freya::{i18n::t, prelude::*};
use sss_zine_core::{BackgroundImageChoice, Event as ModelEvent};
use sss_zine_dispatcher::{Dispatcher, Store};

use crate::{FileDialogs, dialog_frame, dismiss_button, send, top_overlay};

#[derive(PartialEq)]
pub(crate) struct BackgroundImageDialog {
    pub(crate) store: State<Store>,
    pub(crate) dispatcher: State<Dispatcher>,
    pub(crate) dialogs: State<FileDialogs>,
}

impl Component for BackgroundImageDialog {
    fn render(&self) -> impl IntoElement {
        let store = self.store;
        let dispatcher = self.dispatcher;
        let dialogs = self.dialogs;
        let store_ref = store.read();
        let image = store_ref
            .model()
            .pending_background_image()
            .expect("contract: the placement dialog is shown while an image waits");
        let file_name = image.file_name();
        let can_resize_sheet = image.sheet_size().is_some();
        drop(store_ref);

        let choose = move |choice| move |_| choose_placement(store, dispatcher, dialogs, choice);
        top_overlay(
            dialog_frame()
                .child(label().font_size(20.).text(t!("background-image-title")))
                .child(label().max_lines(1).text(file_name))
                .child(
                    pointed_button()
                        .on_press(choose(BackgroundImageChoice::Actual))
                        .child(t!("place-actual-size")),
                )
                .child(
                    pointed_button()
                        .on_press(choose(BackgroundImageChoice::Fit))
                        .child(t!("fit")),
                )
                .child(
                    pointed_button()
                        .enabled(can_resize_sheet)
                        .on_press(choose(BackgroundImageChoice::SheetToImage))
                        .child(t!("sheet-to-image")),
                )
                .child(
                    dismiss_button()
                        .on_press(move |_| cancel_choice(store, dispatcher, dialogs))
                        .child(t!("cancel")),
                ),
        )
    }
}

fn choose_placement(
    store: State<Store>,
    dispatcher: State<Dispatcher>,
    dialogs: State<FileDialogs>,
    choice: BackgroundImageChoice,
) {
    let is_allowed = store
        .peek()
        .model()
        .pending_background_image()
        .is_some_and(|image| {
            choice != BackgroundImageChoice::SheetToImage || image.sheet_size().is_some()
        });
    if is_allowed {
        send(
            store,
            dispatcher,
            dialogs,
            ModelEvent::BackgroundImagePlaced(choice),
        );
    }
}

fn cancel_choice(store: State<Store>, dispatcher: State<Dispatcher>, dialogs: State<FileDialogs>) {
    if store.peek().model().pending_background_image().is_some() {
        send(
            store,
            dispatcher,
            dialogs,
            ModelEvent::BackgroundImageChoiceCancelled,
        );
    }
}
