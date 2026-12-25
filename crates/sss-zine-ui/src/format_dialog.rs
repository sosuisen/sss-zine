use color_picker::{ColorFocuses, Hoverable, let_go_after_a_mouse_press, pointed_button};
use freya::{i18n::t, prelude::*};
use sss_zine_core::{FloatingDialog, TextSelectedEvent};
use sss_zine_dispatcher::{Dispatcher, Store};
use sss_zine_document::{
    LetterSpacing, LineHeight, ObjectId, RgbColor, TextAlign as CoreAlign, TextObject, TextShadow,
    WritingMode,
};

use crate::{
    FontFamilies, PressedInside,
    floating_dialog::{DialogPlace, KeptPlace, floating_dialog},
    font_family_menu::FontFamilyMenu,
    font_size_field::FontSizeField,
    icon_button::{Icon, icon},
    object_options::ObjectOptions,
    shadow_fields::ShadowFields,
    spacing_fields::{SpacingField, SpacingKind, SpacingValue},
    text_color_field::TextColorField,
    text_target::TextTarget,
    theme::{colors, toggle_look},
};

const WIDTH: f32 = 264.;
const ICON_CHOICE_SIZE: f32 = 22.;
const ICON_SIZE: f32 = 14.;
const RESET_GAP: f32 = 12.;
const RESET_PADDING: (f32, f32) = (1., 6.);

#[derive(Clone, Copy, PartialEq)]
pub(crate) struct SelectedFormat {
    id: ObjectId,
    is_bold: bool,
    is_italic: bool,
    align: CoreAlign,
    is_vertical: bool,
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
            is_vertical: text.writing_mode() == WritingMode::VerticalRl,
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
    pub(crate) color_focuses: ColorFocuses,
    pub(crate) options: ObjectOptions,
    pub(crate) format_position: KeptPlace,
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
    aligns: [AccessibilityId; 5],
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
            aligns: [use_a11y(), use_a11y(), use_a11y(), use_a11y(), use_a11y()],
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
    pub(crate) position: KeptPlace,
}

