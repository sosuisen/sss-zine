use freya::prelude::*;
use sss_zine_core::Event as ModelEvent;
use sss_zine_dispatcher::{Dispatcher, Store};

use crate::{
    Clock, FileDialogs, NewSheet, edit_steps::EditSteps, menu_row::MenuRow,
    modal_dialogs::ModalDialogs, object_options::ObjectOptions, send, sheet_view::use_panel_state,
    theme::BACKDROP, toolbar::toolbar,
};

#[derive(PartialEq)]
pub(crate) struct EmptyView {
    pub(crate) store: State<Store>,
    pub(crate) dispatcher: State<Dispatcher>,
    pub(crate) dialogs: State<FileDialogs>,
    pub(crate) clock: State<Clock>,
    pub(crate) options: ObjectOptions,
    pub(crate) has_menu_row: bool,
    pub(crate) edit_steps: EditSteps,
    pub(crate) modals: ModalDialogs,
    pub(crate) new_sheet: NewSheet,
}

impl Component for EmptyView {
    fn render(&self) -> impl IntoElement {
        let (store, dispatcher, dialogs) = (self.store, self.dispatcher, self.dialogs);
        let modals = self.modals;
        let open_menu = use_state(|| None);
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
            .maybe_child(self.has_menu_row.then_some(MenuRow {
                store,
                dispatcher,
                dialogs,
                new_sheet: self.new_sheet,
                edit_steps: self.edit_steps,
                open: open_menu,
            }))
            .child(toolbar(
                store_ref.model(),
                (store, dispatcher, dialogs),
                self.new_sheet,
                panel,
            ))
    }
}
