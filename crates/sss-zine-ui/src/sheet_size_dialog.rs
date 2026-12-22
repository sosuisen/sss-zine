use std::{cell::Cell, rc::Rc};

use color_picker::is_field_key;
use freya::{i18n::t, prelude::*};
use sss_zine_core::Event as ModelEvent;
use sss_zine_dispatcher::{Dispatcher, Store};
use sss_zine_document::{
    RgbColor, SHEET_SIZE_PRESETS, SheetSize, SheetSizePreset, SheetSizePresetKind,
};

use crate::{
    FileDialogs, PressedInside, backdrop,
    background::{background_picker, choose_background},
    color_code::{
        color_code_field, color_code_name, invalid_color_code_text, parse_code, use_apply_on_blur,
    },
    dialog_frame, dismiss_button, is_dialog_escape,
    language::without_isolation,
    message, overlay,
    rgb::{color_of, rgb_of},
    send,
    theme::colors,
    use_open_menu,
};

const PRESET_MENU_WIDTH: f32 = 240.;
const PRESET_ROW_HEIGHT: f32 = 32.;

#[derive(PartialEq)]
pub(crate) struct SheetSizeDialog {
    pub(crate) store: State<Store>,
    pub(crate) dispatcher: State<Dispatcher>,
    pub(crate) dialogs: State<FileDialogs>,
    pub(crate) shown: State<bool>,
    pub(crate) sheets: State<u64>,
}

impl Component for SheetSizeDialog {
    fn render(&self) -> impl IntoElement {
        let store = self.store;
        let dispatcher = self.dispatcher;
        let dialogs = self.dialogs;
        let mut shown = self.shown;
        let mut sheets = self.sheets;
        let model = store.peek();
        let first = model.model().last_sheet_size();
        let last_background = color_of(model.model().last_background());
        drop(model);
        let width = use_state(move || first.width().to_string());
        let height = use_state(move || first.height().to_string());
        let mut background = use_state(move || last_background);
        let mut code = use_state(move || rgb_of(last_background).to_hex());
        let parsed_code = RgbColor::parse(&code.read());
        let apply_code = move || {
            let (mut code, mut background) = (code, background);
            if let Ok(color) = parse_code(code) {
                code.set(color.to_hex());
                background.set(color_of(color));
            }
        };
        let apply_typed = move |color| {
            let mut background = background;
            background.set(color_of(color));
        };
        let code_focus = use_a11y();
        use_apply_on_blur([code_focus], apply_code);
        let width_focus = use_a11y();
        let height_focus = use_a11y();
        let was_confirming = store.read().model().confirming_leave().is_some();

        let size = SheetSize::parse(&width.read(), &height.read());

        let on_confirm = move |_| {
            let Ok(size) = SheetSize::parse(&width.read(), &height.read()) else {
                return;
            };
            if parse_code(code).is_err() {
                return;
            }
            if !*shown.peek() {
                return;
            }
            shown.set(false);
            *sheets.write() += 1;
            apply_code();
            create_sheet(store, dispatcher, dialogs, size, *background.read());
        };

        let is_asking = store.read().model().confirming_leave().is_some();
        let code_name = color_code_name();
        let mut dialog = dialog_frame()
            .child(label().font_size(20.).text(t!("sheet-size")))
            .child(preset_menu(size.ok(), (width, height), |_| {}))
            .children(
                [
                    (Side::Width, width, width_focus),
                    (Side::Height, height, height_focus),
                ]
                .map(|(side, value, focus)| {
                    side_field(side, side_input(value).a11y_id(focus)).into_element()
                }),
            )
            .child(background_row(
                *background.read(),
                is_asking,
                move |color| {
                    background.set(color);
                    code.set(rgb_of(color).to_hex());
                },
                color_code_field(code_name, code, code_focus, shown, apply_typed, apply_code),
            ));
        if parsed_code.is_err() {
            dialog = dialog.child(message(invalid_color_code_text()));
        }
        if size.is_err() {
            dialog = dialog.child(message(invalid_size_text()));
        }
        let dialog = dialog
            .child(
                Button::new()
                    .filled()
                    .enabled(size.is_ok() && parsed_code.is_ok())
                    .on_press(on_confirm)
                    .child(t!("create")),
            )
            .child(
                dismiss_button()
                    .on_press(move |_| shown.set(false))
                    .child(t!("cancel")),
            );
        let frame = if store.read().model().sheet().is_some() {
            overlay(dialog)
        } else {
            backdrop(dialog)
        };
        frame.on_global_key_down(move |event: Event<KeyboardEventData>| {
            let fields = [code_focus, width_focus, height_focus];
            if is_dialog_escape(&event, store, was_confirming, &fields) && *shown.peek() {
                shown.set(false);
            }
        })
    }
}

