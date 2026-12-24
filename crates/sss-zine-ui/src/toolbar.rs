use color_picker::Hoverable;
use freya::{i18n::t, prelude::*};
use sss_zine_core::{Event as ModelEvent, ImageSelectedEvent, Model, SelectedEvent};
use sss_zine_dispatcher::{Dispatcher, Store};
use sss_zine_document::{Object, SheetSize};

use crate::{
    FileDialogs, NewSheet,
    check_box::{CheckBox, check_box},
    drawing_menu::AddShapeMenu,
    icon_button::{Icon, IconButton, icon as icon_of},
    language::without_isolation,
    look_field::{LookField, LookValue},
    object_panel::PanelState,
    open_button, open_failure_text, press_save, send,
    size_field::{SMALL_FONT_SIZE, Side, SizeField, can_keep_ratio},
    theme::{colors, toggle_look},
};

const FAILED_COLOR: (u8, u8, u8) = (255, 140, 140);
const CALLOUT_LAYER: i16 = 900;
const TOOLBAR_COLOR: (u8, u8, u8) = (60, 60, 60);

const TOGGLE_SIZE: f32 = 18.;
const TOGGLE_ICON_SIZE: f32 = 14.;
const TOGGLE_DISABLED_COLOR: (u8, u8, u8) = (140, 140, 140);
const TEXT_BUTTON_BORDER_COLOR: (u8, u8, u8) = (150, 150, 150);

const TOOLBAR_HEIGHT: f32 = 56.;
const SIZE_ROW_HEIGHT: f32 = 19.;
const SIZE_ROW_SPACING: f32 = 2.;
const DIVIDER_HEIGHT: f32 = 24.;
const DIVIDER_COLOR: (u8, u8, u8) = (120, 120, 120);

pub(crate) fn toolbar(
    model: &Model,
    (store, dispatcher, dialogs): (State<Store>, State<Dispatcher>, State<FileDialogs>),
    new_sheet: NewSheet,
    panel: PanelState,
) -> Rect {
    let has_sheet = model.sheet().is_some();
    let toolbar = rect()
        .a11y_role(AccessibilityRole::Toolbar)
        .a11y_alt(t!("toolbar"))
        .width(Size::fill())
        .height(Size::px(TOOLBAR_HEIGHT))
        .horizontal()
        .cross_align(Alignment::Center)
        .spacing(6.)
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
        .child(
            IconButton::new(Icon::Export, t!("export"), move |_| {
                send(store, dispatcher, dialogs, ModelEvent::ExportPressed);
            })
            .enabled(has_sheet),
        )
        .child(divider())
        .child(
            IconButton::new(Icon::AddText, t!("add-text"), move |_| {
                send(store, dispatcher, dialogs, ModelEvent::AddTextPressed);
            })
            .enabled(has_sheet),
        )
        .child(
            IconButton::new(Icon::AddVerticalText, t!("add-vertical-text"), move |_| {
                send(
                    store,
                    dispatcher,
                    dialogs,
                    ModelEvent::AddVerticalTextPressed,
                );
            })
            .enabled(has_sheet),
        )
        .child(AddShapeMenu {
            store,
            dispatcher,
            dialogs,
            state: panel.shape_menu,
            is_enabled: has_sheet,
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
    let first_row = size_row()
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
            (panel.angle_focus, panel.modals.is_shown()),
            (store, dispatcher),
        ));
    let second_row = size_row()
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
        ));
    let buttons = rect()
        .spacing(SIZE_ROW_SPACING)
        .child(size_row().child(flip_toggles(selected, (store, dispatcher))))
        .child(size_row().child(original_size_button(selected, (store, dispatcher))));
    rect()
        .horizontal()
        .cross_align(Alignment::Center)
        .spacing(4.)
        .font_size(SMALL_FONT_SIZE)
        .child(
            rect()
                .spacing(SIZE_ROW_SPACING)
                .child(first_row)
                .child(second_row),
        )
        .child(buttons)
}

fn size_row() -> Rect {
    rect()
        .horizontal()
        .height(Size::px(SIZE_ROW_HEIGHT))
        .spacing(4.)
        .cross_align(Alignment::Center)
}

