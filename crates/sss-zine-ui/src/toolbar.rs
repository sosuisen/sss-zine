use freya::{i18n::t, prelude::*};
use sss_zine_core::{Event as ModelEvent, Model};
use sss_zine_dispatcher::{Dispatcher, Store};

use crate::{
    FileDialogs, NewSheet,
    check_box::{CheckBox, check_box},
    drawing_menu::AddShapeMenu,
    icon_button::{Icon, IconButton},
    look_field::{LookField, LookValue},
    object_panel::PanelState,
    open_button, open_failure_text, press_save, send,
    size_field::{SMALL_FONT_SIZE, Side, SizeField, can_keep_ratio},
};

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
    panel: PanelState,
) -> Rect {
    let toolbar = rect()
        .a11y_role(AccessibilityRole::Toolbar)
        .a11y_alt(t!("toolbar"))
        .width(Size::fill())
        .height(Size::px(TOOLBAR_HEIGHT))
        .horizontal()
        .cross_align(Alignment::Center)
        .spacing(4.)
        .padding(8.)
        .background(TOOLBAR_COLOR)
        .color((255, 255, 255))
        .child(
            IconButton::new(Icon::NewSheet, t!("new-sheet"), move |_| {
                new_sheet.open();
            })
            .name_side(AttachedPosition::Right),
        )
        .child(open_button(store, dispatcher, dialogs))
        .child(
            IconButton::new(Icon::Save, t!("save"), move |_| {
                press_save(store, dispatcher, dialogs);
            })
            .enabled(model.has_unsaved_changes()),
        )
        .child(IconButton::new(Icon::Export, t!("export"), move |_| {
            send(store, dispatcher, dialogs, ModelEvent::ExportPressed);
        }))
        .child(divider())
        .child(IconButton::new(Icon::AddText, t!("add-text"), move |_| {
            send(store, dispatcher, dialogs, ModelEvent::AddTextPressed);
        }))
        .child(AddShapeMenu {
            store,
            dispatcher,
            dialogs,
            state: panel.shape_menu,
        })
        .child(divider())
        .child(size_block(model, panel, (store, dispatcher, dialogs)));
    rect()
        .width(Size::fill())
        .child(toolbar)
        .child(failure_callouts(model))
}

fn size_block(
    model: &Model,
    panel: PanelState,
    states: (State<Store>, State<Dispatcher>, State<FileDialogs>),
) -> Rect {
    let selected = model.selected_object();
    let keeps_ratio = model.keeps_ratio();
    let (store, dispatcher, dialogs) = states;
    let first_row = rect()
        .horizontal()
        .spacing(4.)
        .cross_align(Alignment::Center)
        .child(SizeField::new(
            Side::Width,
            selected,
            panel.width_focus,
            states,
        ))
        .child(label().text(t!("angle-label")))
        .child(LookField::new(
            LookValue::Angle,
            selected,
            panel.angle_focus,
            (store, dispatcher),
        ));
    rect()
        .font_size(SMALL_FONT_SIZE)
        .spacing(2.)
        .child(first_row)
        .child(
            rect()
                .horizontal()
                .spacing(4.)
                .cross_align(Alignment::Center)
                .child(SizeField::new(
                    Side::Height,
                    selected,
                    panel.height_focus,
                    states,
                ))
                .child(check_box(
                    CheckBox {
                        name: t!("keep-ratio"),
                        focus: panel.keep_ratio_focus,
                        is_on: keeps_ratio,
                        is_enabled: selected.is_some_and(can_keep_ratio),
                    },
                    move || {
                        send(
                            store,
                            dispatcher,
                            dialogs,
                            ModelEvent::KeepsRatioChosen(!keeps_ratio),
                        );
                    },
                )),
        )
}

fn divider() -> Rect {
    rect()
        .a11y_role(AccessibilityRole::Splitter)
        .a11y_alt(t!("divider"))
        .width(Size::px(1.))
        .height(Size::px(DIVIDER_HEIGHT))
        .background(DIVIDER_COLOR)
}

fn failure_callouts(model: &Model) -> Rect {
    let mut callouts = rect().width(Size::fill()).height(Size::px(0.));
    if model.has_save_failed() {
        callouts = callouts.child(failure_callout(t!("save-failed")));
    }
    if model.has_export_failed() {
        callouts = callouts.child(failure_callout(t!("export-failed")));
    }
    if let Some(failure) = model.open_failure() {
        callouts = callouts.child(failure_callout(open_failure_text(failure)));
    }
    callouts
}

fn failure_callout(text: String) -> Rect {
    rect()
        .layer(Layer::Relative(CALLOUT_LAYER))
        .margin(8.)
        .padding(8.)
        .background(TOOLBAR_COLOR)
        .child(label().color(FAILED_COLOR).text(text))
}
