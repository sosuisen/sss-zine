use freya::prelude::*;
use sss_zine_core::{
    LetterSpacing, LineHeight, ObjectId, RgbColor, TextAlign as CoreAlign, TextObject,
    TextSelectedEvent, TextShadow,
};
use sss_zine_dispatcher::{Dispatcher, Store};

use crate::{
    FontFamilies, PressedInside,
    floating_dialog::{Closing, DialogPlace, FieldFocuses, floating_dialog},
    font_family_menu::FontFamilyMenu,
    font_size_field::FontSizeField,
    object_options::ObjectOptions,
    shadow_fields::ShadowFields,
    spacing_fields::{LETTER_SPACING, LINE_HEIGHT, SpacingField, SpacingKind, SpacingValue},
    text_color_field::TextColorField,
    text_target::TextTarget,
};

const TITLE: &str = "文字の書式";
const BOLD: &str = "太字";
const ITALIC: &str = "斜体";
const SHADOW: &str = "影";
const WIDTH: f32 = 320.;
const SELECTED_COLOR: (u8, u8, u8) = (0, 120, 255);
const IDLE_COLOR: (u8, u8, u8) = (235, 235, 235);
const DISABLED_TEXT_COLOR: (u8, u8, u8) = (170, 170, 170);

#[derive(Clone, Copy, PartialEq)]
pub(crate) struct SelectedFormat {
    id: ObjectId,
    is_bold: bool,
    is_italic: bool,
    align: CoreAlign,
    shadow: TextShadow,
    letter_spacing: LetterSpacing,
    line_height: LineHeight,
}

impl SelectedFormat {
    pub(crate) fn of(text: &TextObject) -> Self {
        Self {
            id: text.id(),
            is_bold: text.is_bold(),
            is_italic: text.is_italic(),
            align: text.align(),
            shadow: text.shadow(),
            letter_spacing: text.letter_spacing(),
            line_height: text.line_height(),
        }
    }
}

#[derive(Clone, Copy)]
pub(crate) struct TextTools {
    pub(crate) font_size_focus: AccessibilityId,
    pub(crate) font_family_focus: AccessibilityId,
    pub(crate) text_color_focus: AccessibilityId,
    pub(crate) format_focuses: FormatFocuses,
    pub(crate) options: ObjectOptions,
    pub(crate) format_position: State<Option<(f32, f32)>>,
    pub(crate) families: State<FontFamilies>,
}

#[derive(Clone, PartialEq)]
pub(crate) struct SelectedText {
    id: ObjectId,
    font_family: Option<String>,
    font_size: u32,
    color: RgbColor,
}

impl SelectedText {
    pub(crate) fn of(text: &TextObject) -> Self {
        Self {
            id: text.id(),
            font_family: text.font_family().map(str::to_owned),
            font_size: text.font_size(),
            color: text.color(),
        }
    }
}

#[derive(Clone, Copy, PartialEq)]
pub(crate) struct FormatFocuses {
    bold: AccessibilityId,
    italic: AccessibilityId,
    aligns: [AccessibilityId; 4],
    shadow: AccessibilityId,
    shadow_fields: [AccessibilityId; 4],
    letter_spacing: AccessibilityId,
    line_height: AccessibilityId,
}

impl FormatFocuses {
    pub(crate) fn new() -> Self {
        Self {
            bold: use_a11y(),
            italic: use_a11y(),
            aligns: [use_a11y(), use_a11y(), use_a11y(), use_a11y()],
            shadow: use_a11y(),
            shadow_fields: [use_a11y(), use_a11y(), use_a11y(), use_a11y()],
            letter_spacing: use_a11y(),
            line_height: use_a11y(),
        }
    }

    fn release(self) {
        let all = [self.bold, self.italic, self.shadow]
            .into_iter()
            .chain(self.aligns)
            .chain(self.shadow_fields);
        for focus in all.filter(|focus| focus.is_focused()) {
            focus.request_unfocus();
        }
    }

    fn is_shadow_field_focused(self) -> bool {
        self.shadow_fields.iter().any(|focus| focus.is_focused())
    }

