//! The screen of sss-zine.
//!
//! This crate turns what the artist does into events for the model (`sss-zine-core`) and
//! draws the state of the model.
//! Every event goes to the model through the dispatcher (`sss-zine-dispatcher`).

mod file_dialogs;
mod object_panel;
mod objects;
mod os_dialog;
mod sheet_size_dialog;
mod sheet_view;
mod toolbar;

use freya::prelude::*;
use sss_zine_core::{Event as ModelEvent, ScreenEffect};
use sss_zine_dispatcher::{Dispatcher, Store};

pub use file_dialogs::FileDialogs;
use sheet_size_dialog::SheetSizeDialog;
use sheet_view::SheetView;

/// Returns the root of the screen.
///
/// Shows the sheet size dialog until the sheet is made, and the sheet after that.
/// `store` keeps the model that the screen starts from. The screen only reads the model.
/// Every event of the screen goes to the model through `dispatcher`.
/// `dialogs` ask the artist where to save the sheet.
pub fn root(store: Store, dispatcher: Dispatcher, dialogs: FileDialogs) -> impl IntoElement {
    let dispatcher = use_state(move || dispatcher);
    let store = use_state(move || store);
    let dialogs = use_state(move || dialogs);

    let has_sheet = store.read().model().sheet().is_some();
    if has_sheet {
        SheetView {
            store,
            dispatcher,
            dialogs,
        }
        .into_element()
    } else {
        SheetSizeDialog {
            store,
            dispatcher,
            dialogs,
        }
        .into_element()
    }
}

fn send(
    mut store: State<Store>,
    dispatcher: State<Dispatcher>,
    dialogs: State<FileDialogs>,
    event: ModelEvent,
) {
    let effects = dispatcher.peek().dispatch(&mut store.write(), event);
    for effect in effects {
        match effect {
            ScreenEffect::AskSavePath { default_name } => {
                let answer = dialogs.peek().ask_save_path(default_name);
                spawn(async move {
                    let event = match answer.await {
                        Some(path) => ModelEvent::SavePathChosen(path),
                        None => ModelEvent::SaveCancelled,
                    };
                    send(store, dispatcher, dialogs, event);
                });
            }
            ScreenEffect::AskOpenPath => {}
        }
    }
}

fn location_of(event: &Event<PointerEventData>) -> (f32, f32) {
    let location = event.global_location();
    (location.x as f32, location.y as f32)
}
