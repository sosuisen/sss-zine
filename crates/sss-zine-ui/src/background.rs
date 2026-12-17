use freya::prelude::*;
use sss_zine_core::{Event as ModelEvent, Model, Sheet};
use sss_zine_dispatcher::{Dispatcher, Store};

use crate::{
    CONTROL_BORDER_COLOR, FileDialogs,
    color_panel::ColorPanel,
    icon_button::{Icon, IconButton},
    objects::{ImageHandles, background_image_view, sheet_paper},
    rgb::{color_of, rgb_of},
    send,
};

const PICKER: &str = "背景色の選択";

pub(crate) fn background_picker(
    value: Color,
    is_asking: bool,
    mut on_change: impl FnMut(Color) + 'static,
) -> Rect {
    rect()
        .a11y_role(AccessibilityRole::Group)
        .a11y_alt(PICKER)
        .corner_radius(4.)
        .border(
            Border::new()
                .fill(CONTROL_BORDER_COLOR)
                .width(1.)
                .alignment(BorderAlignment::Outer),
        )
        .child(
            ColorPanel::new(rgb_of(value), move |picked| {
                on_change(color_of(picked));
            })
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

const BACKGROUND_IMAGE_FAILED: &str = "背景画像のファイルを読めませんでした。";

pub(crate) fn background_image_failed_text() -> &'static str {
    BACKGROUND_IMAGE_FAILED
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
        .child(label().text("背景画像"))
        .child(
            Button::new()
                .enabled(!is_busy)
                .on_press(move |_| select_background_image(store, dispatcher, dialogs))
                .child("選択"),
        )
        .child(
            Button::new()
                .enabled(has_image)
                .on_press(move |_| remove_background_image(store, dispatcher, dialogs))
                .child("外す"),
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
    mut is_settings: State<bool>,
    sheet: &Sheet,
    handles: &ImageHandles,
) -> Rect {
    rect()
        .horizontal()
        .width(Size::fill())
        .padding(8.)
        .spacing(8.)
        .cross_align(Alignment::Center)
        .background((60, 60, 60))
        .child(sheet_thumbnail(sheet, handles))
        .child(label().text("台紙"))
        .child(IconButton::new(Icon::Settings, "設定", move |_| {
            is_settings.set(true);
        }))
        .child(sheet_size(sheet))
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
                .a11y_alt("台紙のサムネイル")
                .maybe_child(background_image_view(sheet, handles, scale)),
        )
}
