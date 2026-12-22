use freya::prelude::*;
use sss_zine_core::Event as ModelEvent;
use sss_zine_dispatcher::{Dispatcher, Store};

use crate::{
    Clock, FileDialogs, NewSheet, file_menu::FileMenu, modal_dialogs::ModalDialogs,
    object_options::ObjectOptions, send, sheet_view::use_panel_state, theme::BACKDROP,
    toolbar::toolbar,
};

/// The main screen while there is no sheet.
///
/// An image that is dropped on it goes to the model, which makes a sheet from the image.
#[derive(PartialEq)]
pub(crate) struct EmptyView {
    pub(crate) store: State<Store>,
    pub(crate) dispatcher: State<Dispatcher>,
    pub(crate) dialogs: State<FileDialogs>,
    pub(crate) clock: State<Clock>,
    pub(crate) options: ObjectOptions,
    pub(crate) has_file_menu: bool,
    pub(crate) modals: ModalDialogs,
    pub(crate) new_sheet: NewSheet,
}

impl Component for EmptyView {
    fn render(&self) -> impl IntoElement {
        let (store, dispatcher, dialogs) = (self.store, self.dispatcher, self.dialogs);
        let modals = self.modals;
        let is_menu_open = use_state(|| false);
        let panel_drag = use_state(|| None);
        let panel = use_panel_state(panel_drag, self.clock, modals, self.options);
        let store_ref = store.read();

        rect()
            .expanded()
            .background(BACKDROP)
            .on_file_drop(move |event: Event<FileEventData>| {
                if !modals.is_shown() {
                    let paths = event.file_paths.clone();
                    let dropped = ModelEvent::FilesDropped { paths, at: None };
                    send(store, dispatcher, dialogs, dropped);
                }
            })
            .maybe_child(self.has_file_menu.then_some(FileMenu {
                store,
                dispatcher,
                dialogs,
                new_sheet: self.new_sheet,
                is_open: is_menu_open,
            }))
            .child(toolbar(
                store_ref.model(),
                (store, dispatcher, dialogs),
                self.new_sheet,
                panel,
            ))
    }
}