fn original_size_button(
    selected: Option<&Object>,
    (store, dispatcher): (State<Store>, State<Dispatcher>),
) -> Hoverable {
    let is_enabled = selected.is_some_and(|object| object.as_image().is_some());
    let color = if is_enabled {
        Color::WHITE
    } else {
        Color::from(TOGGLE_DISABLED_COLOR)
    };
    let name = t!("original-size");
    Hoverable::button(
        rect()
            .a11y_role(AccessibilityRole::Button)
            .a11y_alt(name.clone())
            .a11y_enabled(is_enabled)
            .a11y_focusable(is_enabled)
            .padding((1., 6.))
            .corner_radius(3.)
            .border(
                Border::new()
                    .fill(if is_enabled {
                        Color::from(TEXT_BUTTON_BORDER_COLOR)
                    } else {
                        Color::from(TOGGLE_DISABLED_COLOR)
                    })
                    .width(1.)
                    .alignment(BorderAlignment::Inner),
            )
            .maybe(is_enabled, |el| {
                el.on_press(move |_| {
                    let mut store = store;
                    if let Some(mut image) = dispatcher.peek().selected_image(&mut store.write()) {
                        image.dispatch(ImageSelectedEvent::OriginalSizePressed);
                    }
                })
            })
            .child(label().max_lines(1).color(color).text(name)),
    )
    .enabled(is_enabled)
}

fn flip_toggles(
    selected: Option<&Object>,
    (store, dispatcher): (State<Store>, State<Dispatcher>),
) -> Rect {
    let press = move |event: SelectedEvent| {
        move || {
            let mut store = store;
            if let Some(mut selected) = dispatcher.peek().selected(&mut store.write()) {
                selected.dispatch(event.clone());
            }
        }
    };
    rect()
        .horizontal()
        .spacing(2.)
        .child(toggle(
            (Icon::FlipHorizontally, t!("flip-horizontally")),
            selected.map(Object::is_flipped_horizontally),
            press(SelectedEvent::FlipHorizontallyPressed),
        ))
        .child(toggle(
            (Icon::FlipVertically, t!("flip-vertically")),
            selected.map(Object::is_flipped_vertically),
            press(SelectedEvent::FlipVerticallyPressed),
        ))
}

fn toggle(
    (icon, name): (Icon, String),
    state: Option<bool>,
    on_press: impl Fn() + 'static,
) -> TooltipContainer {
    let is_enabled = state.is_some();
    let is_on = state == Some(true);
    let (background, color) = match (is_enabled, is_on) {
        (false, _) => (Color::TRANSPARENT, Color::from(TOGGLE_DISABLED_COLOR)),
        (true, true) => (colors().active, Color::WHITE),
        (true, false) => (Color::TRANSPARENT, Color::WHITE),
    };
    let button = Hoverable::button(
        rect()
            .a11y_role(AccessibilityRole::Button)
            .a11y_alt(name.clone())
            .a11y_enabled(is_enabled)
            .a11y_focusable(is_enabled)
            .a11y_builder(move |node| node.set_toggled(is_on.into()))
            .width(Size::px(TOGGLE_SIZE))
            .height(Size::px(TOGGLE_SIZE))
            .center()
            .corner_radius(3.)
            .background(background)
            .maybe(is_enabled, |el| el.on_press(move |_| on_press()))
            .child(icon_of(icon, TOGGLE_ICON_SIZE).color(color)),
    )
    .look(toggle_look(is_on))
    .enabled(is_enabled);
    TooltipContainer::new(Tooltip::new_text(name))
        .position(AttachedPosition::Bottom)
        .child(button)
}

fn divider() -> Rect {
    rect()
        .a11y_role(AccessibilityRole::Splitter)
        .a11y_alt(t!("divider"))
        .width(Size::px(1.))
        .height(Size::px(DIVIDER_HEIGHT))
        .margin((0., 4.))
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
    if model.is_dropped_image_too_large() {
        callouts = callouts.child(failure_callout(too_large_text()));
    }
    callouts
}

fn too_large_text() -> String {
    let max = SheetSize::MAX_SIDE.to_string();
    without_isolation(t!("dropped-image-too-large", max: max))
}

fn failure_callout(text: String) -> Rect {
    rect()
        .layer(Layer::Relative(CALLOUT_LAYER))
        .margin(8.)
        .padding(8.)
        .background(TOOLBAR_COLOR)
        .child(label().color(FAILED_COLOR).text(text))
}
