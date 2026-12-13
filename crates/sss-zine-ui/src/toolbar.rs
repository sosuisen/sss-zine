use freya::prelude::*;
use sss_zine_core::{Event as ModelEvent, Model, Object};
use sss_zine_dispatcher::{Dispatcher, Store};

use crate::{
    FileDialogs, FontFamilies, NewSheet, font_family_menu::FontFamilyMenu,
    font_size_field::FontSizeField, open_button, open_failure_text, press_save, send,
};

const SAVE_FAILED: &str = "保存できませんでした";
const EXPORT_FAILED: &str = "書き出せませんでした。";

const FAILED_COLOR: (u8, u8, u8) = (255, 140, 140);

#[derive(Clone, Copy)]
pub(crate) struct TextTools {
    pub(crate) font_size_focus: AccessibilityId,
    pub(crate) font_family_focus: AccessibilityId,
    pub(crate) families: State<FontFamilies>,
}

pub(crate) fn toolbar(
    model: &Model,
    store: State<Store>,
    dispatcher: State<Dispatcher>,
    dialogs: State<FileDialogs>,
    new_sheet: NewSheet,
    text_tools: TextTools,
) -> Rect {
    let mut toolbar = rect()
        .a11y_role(AccessibilityRole::Toolbar)
        .a11y_alt("ツールバー")
        .width(Size::fill())
        .horizontal()
        .cross_align(Alignment::Center)
        .spacing(16.)
        .padding(8.)
        .background((60, 60, 60))
        .color((255, 255, 255))
        .child(
            Button::new()
                .on_press(move |_| new_sheet.open())
                .child("新規作成"),
        )
        .child(open_button(store, dispatcher, dialogs))
        .child(
            Button::new()
                .enabled(model.has_unsaved_changes())
                .on_press(move |_| press_save(store, dispatcher, dialogs))
                .child("保存"),
        )
        .child(
            Button::new()
                .on_press(move |_| {
                    send(store, dispatcher, dialogs, ModelEvent::ExportPressed);
                })
                .child("書き出す"),
        );
    if model.has_save_failed() {
        toolbar = toolbar.child(label().color(FAILED_COLOR).text(SAVE_FAILED));
    }
    if model.has_export_failed() {
        toolbar = toolbar.child(label().color(FAILED_COLOR).text(EXPORT_FAILED));
    }
    if let Some(failure) = model.open_failure() {
        toolbar = toolbar.child(label().color(FAILED_COLOR).text(open_failure_text(failure)));
    }
    if let Some(text) = model.selected_object().and_then(Object::as_text) {
        toolbar = toolbar.child(
            rect()
                .horizontal()
                .cross_align(Alignment::Center)
                .spacing(8.)
                .child(FontFamilyMenu {
                    font_family: text.font_family().map(str::to_owned),
                    families: text_tools.families,
                    focus: text_tools.font_family_focus,
                    store,
                    dispatcher,
                })
                .child(FontSizeField {
                    font_size: text.font_size(),
                    focus: text_tools.font_size_focus,
                    store,
                    dispatcher,
                }),
        );
    }
    toolbar
}
