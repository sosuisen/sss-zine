//! The screen of sss-zine.
//!
//! This crate turns what the artist does into events for the model (`sss-zine-core`) and
//! draws the state of the model.
//! Every event goes to the model through the dispatcher (`sss-zine-dispatcher`).

mod object_panel;
mod objects;
mod os_dialog;
mod save_dialog;
mod sheet_size_dialog;
mod sheet_view;
mod toolbar;

use freya::prelude::*;
use sss_zine_core::{Event as ModelEvent, ScreenEffect};
use sss_zine_dispatcher::{Dispatcher, Store};

pub use save_dialog::SaveDialog;
use sheet_size_dialog::SheetSizeDialog;
use sheet_view::SheetView;

/// Returns the root of the screen.
///
/// Shows the sheet size dialog until the sheet is made, and the sheet after that.
/// `store` keeps the model that the screen starts from. The screen only reads the model.
/// Every event of the screen goes to the model through `dispatcher`.
/// `save_dialog` asks the artist where to save the sheet.
pub fn root(store: Store, dispatcher: Dispatcher, save_dialog: SaveDialog) -> impl IntoElement {
    let dispatcher = use_state(move || dispatcher);
    let store = use_state(move || store);
    let save_dialog = use_state(move || save_dialog);

    let has_sheet = store.read().model().sheet().is_some();
    if has_sheet {
        SheetView {
            store,
            dispatcher,
            save_dialog,
        }
        .into_element()
    } else {
        SheetSizeDialog {
            store,
            dispatcher,
            save_dialog,
        }
        .into_element()
    }
}

fn send(
    mut store: State<Store>,
    dispatcher: State<Dispatcher>,
    save_dialog: State<SaveDialog>,
    event: ModelEvent,
) {
    let effects = dispatcher.peek().dispatch(&mut store.write(), event);
    for effect in effects {
        match effect {
            ScreenEffect::AskSavePath { default_name } => {
                let answer = save_dialog.peek().ask(default_name);
                spawn(async move {
                    let event = match answer.await {
                        Some(path) => ModelEvent::SavePathChosen(path),
                        None => ModelEvent::SaveCancelled,
                    };
                    send(store, dispatcher, save_dialog, event);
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
