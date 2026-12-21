use freya::{i18n::t, prelude::*};
use sss_zine_core::SelectedEvent;
use sss_zine_dispatcher::{Dispatcher, Store};
use sss_zine_document::BlendMode;

use crate::{
    PressedInside,
    font_family_menu::{ListRoom, ROW_HEIGHT},
    sample_width::{hidden_label, line_sample_space, widest_sample_space},
    theme::colors,
    use_open_menu,
};

const SIDE_PADDING: f32 = 10.;
const MENU_PADDING: f32 = 4.;
const ENABLED_BACKGROUND: (u8, u8, u8) = (90, 90, 90);
const DISABLED_BACKGROUND: (u8, u8, u8) = (70, 70, 70);
const DISABLED_COLOR: (u8, u8, u8) = (130, 130, 130);

pub(crate) fn blend_name(blend: BlendMode) -> String {
    match blend {
        BlendMode::Normal => t!("blend-normal"),
        BlendMode::Multiply => t!("blend-multiply"),
        BlendMode::Screen => t!("blend-screen"),
    }
}

#[derive(PartialEq)]
pub(crate) struct BlendMenu {
    pub(crate) selected: Option<BlendMode>,
    pub(crate) focus: AccessibilityId,
    pub(crate) store: State<Store>,
    pub(crate) dispatcher: State<Dispatcher>,
}

impl Component for BlendMenu {
    fn render(&self) -> impl IntoElement {
        let (focus, selected) = (self.focus, self.selected);
        let is_focused = use_focus(focus)().is_focused();
        use_open_menu(is_focused);
        let inside = use_hook(PressedInside::default);
        let mut button_span = use_state(|| None::<(f32, f32)>);
        let width = use_state(|| 0.);
        let line = use_state(|| 0.);
        let names = BlendMode::ALL.map(|blend| hidden_label(blend_name(blend)).into_element());
        let window_height = Platform::get().current_window().root_size.read().height;
        let chooser = Chooser {
            focus,
            store: self.store,
            dispatcher: self.dispatcher,
        };
        rect()
            .on_sized(move |event: Event<SizedEventData>| {
                button_span.set_if_modified(Some((event.area.min_y(), event.area.max_y())));
            })
            .child(widest_sample_space(width, SIDE_PADDING, names))
            .child(line_sample_space(line))
            .child(menu_button(
                selected,
                (focus, (*width.read(), *line.read())),
                inside.clone(),
            ))
            .maybe(is_focused, |el| {
                el.maybe_child(selected.map(|current| {
                    blend_list(
                        (current, *width.read()),
                        chooser,
                        inside,
                        ListRoom {
                            button_span: *button_span.read(),
                            window_height,
                        },
                    )
                }))
            })
    }
}

#[derive(Clone, Copy)]
struct Chooser {
    focus: AccessibilityId,
    store: State<Store>,
    dispatcher: State<Dispatcher>,
}

impl Chooser {
    fn choose(mut self, blend: BlendMode) {
        if let Some(mut selected) = self.dispatcher.peek().selected(&mut self.store.write()) {
            selected.dispatch(SelectedEvent::BlendChanged(blend));
        }
        self.focus.request_unfocus();
    }
}

fn menu_button(
    selected: Option<BlendMode>,
    (focus, (width, line)): (AccessibilityId, (f32, f32)),
    inside: PressedInside,
) -> Rect {
    let shown = selected.map(blend_name).unwrap_or_default();
    let is_enabled = selected.is_some();
    rect()
        .a11y_id(focus)
        .a11y_focusable(is_enabled)
        .a11y_enabled(is_enabled)
        .a11y_role(AccessibilityRole::ComboBox)
        .a11y_alt(shown.clone())
        .width(Size::px(width))
        .padding((MENU_PADDING, SIDE_PADDING))
        .height(Size::px(line + 2. * MENU_PADDING))
        .main_align(Alignment::Center)
        .background(if is_enabled {
            ENABLED_BACKGROUND
        } else {
            DISABLED_BACKGROUND
        })
        .color(if is_enabled {
            (255, 255, 255)
        } else {
            DISABLED_COLOR
        })
        .on_press(move |event: Event<PressEventData>| {
            if is_enabled {
                toggle(focus);
            }
            event.prevent_default();
            event.stop_propagation();
        })
        .on_key_down(move |event: Event<KeyboardEventData>| {
            if event.is_press_event() {
                toggle(focus);
            } else if event.key == Key::Named(NamedKey::Escape) {
                focus.request_unfocus();
            }
        })
        .on_mouse_down({
            let inside = inside.clone();
            move |_| inside.mark()
        })
        .on_global_pointer_down(move |_| {
            if !inside.take() {
                focus.request_unfocus();
            }
        })
        .child(label().max_lines(1).text(shown))
}

fn toggle(focus: AccessibilityId) {
    if focus.is_focused() {
        focus.request_unfocus();
    } else {
        focus.request_focus();
    }
}

fn blend_list(
    (current, width): (BlendMode, f32),
    chooser: Chooser,
    inside: PressedInside,
    room: ListRoom,
) -> Rect {
    let (height, shift) = room.place(BlendMode::ALL.len() as f32 * ROW_HEIGHT);
    let colors = colors();
    rect()
        .width(Size::px(0.))
        .height(Size::px(0.))
        .offset_y(shift)
        .child(
            rect()
                .a11y_role(AccessibilityRole::ListBox)
                .layer(Layer::Overlay)
                .on_mouse_down(move |_| inside.mark())
                .width(Size::px(width))
                .height(Size::px(height))
                .border(
                    Border::new()
                        .fill(colors.border)
                        .width(1.)
                        .alignment(BorderAlignment::Outer),
                )
                .background(colors.surface_tertiary)
                .color(colors.text_primary)
                .children(BlendMode::ALL.map(|blend| blend_row(blend, blend == current, chooser))),
        )
}

fn blend_row(blend: BlendMode, is_current: bool, chooser: Chooser) -> Element {
    rect()
        .width(Size::fill())
        .height(Size::px(ROW_HEIGHT))
        .padding((0., SIDE_PADDING))
        .main_align(Alignment::Center)
        .maybe(is_current, |el| el.background(colors().surface_primary))
        .on_press(move |_| chooser.choose(blend))
        .child(
            label()
                .a11y_role(AccessibilityRole::ListBoxOption)
                .max_lines(1)
                .text(blend_name(blend)),
        )
        .into_element()
}
