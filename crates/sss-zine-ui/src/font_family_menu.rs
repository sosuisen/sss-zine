use std::cell::Cell;
use std::rc::Rc;

use freya::prelude::*;
use sss_zine_core::TextSelectedEvent;
use sss_zine_dispatcher::{Dispatcher, Store};

use crate::FontFamilies;

const FONT: &str = "フォント";
const DEFAULT_FONT: &str = "既定のフォント";
const MENU_WIDTH: f32 = 200.;
const LIST_WIDTH: f32 = 280.;
const ROW_HEIGHT: f32 = 32.;
const MAX_LIST_HEIGHT: f32 = 400.;
const CURRENT_ROW_COLOR: (u8, u8, u8) = (210, 230, 255);

#[derive(PartialEq)]
pub(crate) struct FontFamilyMenu {
    pub(crate) font_family: Option<String>,
    pub(crate) families: State<FontFamilies>,
    pub(crate) focus: AccessibilityId,
    pub(crate) store: State<Store>,
    pub(crate) dispatcher: State<Dispatcher>,
}

impl Component for FontFamilyMenu {
    fn render(&self) -> impl IntoElement {
        let is_open = use_focus(self.focus)().is_focused();
        let inside = use_hook(PressedInside::default);
        let menu = MenuState {
            focus: self.focus,
            store: self.store,
            dispatcher: self.dispatcher,
        };
        rect()
            .horizontal()
            .cross_align(Alignment::Center)
            .spacing(8.)
            .child(label().text(FONT))
            .child(
                rect()
                    .child(menu_button(
                        self.font_family.as_deref(),
                        self.focus,
                        inside.clone(),
                    ))
                    .maybe(is_open, |el| {
                        el.child(font_list(
                            self.families,
                            self.font_family.clone(),
                            menu,
                            inside,
                        ))
                    }),
            )
    }
}

#[derive(Clone, Copy, PartialEq)]
struct MenuState {
    focus: AccessibilityId,
    store: State<Store>,
    dispatcher: State<Dispatcher>,
}

impl MenuState {
    fn choose(mut self, family: Option<String>, is_current: bool) {
        if !is_current
            && let Some(mut text) = self
                .dispatcher
                .peek()
                .selected_text(&mut self.store.write())
        {
            text.dispatch(TextSelectedEvent::FontFamilyChanged(family));
        }
        self.focus.request_unfocus();
    }
}

#[derive(Clone, Default)]
struct PressedInside(Rc<Cell<bool>>);

impl PressedInside {
    fn mark(&self) {
        self.0.set(true);
    }

    fn take(&self) -> bool {
        self.0.replace(false)
    }
}

fn menu_button(family: Option<&str>, focus: AccessibilityId, inside: PressedInside) -> Rect {
    let shown = family.unwrap_or(DEFAULT_FONT).to_owned();
    rect()
        .a11y_id(focus)
        .a11y_focusable(true)
        .a11y_role(AccessibilityRole::ComboBox)
        .a11y_alt(shown.clone())
        .width(Size::px(MENU_WIDTH))
        .padding((6., 10.))
        .corner_radius(6.)
        .background((90, 90, 90))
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

fn font_list(
    families: State<FontFamilies>,
    current: Option<String>,
    menu: MenuState,
    inside: PressedInside,
) -> Rect {
    let length = families.read().names().len() + 1;
    let height = (length as f32 * ROW_HEIGHT).min(MAX_LIST_HEIGHT);
    rect().width(Size::px(0.)).height(Size::px(0.)).child(
        rect()
            .layer(Layer::Overlay)
            .on_mouse_down(move |_| inside.mark())
            .width(Size::px(LIST_WIDTH))
            .height(Size::px(height))
            .background((255, 255, 255))
            .color((0, 0, 0))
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
    let name = family.clone().unwrap_or_else(|| DEFAULT_FONT.to_owned());
    rect()
        .key(index)
        .width(Size::fill())
        .height(Size::px(ROW_HEIGHT))
        .padding((0., 10.))
        .main_align(Alignment::Center)
        .maybe(is_current, |el| el.background(CURRENT_ROW_COLOR))
        .on_press({
            let family = family.clone();
            move |_| menu.choose(family.clone(), is_current)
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