impl FormatPlace {
    pub(crate) fn new(store: State<Store>, dispatcher: State<Dispatcher>) -> Self {
        Self {
            position: KeptPlace::use_new(FloatingDialog::Format, store, dispatcher),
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
    pub(crate) position: KeptPlace,
    pub(crate) focuses: FormatFocuses,
    pub(crate) fields: [AccessibilityId; 3],
}

impl Component for FormatDialog {
    fn render(&self) -> impl IntoElement {
        let options = self.options;
        let place = DialogPlace::use_place(self.position, WIDTH, options.first_place(WIDTH));
        let inside = use_hook(PressedInside::default);
        let fields = self.fields;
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
            reset_button(selected.is_some(), send),
        );

        floating_dialog(
            t!("text-format"),
            place,
            options,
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
    ((text, text_color), spacing, shadow_fields): ((Rect, TextColorField), Rect, ShadowFields),
) -> Rect {
    let is_bold = selected.is_some_and(|selected| selected.is_bold);
    let is_italic = selected.is_some_and(|selected| selected.is_italic);
    rect()
        .padding(8.)
        .spacing(6.)
        .font_size(crate::size_field::SMALL_FONT_SIZE)
        .child(text)
        .child(
            rect()
                .horizontal()
                .cross_align(Alignment::Center)
                .spacing(4.)
                .child(icon_choice(
                    (Icon::Bold, t!("bold"), t!("bold")),
                    (AccessibilityRole::CheckBox, focuses.bold),
                    selected.map(|_| is_bold),
                    move || send(TextSelectedEvent::BoldChanged(!is_bold)),
                ))
                .child(icon_choice(
                    (Icon::Italic, t!("italic"), t!("italic")),
                    (AccessibilityRole::CheckBox, focuses.italic),
                    selected.map(|_| is_italic),
                    move || send(TextSelectedEvent::ItalicChanged(!is_italic)),
                ))
                .child(rect().width(Size::px(8.)))
                .child(text_color),
        )
        .child(align_row(selected, focuses, send))
        .child(spacing)
        .child(
            rect()
                .horizontal()
                .spacing(10.)
                .child(shadow_choice(selected, focuses, send))
                .child(shadow_fields),
        )
}

fn text_rows(
    text: &SelectedText,
    families: State<FontFamilies>,
    ([font_size_focus, font_family_focus, text_color_focus], is_modal): (
        [AccessibilityId; 3],
        bool,
    ),
    (store, dispatcher): (State<Store>, State<Dispatcher>),
    reset: Button,
) -> (Rect, TextColorField) {
    let size = rect()
        .horizontal()
        .cross_align(Alignment::Center)
        .spacing(RESET_GAP)
        .child(FontSizeField {
            id: text.id,
            font_size: text.font_size,
            focus: font_size_focus,
            is_modal,
            store,
            dispatcher,
        })
        .child(reset);
    let rows = rect()
        .spacing(6.)
        .child(FontFamilyMenu {
            id: text.id,
            font_family: text.font_family.clone(),
            families,
            focus: font_family_focus,
            is_modal,
            store,
            dispatcher,
        })
        .child(size);
    let color = TextColorField {
        id: text.id,
        color: text.color,
        focus: text_color_focus,
        is_modal,
        store,
        dispatcher,
    };
    (rows, color)
}

fn reset_button(is_enabled: bool, send: impl Fn(TextSelectedEvent) + 'static) -> Button {
    let (vertical, side) = RESET_PADDING;
    pointed_button()
        .theme_layout(
            ButtonLayoutThemePartial::default().padding(Gaps::new(vertical, side, vertical, side)),
        )
        .enabled(is_enabled)
        .focusable(false)
        .on_press(move |event| {
            let_go_after_a_mouse_press(&event);
            send(TextSelectedEvent::FormatReset);
        })
        .child(t!("reset-format"))
}

fn shadow_choice(
    selected: Option<SelectedFormat>,
    focuses: FormatFocuses,
    send: impl Fn(TextSelectedEvent) + Copy + 'static,
) -> Rect {
    let is_on = selected.is_some_and(|selected| selected.shadow.is_on());
    rect().horizontal().child(icon_choice(
        (Icon::Shadow, t!("shadow"), t!("shadow")),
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
        .spacing(6.)
        .child(SpacingField {
            name: t!("letter-spacing"),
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
            name: t!("line-height"),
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
    let is_vertical = selected.is_some_and(|selected| selected.is_vertical);
    let [start, middle, end, justify, justify_all] = if is_vertical {
        [
            (Icon::AlignTop, t!("align-top"), t!("align-top-tip")),
            (
                Icon::AlignMiddle,
                t!("align-middle"),
                t!("align-middle-tip"),
            ),
            (
                Icon::AlignBottom,
                t!("align-bottom"),
                t!("align-bottom-tip"),
            ),
            (
                Icon::AlignJustifyVertical,
                t!("align-justify"),
                t!("align-justify-tip"),
            ),
            (
                Icon::AlignJustifyAllVertical,
                t!("align-justify-all"),
                t!("align-justify-all-tip"),
            ),
        ]
    } else {
        [
            (Icon::AlignLeft, t!("align-left"), t!("align-left-tip")),
            (
                Icon::AlignCenter,
                t!("align-center"),
                t!("align-center-tip"),
            ),
            (Icon::AlignRight, t!("align-right"), t!("align-right-tip")),
            (
                Icon::AlignJustify,
                t!("align-justify"),
                t!("align-justify-tip"),
            ),
            (
                Icon::AlignJustifyAll,
                t!("align-justify-all"),
                t!("align-justify-all-tip"),
            ),
        ]
    };
    let aligns = [
        (start, CoreAlign::Left),
        (middle, CoreAlign::Center),
        (end, CoreAlign::Right),
        (justify, CoreAlign::Justify),
        (justify_all, CoreAlign::JustifyAll),
    ];
    rect()
        .horizontal()
        .spacing(4.)
        .children(
            aligns
                .into_iter()
                .zip(focuses.aligns)
                .map(|((shown, align), focus)| {
                    icon_choice(
                        shown,
                        (AccessibilityRole::RadioButton, focus),
                        selected.map(|selected| selected.align == align),
                        move || send(TextSelectedEvent::AlignChanged(align)),
                    )
                    .into_element()
                }),
        )
}

fn choice_colors(state: Option<bool>) -> (Color, Color) {
    let colors = colors();
    match state {
        None => (colors.surface_tertiary, colors.text_placeholder),
        Some(true) => (colors.active, colors.text_inverse),
        Some(false) => (colors.surface_tertiary, colors.text_primary),
    }
}

fn choice_border(focus: AccessibilityId) -> Border {
    let colors = colors();
    Border::new()
        .fill(if focus.is_focused() {
            colors.border_focus
        } else {
            colors.border
        })
        .width(1.)
        .alignment(BorderAlignment::Inner)
}

fn icon_choice(
    (shown, name, tip): (Icon, String, String),
    (role, focus): (AccessibilityRole, AccessibilityId),
    state: Option<bool>,
    on_press: impl Fn() + 'static,
) -> TooltipContainer {
    let is_enabled = state.is_some();
    let is_chosen = state == Some(true);
    let (background, color) = choice_colors(state);
    let control = Hoverable::button(
        rect()
            .a11y_id(focus)
            .a11y_role(role)
            .a11y_alt(name)
            .a11y_enabled(is_enabled)
            .a11y_focusable(is_enabled)
            .a11y_builder(move |node| node.set_toggled(is_chosen.into()))
            .width(Size::px(ICON_CHOICE_SIZE))
            .height(Size::px(ICON_CHOICE_SIZE))
            .center()
            .corner_radius(4.)
            .background(background)
            .border(choice_border(focus))
            .maybe(is_enabled, |el| {
                el.on_press(move |_| {
                    focus.request_focus();
                    on_press();
                })
            })
            .child(icon(shown, ICON_SIZE).color(color)),
    )
    .look(toggle_look(is_chosen))
    .enabled(is_enabled);
    TooltipContainer::new(Tooltip::new_text(tip)).child(control)
}

pub(crate) fn choice(
    name: impl Into<String>,
    (role, focus): (AccessibilityRole, AccessibilityId),
    state: Option<bool>,
    on_press: impl Fn() + 'static,
) -> Hoverable {
    let name: String = name.into();
    let is_enabled = state.is_some();
    let is_chosen = state == Some(true);
    let (background, color) = choice_colors(state);
    Hoverable::button(
        rect()
            .a11y_id(focus)
            .a11y_role(role)
            .a11y_alt(name.clone())
            .a11y_enabled(is_enabled)
            .a11y_focusable(is_enabled)
            .a11y_builder(move |node| node.set_toggled(is_chosen.into()))
            .padding((6., 10.))
            .corner_radius(4.)
            .background(background)
            .color(color)
            .border(choice_border(focus))
            .maybe(is_enabled, |el| {
                el.on_press(move |_| {
                    focus.request_focus();
                    on_press();
                })
            })
            .child(label().text(name)),
    )
    .look(toggle_look(is_chosen))
    .enabled(is_enabled)
}
