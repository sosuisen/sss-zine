use freya::{i18n::t, prelude::*};
use sss_zine_core::TextSelectedEvent;
use sss_zine_dispatcher::{Dispatcher, Store};
use sss_zine_document::ObjectId;

use crate::{
    FontFamilies, PressedInside, sample_width::line_sample_space, text_target::TextTarget,
    theme::colors, use_open_menu,
};

const MENU_WIDTH: f32 = 160.;
const MENU_PADDING: f32 = 1.;
const LIST_WIDTH: f32 = 280.;
pub(crate) const ROW_HEIGHT: f32 = 32.;
const MAX_LIST_HEIGHT: f32 = 400.;
const WINDOW_EDGE_GAP: f32 = 4.;
const LIST_ABOVE_GAP: f32 = 2.;

#[derive(PartialEq)]
pub(crate) struct FontFamilyMenu {
    pub(crate) id: ObjectId,
    pub(crate) font_family: Option<String>,
    pub(crate) families: State<FontFamilies>,
    pub(crate) focus: AccessibilityId,
    pub(crate) is_modal: bool,
    pub(crate) store: State<Store>,
    pub(crate) dispatcher: State<Dispatcher>,
}

impl Component for FontFamilyMenu {
    fn render(&self) -> impl IntoElement {
        let (focus, is_modal) = (self.focus, self.is_modal);
        let is_focused = use_focus(focus)().is_focused();
        use_side_effect_with_deps(&(is_modal, is_focused), move |&(is_modal, is_focused)| {
            if is_modal && is_focused {
                focus.request_unfocus();
            }
        });
        let is_open = is_focused && !is_modal;
        use_open_menu(is_open);
        let inside = use_hook(PressedInside::default);
        let list_offset = use_state(|| (0., 0.));
        let mut button_span = use_state(|| None::<(f32, f32)>);
        let line = use_state(|| 0.);
        let window_height = Platform::get().current_window().root_size.read().height;
        let menu = MenuState {
            focus: self.focus,
            target: TextTarget {
                id: self.id,
                store: self.store,
                dispatcher: self.dispatcher,
            },
        };
        rect()
            .horizontal()
            .cross_align(Alignment::Center)
            .spacing(8.)
            .child(label().text(t!("font")))
            .child(
                rect()
                    .on_sized(move |event: Event<SizedEventData>| {
                        button_span.set_if_modified(Some((event.area.min_y(), event.area.max_y())));
                    })
                    .child(line_sample_space(line))
                    .child(menu_button(
                        self.font_family.as_deref(),
                        (self.focus, *line.read()),
                        inside.clone(),
                    ))
                    .maybe(is_open, |el| {
                        el.child(font_list(
                            self.families,
                            self.font_family.clone(),
                            menu,
                            inside,
                            list_offset,
                            ListRoom {
                                button_span: *button_span.read(),
                                window_height,
                            },
                        ))
                    }),
            )
    }
}

#[derive(Clone, Copy)]
struct MenuState {
    focus: AccessibilityId,
    target: TextTarget,
}

impl MenuState {
    fn choose(self, family: Option<String>) {
        self.target
            .send(TextSelectedEvent::FontFamilyChanged(family));
        self.focus.request_unfocus();
    }
}

