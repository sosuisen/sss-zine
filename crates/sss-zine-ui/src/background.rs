use std::path::PathBuf;

use color_picker::ColorPanel;
use freya::{i18n::t, prelude::*};
use sss_zine_core::{Event as ModelEvent, Model};
use sss_zine_dispatcher::{Dispatcher, Store};
use sss_zine_document::Sheet;

use crate::{
    FileDialogs,
    color_swatch::{SWATCH_CORNER_RADIUS, swatch_edge},
    icon_button::{Icon, IconButton},
    language::color_picker_texts,
    modal_dialogs::ModalDialogs,
    object_panel::PanelState,
    objects::{ImageHandles, background_image_view, sheet_paper},
    rgb::rgb_of,
    send,
};

pub(crate) fn background_picker(
    value: Color,
    is_asking: bool,
    on_change: impl FnMut(Color) + 'static,
    on_settle: impl Fn() + 'static,
) -> Rect {
    rect()
        .a11y_role(AccessibilityRole::Group)
        .a11y_alt(t!("background-picker"))
        .corner_radius(SWATCH_CORNER_RADIUS)
        .border(swatch_edge())
        .child(
            ColorPanel::new(value, color_picker_texts(), on_change)
                .on_settle(move |()| on_settle())
                .key(is_asking),
        )
}

pub(crate) fn choose_background(
    store: State<Store>,
    dispatcher: State<Dispatcher>,
    dialogs: State<FileDialogs>,
    color: Color,
) {
    send(
        store,
        dispatcher,
        dialogs,
        ModelEvent::BackgroundColorChosen(rgb_of(color)),
    );
}

pub(crate) fn background_image_failed_text() -> String {
    t!("background-image-failed")
}

pub(crate) fn background_image_row(
    store: State<Store>,
    dispatcher: State<Dispatcher>,
    dialogs: State<FileDialogs>,
) -> Rect {
    let store_ref = store.read();
    let model = store_ref.model();
    let is_busy = is_choosing_background_image(model);
    let has_image = model
        .sheet()
        .is_some_and(|sheet| sheet.background_image().is_some());
    drop(store_ref);
    rect()
        .horizontal()
        .cross_align(Alignment::Center)
        .spacing(8.)
        .child(label().text(t!("background-image")))
        .child(
            Button::new()
                .enabled(!is_busy)
                .on_press(move |_| select_background_image(store, dispatcher, dialogs))
                .child(t!("choose")),
        )
        .child(
            Button::new()
                .enabled(has_image)
                .on_press(move |_| remove_background_image(store, dispatcher, dialogs))
                .child(t!("remove")),
        )
}

fn is_choosing_background_image(model: &Model) -> bool {
    model.is_asking_background_image() || model.pending_background_image().is_some()
}

fn select_background_image(
    store: State<Store>,
    dispatcher: State<Dispatcher>,
    dialogs: State<FileDialogs>,
) {
    let is_busy = is_choosing_background_image(store.peek().model());
    if !is_busy {
        send(
            store,
            dispatcher,
            dialogs,
            ModelEvent::BackgroundImagePressed,
        );
    }
}

fn remove_background_image(
    store: State<Store>,
    dispatcher: State<Dispatcher>,
    dialogs: State<FileDialogs>,
) {
    let has_image = store
        .peek()
        .model()
        .sheet()
        .is_some_and(|sheet| sheet.background_image().is_some());
    if has_image {
        send(
            store,
            dispatcher,
            dialogs,
            ModelEvent::BackgroundImageRemoved,
        );
    }
}

const SHEET_THUMBNAIL_BOX: f32 = 60.;

pub(crate) fn sheet_row(
    panel: PanelState,
    (store, dispatcher, dialogs): (State<Store>, State<Dispatcher>, State<FileDialogs>),
    sheet: &Sheet,
    handles: &ImageHandles,
) -> Rect {
    let modals = panel.modals;
    let mut is_settings = modals.is_settings;
    let is_file_over = panel.is_file_over;
    rect()
        .horizontal()
        .width(Size::fill())
        .padding(8.)
        .spacing(8.)
        .cross_align(Alignment::Center)
        .background((60, 60, 60))
        .on_file_drop(move |event: Event<FileEventData>| {
            event.stop_propagation();
            drop_background_image(
                (is_file_over, modals),
                (store, dispatcher, dialogs),
                event.file_paths.clone(),
            );
        })
        .child(sheet_thumbnail(sheet, handles))
        .child(label().text(t!("sheet")))
        .child(IconButton::new(Icon::Settings, t!("settings"), move |_| {
            is_settings.set(true);
        }))
        .child(sheet_size(sheet))
}

fn drop_background_image(
    (mut is_file_over, modals): (State<bool>, ModalDialogs),
    (store, dispatcher, dialogs): (State<Store>, State<Dispatcher>, State<FileDialogs>),
    paths: Vec<PathBuf>,
) {
    is_file_over.set(false);
    let is_busy = modals.is_shown() || is_choosing_background_image(store.peek().model());
    if !is_busy {
        send(
            store,
            dispatcher,
            dialogs,
            ModelEvent::BackgroundImageDropped(paths),
        );
    }
}

fn sheet_size(sheet: &Sheet) -> Rect {
    let size = sheet.size();
    rect()
        .horizontal()
        .spacing(4.)
        .child(rect().child(label().text("W:")).child(label().text("H:")))
        .child(
            rect()
                .child(label().max_lines(1).text(format!("{}px", size.width())))
                .child(label().max_lines(1).text(format!("{}px", size.height()))),
        )
}

fn sheet_thumbnail(sheet: &Sheet, handles: &ImageHandles) -> Rect {
    let size = sheet.size();
    let scale =
        (SHEET_THUMBNAIL_BOX / size.height() as f32).min(SHEET_THUMBNAIL_BOX / size.width() as f32);
    rect()
        .width(Size::px(SHEET_THUMBNAIL_BOX))
        .height(Size::px(SHEET_THUMBNAIL_BOX))
        .center()
        .child(
            sheet_paper(sheet, scale)
                .a11y_alt(t!("sheet-thumbnail"))
                .maybe_child(
                    background_image_view(sheet, handles, scale)
                        .map(|view| view.a11y_alt(t!("background-image"))),
                ),
        )
}