    pub(crate) fn is_any_focused(self) -> bool {
        self.bold.is_focused()
            || self.italic.is_focused()
            || self.aligns.iter().any(|focus| focus.is_focused())
            || self.shadow.is_focused()
            || self.is_shadow_field_focused()
            || self.letter_spacing.is_focused()
            || self.line_height.is_focused()
    }
}

#[derive(Clone, Copy, PartialEq)]
pub(crate) struct FormatPlace {
    pub(crate) position: State<Option<(f32, f32)>>,
}

impl FormatPlace {
    pub(crate) fn new() -> Self {
        Self {
            position: use_state(|| None),
        }
    }
}

#[derive(PartialEq)]
pub(crate) struct FormatDialog {
    pub(crate) text: SelectedText,
    pub(crate) families: State<FontFamilies>,
    pub(crate) selected: Option<SelectedFormat>,
    pub(crate) store: State<Store>,
    pub(crate) dispatcher: State<Dispatcher>,
    pub(crate) options: ObjectOptions,
    pub(crate) position: State<Option<(f32, f32)>>,
    pub(crate) focuses: FormatFocuses,
    pub(crate) fields: [AccessibilityId; 3],
    pub(crate) is_covered: bool,
}

impl Component for FormatDialog {
    fn render(&self) -> impl IntoElement {
        let (store, options) = (self.store, self.options);
        let place = DialogPlace::use_place(self.position, WIDTH, options.first_place(WIDTH));
        let inside = use_hook(PressedInside::default);
        let escapes = use_hook(FieldFocuses::default);
        let (is_covered, fields) = (self.is_covered, self.fields);
        for field in fields
            .into_iter()
            .chain([self.focuses.letter_spacing, self.focuses.line_height])
        {
            escapes.add(field);
        }
        for field in self.focuses.shadow_fields {
            escapes.add(field);
        }
        let target = self.selected.map(|selected| TextTarget {
            id: selected.id,
            store: self.store,
            dispatcher: self.dispatcher,
        });
        let send = move |event: TextSelectedEvent| {
            if let Some(target) = target {
                target.send(event);
            }
        };
        let selected = self.selected;
        let focuses = self.focuses;
        let shadow_fields = ShadowFields {
            selected: selected.map(|selected| (selected.id, selected.shadow)),
            store: self.store,
            dispatcher: self.dispatcher,
            focuses: focuses.shadow_fields,
        };
        let spacing = spacing_rows(selected, focuses, (self.store, self.dispatcher));
        let text = text_rows(
            &self.text,
            self.families,
            (fields, selected.is_none()),
            (self.store, self.dispatcher),
        );

        floating_dialog(
            TITLE,
            place,
            Closing {
                options,
                store,
                is_covered,
                fields: escapes.clone(),
            },
            body(selected, focuses, send, (text, spacing, shadow_fields)),
        )
        .on_mouse_down({
            let inside = inside.clone();
            move |_| inside.mark()
        })
        .on_global_pointer_down(move |_| {
            if !inside.take() {
                focuses.release();
            }
        })
    }
}

fn body(
    selected: Option<SelectedFormat>,
    focuses: FormatFocuses,
    send: impl Fn(TextSelectedEvent) + Copy + 'static,
    (text, spacing, shadow_fields): (Rect, Rect, ShadowFields),
) -> Rect {
    let is_bold = selected.is_some_and(|selected| selected.is_bold);
    let is_italic = selected.is_some_and(|selected| selected.is_italic);
    rect()
        .padding(12.)
        .spacing(10.)
        .child(text)
        .child(
            rect()
                .horizontal()
                .spacing(6.)
                .child(choice(
                    BOLD,
                    (AccessibilityRole::CheckBox, focuses.bold),
                    selected.map(|_| is_bold),
                    move || send(TextSelectedEvent::BoldChanged(!is_bold)),
                ))
                .child(choice(
                    ITALIC,
                    (AccessibilityRole::CheckBox, focuses.italic),
                    selected.map(|_| is_italic),
                    move || send(TextSelectedEvent::ItalicChanged(!is_italic)),
                )),
        )
        .child(align_row(selected, focuses, send))
        .child(spacing)
        .child(shadow_choice(selected, focuses, send))
        .child(shadow_fields)
}