fn create_sheet(
    store: State<Store>,
    dispatcher: State<Dispatcher>,
    dialogs: State<FileDialogs>,
    size: SheetSize,
    background: Color,
) {
    let event = if store.peek().model().sheet().is_some() {
        ModelEvent::NewSheetSizeChosen(size)
    } else {
        ModelEvent::SheetSizeChosen(size)
    };
    send(store, dispatcher, dialogs, event);
    choose_background(store, dispatcher, dialogs, background);
}

pub(crate) fn background_row(
    value: Color,
    is_asking: bool,
    on_change: impl FnMut(Color) + 'static,
    code: Rect,
) -> Rect {
    rect()
        .horizontal()
        .cross_align(Alignment::Center)
        .spacing(8.)
        .child(label().text(t!("background-color")))
        .child(background_picker(value, is_asking, on_change))
        .child(code)
}

pub(crate) fn invalid_size_text() -> String {
    without_isolation(t!("invalid-size", max: SheetSize::MAX_SIDE.to_string()))
}

pub(crate) fn preset_menu(
    size: Option<SheetSize>,
    (width, height): (State<String>, State<String>),
    on_choose: impl Fn(SheetSize) + Clone + 'static,
) -> impl IntoElement {
    let focus = use_a11y();
    let button_focus = use_focus(focus);
    let row_ids: [AccessibilityId; SHEET_SIZE_PRESETS.len()] = std::array::from_fn(|_| use_a11y());
    let row_focus = row_ids.map(use_focus);
    let open = use_state(|| false);
    let in_group = use_memo(move || {
        focus.is_focused()
            || Platform::get()
                .current_window()
                .focused_accessibility_node
                .read()
                .member_of()
                == Some(focus)
    });
    let was_in_group = use_hook(|| Rc::new(Cell::new(false)));
    if was_in_group.replace(in_group()) && !in_group() {
        let mut open = open;
        open.set_if_modified(false);
    }
    let is_open = open() && in_group();
    use_open_menu(is_open);
    let inside = use_hook(PressedInside::default);
    let selected = size.and_then(SheetSizePreset::matching);
    let selected_text = selected.map_or_else(|| t!("no-preset"), preset_text);
    let rows = SHEET_SIZE_PRESETS
        .iter()
        .zip(row_ids)
        .zip(row_focus)
        .map(|((preset, id), row)| {
            let on_choose = on_choose.clone();
            let row = PresetRow {
                id,
                group: (focus, open),
                is_selected: selected == Some(preset),
                focus: row(),
            };
            row.element(preset, move || {
                let (mut width, mut height, mut open) = (width, height, open);
                width.set(preset.size().width().to_string());
                height.set(preset.size().height().to_string());
                on_choose(preset.size());
                open.set(false);
                focus.request_focus();
            })
        });
    rect()
        .child(preset_button(
            selected_text,
            (focus, button_focus(), in_group()),
            open,
            inside.clone(),
        ))
        .maybe(is_open, |el| el.child(preset_list(rows, inside)))
}

fn focus_border(focus: Focus) -> Border {
    let colors = colors();
    if focus == Focus::Keyboard {
        Border::new()
            .fill(colors.border_focus)
            .width(2.)
            .alignment(BorderAlignment::Inner)
    } else {
        Border::new()
            .fill(colors.border)
            .width(1.)
            .alignment(BorderAlignment::Inner)
    }
}

fn preset_button(
    text: String,
    (id, focus, in_group): (AccessibilityId, Focus, bool),
    mut open: State<bool>,
    inside: PressedInside,
) -> Rect {
    let colors = colors();
    rect()
        .a11y_id(id)
        .a11y_member_of(id)
        .a11y_focusable(true)
        .a11y_role(AccessibilityRole::ComboBox)
        .a11y_alt(text.clone())
        .width(Size::px(PRESET_MENU_WIDTH))
        .padding((8., 10.))
        .corner_radius(4.)
        .background(colors.surface_tertiary)
        .border(focus_border(focus))
        .on_press(move |event: Event<PressEventData>| {
            if in_group {
                open.toggle();
            } else {
                id.request_focus();
                open.set(true);
            }
            event.prevent_default();
            event.stop_propagation();
        })
        .on_mouse_down({
            let inside = inside.clone();
            move |_| inside.mark()
        })
        .on_global_pointer_down(move |_| {
            if !inside.take() {
                open.set_if_modified(false);
            }
        })
        .child(label().max_lines(1).text(text))
}

