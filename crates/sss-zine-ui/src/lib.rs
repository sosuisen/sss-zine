//! The screen of sss-zine.
//!
//! This crate turns what the artist does into events for the model (`sss-zine-core`) and
//! draws the state of the model.
//! Every event goes to the model through the dispatcher (`sss-zine-dispatcher`).

mod file_dialogs;
mod font_size_field;
mod object_panel;
mod objects;
mod os_dialog;
mod sheet_png;
mod sheet_size_dialog;
mod sheet_view;
mod toolbar;

use freya::prelude::*;
use std::path::PathBuf;

use sss_zine_core::{Event as ModelEvent, OpenFailure, ScreenEffect};
use sss_zine_dispatcher::{Dispatcher, Store};

use file_dialogs::Answer;
pub use file_dialogs::FileDialogs;
use sheet_png::draw_sheet_png;
use sheet_size_dialog::SheetSizeDialog;
use sheet_view::SheetView;

/// Returns the root of the screen.
///
/// Shows the sheet size dialog until the sheet is made, and the sheet after that.
/// `store` keeps the model that the screen starts from. The screen only reads the model.
/// Every event of the screen goes to the model through `dispatcher`.
/// `dialogs` ask the artist where to save the sheet, and which save file to open.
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
            ScreenEffect::AskSavePath { default_name } => send_answer(
                store,
                dispatcher,
                dialogs,
                dialogs.peek().ask_save_path(default_name),
                ModelEvent::SavePathChosen,
                ModelEvent::SaveCancelled,
            ),
            ScreenEffect::AskOpenPath => send_answer(
                store,
                dispatcher,
                dialogs,
                dialogs.peek().ask_open_path(),
                ModelEvent::OpenPathChosen,
                ModelEvent::OpenCancelled,
            ),
            ScreenEffect::AskExportPath { default_name } => send_answer(
                store,
                dispatcher,
                dialogs,
                dialogs.peek().ask_export_path(default_name),
                ModelEvent::ExportPathChosen,
                ModelEvent::ExportCancelled,
            ),
            ScreenEffect::DrawSheetPng { sheet, path } => {
                let bytes = draw_sheet_png(sheet);
                send(
                    store,
                    dispatcher,
                    dialogs,
                    ModelEvent::SheetPngDrawn { path, bytes },
                );
            }
        }
    }
}

fn send_answer(
    store: State<Store>,
    dispatcher: State<Dispatcher>,
    dialogs: State<FileDialogs>,
    answer: Answer,
    chosen: fn(PathBuf) -> ModelEvent,
    cancelled: ModelEvent,
) {
    spawn(async move {
        let event = answer.await.map_or(cancelled, chosen);
        send(store, dispatcher, dialogs, event);
    });
}

const OPEN: &str = "開く";

const OPEN_FAILED: &str = "ファイルを開けませんでした。";

const OPEN_FAILED_NEWER_VERSION: &str =
    "新しい版のsss-zineで保存されたファイルです。sss-zineを新しくしてください。";

fn open_failure_text(failure: OpenFailure) -> &'static str {
    match failure {
        OpenFailure::NewerVersion => OPEN_FAILED_NEWER_VERSION,
        OpenFailure::Unreadable => OPEN_FAILED,
    }
}

fn open_button(
    store: State<Store>,
    dispatcher: State<Dispatcher>,
    dialogs: State<FileDialogs>,
) -> Button {
    Button::new()
        .on_press(move |_| send(store, dispatcher, dialogs, ModelEvent::OpenPressed))
        .child(OPEN)
}

fn location_of(event: &Event<PointerEventData>) -> (f32, f32) {
    let location = event.global_location();
    (location.x as f32, location.y as f32)
}
