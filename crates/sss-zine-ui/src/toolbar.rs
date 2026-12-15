use freya::prelude::*;
use sss_zine_core::{Event as ModelEvent, Model, Object};
use sss_zine_dispatcher::{Dispatcher, Store};

use crate::{
    FileDialogs, FontFamilies, NewSheet,
    font_family_menu::FontFamilyMenu,
    font_size_field::FontSizeField,
    format_dialog::FormatFocuses,
    icon_button::{Icon, IconButton},
    open_button, open_failure_text, press_save, send,
    text_color_field::TextColorField,
    text_target::TextTarget,
};

const SAVE_FAILED: &str = "保存できませんでした";
const EXPORT_FAILED: &str = "書き出せませんでした。";

const FAILED_COLOR: (u8, u8, u8) = (255, 140, 140);
const CALLOUT_LAYER: i16 = 900;
const TOOLBAR_COLOR: (u8, u8, u8) = (60, 60, 60);

#[derive(Clone, Copy)]
pub(crate) struct TextTools {
    pub(crate) font_size_focus: AccessibilityId,
    pub(crate) font_family_focus: AccessibilityId,
    pub(crate) text_color_focus: AccessibilityId,
    pub(crate) format_focuses: FormatFocuses,
    pub(crate) format_shown: State<bool>,
    pub(crate) format_position: State<(f32, f32)>,
    pub(crate) format_grab: State<Option<(f32, f32)>>,
    pub(crate) families: State<FontFamilies>,
    pub(crate) field_areas: [State<Area>; 2],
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
        .background(TOOLBAR_COLOR)
        .color((255, 255, 255))
        .child(IconButton::new(Icon::NewSheet, "新規作成", move |_| {
            new_sheet.open();
        }))
        .child(open_button(store, dispatcher, dialogs))
        .child(
            IconButton::new(Icon::Save, "保存", move |_| {
                press_save(store, dispatcher, dialogs);
            })
            .enabled(model.has_unsaved_changes()),
        )
        .child(IconButton::new(Icon::Export, "書き出す", move |_| {
            send(store, dispatcher, dialogs, ModelEvent::ExportPressed);
        }));
    if let Some(text) = model.selected_object().and_then(Object::as_text) {
        let target = TextTarget {
            id: text.id(),
            store,
            dispatcher,
        };
        let field_areas = text_tools.field_areas;
        toolbar = toolbar.child(
            rect()
                .horizontal()
                .cross_align(Alignment::Center)
                .spacing(8.)
                .on_global_pointer_up(move |event: Event<PointerEventData>| {
                    let location = event.global_location();
                    if field_areas
                        .iter()
                        .any(|area| area.peek().to_f64().contains(location))
                    {
                        target.press_tool_field();
                    } else {
                        target.leave_tool_field();
                    }
                })
                .on_global_key_down(move |event: Event<KeyboardEventData>| {
                    if matches!(event.key, Key::Named(NamedKey::Enter | NamedKey::Escape)) {
                        target.leave_tool_field();
                    }
                })
                .child(FontFamilyMenu {
                    id: text.id(),
                    font_family: text.font_family().map(str::to_owned),
                    families: text_tools.families,
                    focus: text_tools.font_family_focus,
                    store,
                    dispatcher,
                })
                .child(FontSizeField {
                    id: text.id(),
                    font_size: text.font_size(),
                    focus: text_tools.font_size_focus,
                    area: text_tools.field_areas[0],
                    store,
                    dispatcher,
                })
                .child(TextColorField {
                    id: text.id(),
                    color: text.color(),
                    focus: text_tools.text_color_focus,
                    area: text_tools.field_areas[1],
                    store,
                    dispatcher,
                })
                .child(IconButton::new(Icon::Format, "書式", move |_| {
                    let mut format_shown = text_tools.format_shown;
                    format_shown.set(true);
                })),
        );
    }
    rect()
        .width(Size::fill())
        .child(toolbar)
        .child(failure_callouts(model))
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