fn menu_button(
    family: Option<&str>,
    (focus, line): (AccessibilityId, f32),
    inside: PressedInside,
) -> Rect {
    let shown = family.map_or_else(|| t!("default-font"), str::to_owned);
    let colors = colors();
    rect()
        .a11y_id(focus)
        .a11y_focusable(true)
        .a11y_role(AccessibilityRole::ComboBox)
        .a11y_alt(shown.clone())
        .width(Size::px(MENU_WIDTH))
        .padding((MENU_PADDING, 10.))
        .height(Size::px(line + 2. * MENU_PADDING))
        .main_align(Alignment::Center)
        .corner_radius(4.)
        .background(colors.surface_tertiary)
        .border(
            Border::new()
                .fill(colors.border)
                .width(1.)
                .alignment(BorderAlignment::Inner),
        )
        .on_press(move |event: Event<PressEventData>| {
            toggle(focus);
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
        .child(
            label()
                .max_lines(1)
                .text_overflow(TextOverflow::Ellipsis)
                .text(shown),
        )
}

fn toggle(focus: AccessibilityId) {
    if focus.is_focused() {
        focus.request_unfocus();
    } else {
        focus.request_focus();
    }
}

#[derive(Clone, Copy)]
pub(crate) struct ListRoom {
    pub(crate) button_span: Option<(f32, f32)>,
    pub(crate) window_height: f32,
}

impl ListRoom {
    pub(crate) fn place(self, wanted: f32) -> (f32, f32) {
        let Some((top, bottom)) = self.button_span else {
            return (wanted, 0.);
        };
        let below = self.window_height - bottom - WINDOW_EDGE_GAP;
        let above = top - WINDOW_EDGE_GAP;
        if below >= wanted || below >= above {
            (wanted.min(below).max(ROW_HEIGHT), 0.)
        } else {
            let height = wanted.min(above).max(ROW_HEIGHT);
            (height, -(height + bottom - top + LIST_ABOVE_GAP))
        }
    }
}

fn font_list(
    families: State<FontFamilies>,
    current: Option<String>,
    menu: MenuState,
    inside: PressedInside,
    mut offset: State<(f32, f32)>,
    room: ListRoom,
) -> Rect {
    let length = families.read().names().len() + 1;
    let (height, shift) = room.place((length as f32 * ROW_HEIGHT).min(MAX_LIST_HEIGHT));
    let (offset_x, offset_y) = *offset.read();
    let display_scale = Platform::get().current_window().scale_factor;
    let colors = colors();
    let anchor = rect()
        .width(Size::px(0.))
        .height(Size::px(0.))
        .offset_x(offset_x)
        .offset_y(offset_y + shift)
        .on_sized(move |event: Event<SizedEventData>| {
            let scale = *display_scale.peek() as f32;
            let to_whole_pixel = |value: f32| (value * scale).ceil() / scale - value;
            offset.set_if_modified((
                to_whole_pixel(event.area.min_x()),
                to_whole_pixel(event.area.min_y()),
            ));
        });
    anchor.child(
        rect()
            .a11y_role(AccessibilityRole::ListBox)
            .layer(Layer::Overlay)
            .on_mouse_down(move |_| inside.mark())
            .width(Size::px(LIST_WIDTH))
            .height(Size::px(height))
            .border(
                Border::new()
                    .fill(colors.border)
                    .width(1.)
                    .alignment(BorderAlignment::Outer),
            )
            .background(colors.surface_tertiary)
            .color(colors.text_primary)
            .child(
                VirtualScrollView::new_with_data((families, current), move |item, data| {
                    let (families, current) = data;
                    let family = item
                        .index
                        .checked_sub(1)
                        .map(|index| families.read().names()[index].clone());
                    let is_current = family == *current;
                    font_row(item.index, family, is_current, menu)
                })
                .length(length)
                .item_size(ROW_HEIGHT),
            ),
    )
}

fn font_row(index: usize, family: Option<String>, is_current: bool, menu: MenuState) -> Element {
    let name = family.clone().unwrap_or_else(|| t!("default-font"));
    rect()
        .key(index)
        .width(Size::fill())
        .height(Size::px(ROW_HEIGHT))
        .padding((0., 10.))
        .main_align(Alignment::Center)
        .maybe(is_current, |el| el.background(colors().surface_primary))
        .on_press({
            let family = family.clone();
            move |_| menu.choose(family.clone())
        })
        .child(
            label()
                .a11y_role(AccessibilityRole::ListBoxOption)
                .max_lines(1)
                .text_overflow(TextOverflow::Ellipsis)
                .map(family, |el, family| el.font_family(family))
                .text(name),
        )
        .into_element()
}
