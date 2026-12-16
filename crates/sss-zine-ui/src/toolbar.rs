use freya::prelude::*;
use sss_zine_core::{Event as ModelEvent, Model};
use sss_zine_dispatcher::{Dispatcher, Store};

use crate::{
    FileDialogs, NewSheet,
    drawing_menu::{AddShapeMenu, ShapeMenuState},
    icon_button::{Icon, IconButton},
    open_button, open_failure_text, press_save, send,
};

const SAVE_FAILED: &str = "保存できませんでした";
const EXPORT_FAILED: &str = "書き出せませんでした。";

const FAILED_COLOR: (u8, u8, u8) = (255, 140, 140);
const CALLOUT_LAYER: i16 = 900;
const TOOLBAR_COLOR: (u8, u8, u8) = (60, 60, 60);

const TOOLBAR_HEIGHT: f32 = 56.;
const DIVIDER_HEIGHT: f32 = 24.;
const DIVIDER_COLOR: (u8, u8, u8) = (120, 120, 120);

pub(crate) fn toolbar(
    model: &Model,
    (store, dispatcher, dialogs): (State<Store>, State<Dispatcher>, State<FileDialogs>),
    new_sheet: NewSheet,
    shape_menu: ShapeMenuState,
) -> Rect {
    let toolbar = rect()
        .a11y_role(AccessibilityRole::Toolbar)
        .a11y_alt("ツールバー")
        .width(Size::fill())
        .height(Size::px(TOOLBAR_HEIGHT))
        .horizontal()
        .cross_align(Alignment::Center)
        .spacing(16.)
        .padding(8.)
        .background(TOOLBAR_COLOR)
        .color((255, 255, 255))
        .child(
            IconButton::new(Icon::NewSheet, "新規作成", move |_| {
                new_sheet.open();
            })
            .name_side(AttachedPosition::Right),
        )
        .child(open_button(store, dispatcher, dialogs))
        .child(
            IconButton::new(Icon::Save, "保存", move |_| {
                press_save(store, dispatcher, dialogs);
            })
            .enabled(model.has_unsaved_changes()),
        )
        .child(IconButton::new(Icon::Export, "書き出す", move |_| {
            send(store, dispatcher, dialogs, ModelEvent::ExportPressed);
        }))
        .child(divider())
        .child(IconButton::new(
            Icon::AddText,
            "テキストを追加",
            move |_| {
                send(store, dispatcher, dialogs, ModelEvent::AddTextPressed);
            },
        ))
        .child(AddShapeMenu {
            store,
            dispatcher,
            dialogs,
            state: shape_menu,
        });
    rect()
        .width(Size::fill())
        .child(toolbar)
        .child(failure_callouts(model))
}

fn divider() -> Rect {
    rect()
        .a11y_role(AccessibilityRole::Splitter)
        .a11y_alt("仕切り")
        .width(Size::px(1.))
        .height(Size::px(DIVIDER_HEIGHT))
        .background(DIVIDER_COLOR)
}

fn failure_callouts(model: &Model) -> Rect {
    let mut callouts = rect().width(Size::fill()).height(Size::px(0.));
    if model.has_save_failed() {
        callouts = callouts.child(failure_callout(SAVE_FAILED));
    }
    if model.has_export_failed() {
        callouts = callouts.child(failure_callout(EXPORT_FAILED));
    }
    if let Some(failure) = model.open_failure() {
        callouts = callouts.child(failure_callout(open_failure_text(failure)));
    }
    callouts
}

fn failure_callout(text: &'static str) -> Rect {
    rect()
        .layer(Layer::Relative(CALLOUT_LAYER))
        .margin(8.)
        .padding(8.)
        .background(TOOLBAR_COLOR)
        .child(label().color(FAILED_COLOR).text(text))
}
