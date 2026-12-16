use freya::prelude::*;
use sss_zine_core::{
    LetterSpacing, LineHeight, ObjectId, RgbColor, TextAlign as CoreAlign, TextObject,
    TextSelectedEvent, TextShadow,
};
use sss_zine_dispatcher::{Dispatcher, Store};

use crate::{
    FontFamilies, PressedInside,
    font_family_menu::FontFamilyMenu,
    font_size_field::FontSizeField,
    icon_button::{Icon, icon},
    is_dialog_escape, location_of,
    object_options::ObjectOptions,
    shadow_fields::ShadowFields,
    spacing_fields::{LETTER_SPACING, LINE_HEIGHT, SpacingField, SpacingKind, SpacingValue},
    text_color_field::TextColorField,
    text_target::TextTarget,
};

const TITLE: &str = "文字の書式";
const CLOSE: &str = "閉じる";
const BOLD: &str = "太字";
const ITALIC: &str = "斜体";
const SHADOW: &str = "影";
const WIDTH: f32 = 320.;
const CLOSE_ICON_SIZE: f32 = 16.;
const LAYER: i16 = 1000;
const REACH: f32 = 40.;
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
    pub(crate) format_grab: State<Option<(f32, f32)>>,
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

fn window_size() -> (f32, f32) {
    let size = *Platform::get().current_window().root_size.peek();
    (size.width, size.height)
}

fn inside_window((left, top): (f32, f32), (width, height): (f32, f32)) -> (f32, f32) {
    (
        left.clamp(0., (width - WIDTH).max(0.)),
        top.clamp(0., (height - REACH).max(0.)),
    )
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
    pub(crate) grab: State<Option<(f32, f32)>>,
    pub(crate) focuses: FormatFocuses,
    pub(crate) fields: [AccessibilityId; 3],
    pub(crate) is_covered: bool,
}

impl Component for FormatDialog {
    fn render(&self) -> impl IntoElement {
        let (store, options) = (self.store, self.options);
        let (mut position, mut grab) = (self.position, self.grab);
        let window = *Platform::get().current_window().root_size.read();
        let place = position
            .read()
            .unwrap_or_else(|| options.first_place(WIDTH));
        let (left, top) = inside_window(place, (window.width, window.height));
        let inside = use_hook(PressedInside::default);
        let (is_covered, fields) = (self.is_covered, self.fields);
        let escape_fields = [
            fields[0],
            fields[1],
            fields[2],
            self.focuses.letter_spacing,
            self.focuses.line_height,
            self.focuses.shadow_fields[0],
            self.focuses.shadow_fields[1],
            self.focuses.shadow_fields[2],
            self.focuses.shadow_fields[3],
        ];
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

        rect()
            .a11y_role(AccessibilityRole::Dialog)
            .a11y_alt(TITLE)
            .position(Position::new_global().top(top).left(left))
            .layer(Layer::Relative(LAYER))
            .width(Size::px(WIDTH))
            .overflow(Overflow::Clip)
            .corner_radius(8.)
            .background((255, 255, 255))
            .color((0, 0, 0))
            .border(
                Border::new()
                    .fill((150, 150, 150))
                    .width(1.)
                    .alignment(BorderAlignment::Inner),
            )
            .on_global_pointer_move(move |event: Event<PointerEventData>| {
                if let Some(offset) = *grab.peek() {
                    let at = location_of(&event);
                    position.set(Some(inside_window(
                        (at.0 - offset.0, at.1 - offset.1),
                        window_size(),
                    )));
                }
            })
            .on_global_pointer_up(move |_| grab.set_if_modified(None))
            .on_mouse_down({
                let inside = inside.clone();
                move |_| inside.mark()
            })
            .on_global_pointer_down(move |_| {
                if !inside.take() {
                    focuses.release();
                }
            })
            .on_global_key_down(move |event: Event<KeyboardEventData>| {
                if is_dialog_escape(&event, store, is_covered, &escape_fields) {
                    options.close();
                }
            })
            .child(title_bar((left, top), grab, options))
            .child(body(
                selected,
                focuses,
                send,
                (text, spacing, shadow_fields),
            ))
    }
}

fn title_bar(
    (left, top): (f32, f32),
    mut grab: State<Option<(f32, f32)>>,
    options: ObjectOptions,
) -> Rect {
    rect()
        .width(Size::fill())
        .horizontal()
        .content(Content::Flex)
        .cross_align(Alignment::Center)
        .spacing(8.)
        .padding((4., 4., 4., 8.))
        .background((70, 70, 70))
        .color((255, 255, 255))
        .cursor(CursorIcon::Move)
        .on_pointer_down(move |event: Event<PointerEventData>| {
            if event.is_primary() {
                let at = location_of(&event);
                grab.set(Some((at.0 - left, at.1 - top)));
            }
        })
        .child(label().width(Size::flex(1.)).max_lines(1).text(TITLE))
        .child(CloseButton { options })
}

#[derive(PartialEq)]
struct CloseButton {
    options: ObjectOptions,
}

impl Component for CloseButton {
    fn render(&self) -> impl IntoElement {
        let mut is_hovered = use_state(|| false);
        let options = self.options;
        let background = if *is_hovered.read() {
            (110, 110, 110)
        } else {
            (70, 70, 70)
        };
        let button = rect()
            .a11y_role(AccessibilityRole::Button)
            .padding(4.)
            .corner_radius(4.)
            .background(background)
            .cursor(CursorIcon::Pointer)
            .on_pointer_over(move |_| is_hovered.set_if_modified(true))
            .on_pointer_out(move |_| is_hovered.set_if_modified(false))
            .on_pointer_down(|event: Event<PointerEventData>| event.stop_propagation())
            .on_press(move |event: Event<PressEventData>| {
                event.stop_propagation();
                options.close();
            })
            .child(
                icon(Icon::Close, CLOSE_ICON_SIZE)
                    .a11y_alt(CLOSE)
                    .a11y_builder(|node| node.set_value(CLOSE)),
            );
        TooltipContainer::new(Tooltip::new_text(CLOSE)).child(button)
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