fn text_rows(
    text: &SelectedText,
    families: State<FontFamilies>,
    ([font_size_focus, font_family_focus, text_color_focus], is_modal): (
        [AccessibilityId; 3],
        bool,
    ),
    (store, dispatcher): (State<Store>, State<Dispatcher>),
) -> Rect {
    rect()
        .spacing(10.)
        .child(FontFamilyMenu {
            id: text.id,
            font_family: text.font_family.clone(),
            families,
            focus: font_family_focus,
            is_modal,
            store,
            dispatcher,
        })
        .child(FontSizeField {
            id: text.id,
            font_size: text.font_size,
            focus: font_size_focus,
            store,
            dispatcher,
        })
        .child(TextColorField {
            id: text.id,
            color: text.color,
            focus: text_color_focus,
            is_modal,
            store,
            dispatcher,
        })
}

fn shadow_choice(
    selected: Option<SelectedFormat>,
    focuses: FormatFocuses,
    send: impl Fn(TextSelectedEvent) + Copy + 'static,
) -> Rect {
    let is_on = selected.is_some_and(|selected| selected.shadow.is_on());
    rect().horizontal().child(choice(
        SHADOW,
        (AccessibilityRole::CheckBox, focuses.shadow),
        selected.map(|_| is_on),
        move || send(TextSelectedEvent::ShadowChanged(!is_on)),
    ))
}

fn spacing_rows(
    selected: Option<SelectedFormat>,
    focuses: FormatFocuses,
    (store, dispatcher): (State<Store>, State<Dispatcher>),
) -> Rect {
    rect()
        .spacing(10.)
        .child(SpacingField {
            name: LETTER_SPACING,
            kind: SpacingKind::LetterSpacing,
            selected: selected.map(|selected| {
                (
                    selected.id,
                    SpacingValue::LetterSpacing(selected.letter_spacing),
                )
            }),
            focus: focuses.letter_spacing,
            store,
            dispatcher,
        })
        .child(SpacingField {
            name: LINE_HEIGHT,
            kind: SpacingKind::LineHeight,
            selected: selected
                .map(|selected| (selected.id, SpacingValue::LineHeight(selected.line_height))),
            focus: focuses.line_height,
            store,
            dispatcher,
        })
}

fn align_row(
    selected: Option<SelectedFormat>,
    focuses: FormatFocuses,
    send: impl Fn(TextSelectedEvent) + Copy + 'static,
) -> Rect {
    let aligns = [
        ("左", CoreAlign::Left),
        ("中央", CoreAlign::Center),
        ("右", CoreAlign::Right),
        ("両端揃え", CoreAlign::Justify),
    ];
    rect()
        .horizontal()
        .spacing(6.)
        .children(
            aligns
                .into_iter()
                .zip(focuses.aligns)
                .map(|((name, align), focus)| {
                    choice(
                        name,
                        (AccessibilityRole::RadioButton, focus),
                        selected.map(|selected| selected.align == align),
                        move || send(TextSelectedEvent::AlignChanged(align)),
                    )
                    .into_element()
                }),
        )
}

pub(crate) fn choice(
    name: &'static str,
    (role, focus): (AccessibilityRole, AccessibilityId),
    state: Option<bool>,
    on_press: impl Fn() + 'static,
) -> Rect {
    let is_enabled = state.is_some();
    let is_chosen = state == Some(true);
    let (background, color) = match (is_enabled, is_chosen) {
        (false, _) => (IDLE_COLOR, DISABLED_TEXT_COLOR),
        (true, true) => (SELECTED_COLOR, (255, 255, 255)),
        (true, false) => (IDLE_COLOR, (0, 0, 0)),
    };
    rect()
        .a11y_id(focus)
        .a11y_role(role)
        .a11y_alt(name)
        .a11y_enabled(is_enabled)
        .a11y_focusable(is_enabled)
        .a11y_builder(move |node| node.set_toggled(is_chosen.into()))
        .padding((6., 10.))
        .corner_radius(4.)
        .background(background)
        .color(color)
        .border(
            Border::new()
                .fill(if focus.is_focused() {
                    SELECTED_COLOR
                } else {
                    (190, 190, 190)
                })
                .width(1.)
                .alignment(BorderAlignment::Inner),
        )
        .maybe(is_enabled, |el| {
            el.on_press(move |_| {
                focus.request_focus();
                on_press();
            })
        })
        .child(label().text(name))
}