fn preset_list(rows: impl Iterator<Item = Element>, inside: PressedInside) -> Rect {
    let colors = colors();
    rect().width(Size::px(0.)).height(Size::px(0.)).child(
        rect()
            .a11y_role(AccessibilityRole::ListBox)
            .layer(Layer::Overlay)
            .on_mouse_down(move |_| inside.mark())
            .width(Size::px(PRESET_MENU_WIDTH))
            .border(
                Border::new()
                    .fill(colors.border)
                    .width(1.)
                    .alignment(BorderAlignment::Outer),
            )
            .background(colors.surface_tertiary)
            .color(colors.text_primary)
            .children(rows),
    )
}

struct PresetRow {
    id: AccessibilityId,
    group: (AccessibilityId, State<bool>),
    is_selected: bool,
    focus: Focus,
}

impl PresetRow {
    fn element(self, preset: &SheetSizePreset, choose: impl Fn() + 'static) -> Element {
        let text = preset_text(preset);
        let (group, mut open) = self.group;
        let choose = Rc::new(choose);
        rect()
            .a11y_id(self.id)
            .a11y_member_of(group)
            .a11y_focusable(true)
            .a11y_role(AccessibilityRole::ListBoxOption)
            .a11y_alt(text.clone())
            .width(Size::fill())
            .height(Size::px(PRESET_ROW_HEIGHT))
            .padding((0., 10.))
            .main_align(Alignment::Center)
            .maybe(self.is_selected, |el| {
                el.background(colors().surface_primary)
            })
            .maybe(self.focus == Focus::Keyboard, |el| {
                el.border(focus_border(self.focus))
            })
            .on_press({
                let choose = choose.clone();
                move |_| choose()
            })
            .on_key_down(move |event: Event<KeyboardEventData>| {
                if event.is_press_event() {
                    choose();
                } else if event.key == Key::Named(NamedKey::Tab) {
                    open.set(false);
                    group.request_focus();
                    event.stop_propagation();
                }
            })
            .child(label().max_lines(1).text(text))
            .into_element()
    }
}

fn preset_text(preset: &SheetSizePreset) -> String {
    let size = preset.size();
    format!(
        "{} - {}x{}",
        preset_name(preset.kind()),
        size.width(),
        size.height()
    )
}

fn preset_name(kind: SheetSizePresetKind) -> String {
    match kind {
        SheetSizePresetKind::A4 => t!("preset-a4"),
        SheetSizePresetKind::Postcard => t!("preset-postcard"),
        SheetSizePresetKind::ThreeToFour => t!("preset-three-to-four"),
        SheetSizePresetKind::Square => t!("preset-square"),
    }
}

pub(crate) fn side_input(mut value: State<String>) -> Input {
    let on_validate = |validator: InputValidator| {
        let is_digits = SheetSize::side_input(&validator.text()).is_some();
        validator.set_valid(is_digits);
    };
    let setter = WritableSetter::new(value, move |text: String| {
        let digits = SheetSize::side_input(&text)
            .expect("contract: the field refuses text that is not digits");
        value.set(digits);
    });

    Input::new(setter)
        .on_pre_key_down(is_field_key)
        .on_validate(on_validate)
        .width(Size::px(120.))
}

/// A side of the sheet, with the field of its length.
#[derive(Clone, Copy)]
pub(crate) enum Side {
    Width,
    Height,
}

impl Side {
    fn key(self) -> &'static str {
        match self {
            Self::Width => "width",
            Self::Height => "height",
        }
    }

    fn name(self) -> String {
        match self {
            Self::Width => t!("width"),
            Self::Height => t!("height"),
        }
    }
}

pub(crate) fn side_field(side: Side, input: Input) -> impl IntoElement {
    let name = side.name();
    rect()
        .key(side.key())
        .horizontal()
        .cross_align(Alignment::Center)
        .spacing(8.)
        .child(label().text(name))
        .child(input)
        .child(label().text("px"))
}
