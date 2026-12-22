use std::{
    cell::{Cell, RefCell},
    rc::Rc,
};

use freya::prelude::*;

use crate::{PressedInside, theme::colors, use_open_menu};

#[derive(Clone, Copy, PartialEq)]
pub(crate) enum Release {
    KeepFocus,
    Unfocus,
}

#[derive(Clone, Copy, PartialEq)]
enum By {
    Key,
    Pointer,
}

#[derive(Clone, Copy)]
pub(crate) struct Scroll {
    pub(crate) controller: ScrollController,
    pub(crate) row_height: f32,
    pub(crate) viewport: f32,
}

#[derive(Clone)]
pub(crate) struct Dropdown {
    button: AccessibilityId,
    open: State<bool>,
    wanted: State<Option<AccessibilityId>>,
    held: State<bool>,
    rows: Rc<RefCell<Vec<AccessibilityId>>>,
    length: usize,
    release: Release,
    inside: PressedInside,
    scroll: Option<Scroll>,
    is_open: bool,
}

impl PartialEq for Dropdown {
    fn eq(&self, other: &Self) -> bool {
        self.button == other.button
            && self.length == other.length
            && self.is_open == other.is_open
            && Rc::ptr_eq(&self.rows, &other.rows)
    }
}

const FOCUS_TRIES: u8 = 3;

#[derive(Clone, Copy, PartialEq)]
pub(crate) struct FocusHandOff {
    wanted: State<Option<AccessibilityId>>,
    held: State<bool>,
}

impl FocusHandOff {
    pub(crate) fn provide() {
        let mut wanted = use_state(|| None::<AccessibilityId>);
        let held = use_state(|| false);
        let seen = use_hook(|| Rc::new(Cell::new((None::<AccessibilityId>, 0_u8))));
        use_side_effect(move || {
            let focused = *Platform::get()
                .current_window()
                .focused_accessibility_id
                .read();
            let Some(id) = wanted() else {
                seen.set((None, 0));
                return;
            };
            if held() {
                return;
            }
            let (last, tries) = seen.get();
            if id == focused || tries >= FOCUS_TRIES {
                seen.set((None, 0));
                wanted.set(None);
            } else if last != Some(focused) {
                seen.set((Some(focused), tries + 1));
                id.request_focus();
            }
        });
        use_provide_context(move || Self { wanted, held });
    }

    pub(crate) fn is_pending(self) -> bool {
        self.wanted.read().is_some()
    }
}

pub(crate) fn has_focus(button: AccessibilityId) -> bool {
    button.is_focused()
        || Platform::get()
            .current_window()
            .focused_accessibility_node
            .peek()
            .member_of()
            == Some(button)
}

fn focus_of(id: AccessibilityId) -> Focus {
    let window = Platform::get().current_window();
    let is_focused = *window.focused_accessibility_id.read() == id;
    let is_keyboard = *window.navigation_mode.read() == NavigationMode::Keyboard;
    match (is_focused, is_keyboard) {
        (true, true) => Focus::Keyboard,
        (true, false) => Focus::Pointer,
        (false, _) => Focus::Not,
    }
}

pub(crate) fn focus_ring() -> Border {
    Border::new()
        .fill(colors().border_focus)
        .width(2.)
        .alignment(BorderAlignment::Inner)
}

pub(crate) fn use_dropdown(
    button: AccessibilityId,
    length: usize,
    release: Release,
    is_blocked: bool,
) -> Dropdown {
    let mut open = use_state(|| false);
    let FocusHandOff { wanted, held } = use_consume::<FocusHandOff>();
    let rows = use_hook(|| Rc::new(RefCell::new(Vec::new())));
    {
        let mut rows = rows.borrow_mut();
        let missing = length.saturating_sub(rows.len());
        rows.extend((0..missing).map(|_| AccessibilityId::new_unique()));
    }
    let in_group = has_focus(button);
    let was_in_group = use_hook(|| Rc::new(Cell::new(false)));
    let is_handed_back = *wanted.peek() == Some(button);
    if was_in_group.replace(in_group || is_handed_back) && !in_group && !is_handed_back {
        open.set_if_modified(false);
    }
    use_side_effect_with_deps(&(is_blocked, in_group), |&(is_blocked, in_group)| {
        if is_blocked && in_group {
            let focused = *Platform::get()
                .current_window()
                .focused_accessibility_id
                .peek();
            focused.request_unfocus();
        }
    });
    let is_open = open() && (in_group || is_handed_back) && !is_blocked;
    use_open_menu(is_open);
    let inside = use_hook(PressedInside::default);
    Dropdown {
        button,
        open,
        wanted,
        held,
        rows,
        length,
        release,
        inside,
        scroll: None,
        is_open,
    }
}

impl Dropdown {
    pub(crate) fn is_open(&self) -> bool {
        self.is_open
    }

    pub(crate) fn scrolled(mut self, scroll: Scroll) -> Self {
        self.scroll = Some(scroll);
        self
    }

    fn close(&self, by: By) {
        let mut open = self.open;
        open.set_if_modified(false);
        if by == By::Key || self.release == Release::KeepFocus {
            self.focus(self.button);
        } else {
            self.unfocus();
        }
    }

    fn toggle(&self, by: By) {
        if !has_focus(self.button) {
            self.button.request_focus();
            let mut open = self.open;
            open.set(true);
        } else if *self.open.peek() {
            if self.release == Release::Unfocus {
                let mut open = self.open;
                open.set(false);
                self.unfocus();
            } else {
                self.close(by);
            }
        } else {
            let mut open = self.open;
            open.set(true);
        }
    }

    fn unfocus(&self) {
        let mut wanted = self.wanted;
        wanted.set_if_modified(None);
        self.button.request_unfocus();
    }

    fn focus(&self, id: AccessibilityId) {
        let mut wanted = self.wanted;
        wanted.set(Some(id));
    }

    fn move_to(&self, index: Option<usize>) {
        let Some(index) = index.filter(|index| *index < self.length) else {
            self.focus(self.button);
            return;
        };
        if let Some(Scroll {
            mut controller,
            row_height,
            viewport,
        }) = self.scroll
        {
            let top = index as f32 * row_height;
            let shown = -controller.position().y;
            if top < shown {
                controller.scroll_to_y(-top as i32);
            } else if top + row_height > shown + viewport {
                controller.scroll_to_y(-(top + row_height - viewport).ceil() as i32);
            }
        }
        self.focus(self.rows.borrow()[index]);
    }

    fn escape(&self) -> bool {
        if self.release == Release::Unfocus {
            let mut open = self.open;
            open.set_if_modified(false);
            self.unfocus();
            true
        } else {
            false
        }
    }

    pub(crate) fn button(&self, el: Rect, is_enabled: bool, border: Option<Border>) -> Rect {
        let focus = focus_of(self.button);
        let border = if focus == Focus::Keyboard {
            Some(focus_ring())
        } else {
            border
        };
        let (pressed, keyed, inside, outside) = (
            self.clone(),
            self.clone(),
            self.inside.clone(),
            self.clone(),
        );
        el.a11y_id(self.button)
            .a11y_focusable(is_enabled)
            .a11y_role(AccessibilityRole::ComboBox)
            .map(border, |el, border| el.border(border))
            .on_press(move |event: Event<PressEventData>| {
                if is_enabled {
                    pressed.toggle(By::Pointer);
                }
                event.prevent_default();
                event.stop_propagation();
            })
            .on_key_down(move |event: Event<KeyboardEventData>| {
                if !is_enabled {
                    return;
                }
                if event.is_press_event() {
                    keyed.toggle(By::Key);
                } else if event.key == Key::Named(NamedKey::Escape) {
                    keyed.escape();
                } else if keyed.is_open {
                    match event.key {
                        Key::Named(NamedKey::ArrowDown) => keyed.move_to(Some(0)),
                        Key::Named(NamedKey::ArrowUp) => {
                            keyed.move_to(keyed.length.checked_sub(1));
                        }
                        _ => {}
                    }
                }
            })
            .on_mouse_down(move |_| inside.mark())
            .on_global_pointer_down(move |_| {
                if !outside.inside.take() && *outside.open.peek() {
                    let mut open = outside.open;
                    open.set(false);
                    if outside.release == Release::Unfocus && has_focus(outside.button) {
                        outside.unfocus();
                    }
                }
            })
    }

    pub(crate) fn list(&self, el: Rect) -> Rect {
        let colors = colors();
        let pressed = self.clone();
        el.a11y_role(AccessibilityRole::ListBox)
            .layer(Layer::Overlay)
            .on_mouse_down({
                let pressed = pressed.clone();
                move |_| {
                    pressed.inside.mark();
                    let mut held = pressed.held;
                    held.set(true);
                    pressed.focus(pressed.button);
                }
            })
            .on_global_pointer_up(move |_| {
                let mut held = pressed.held;
                held.set_if_modified(false);
            })
            .border(
                Border::new()
                    .fill(colors.border)
                    .width(1.)
                    .alignment(BorderAlignment::Outer),
            )
            .background(colors.surface_tertiary)
            .color(colors.text_primary)
    }

    pub(crate) fn row(
        &self,
        index: usize,
        (el, name): (Rect, String),
        choose: impl Fn() + 'static,
    ) -> Rect {
        let id = self.rows.borrow()[index];
        let choose = Rc::new(choose);
        let (pressed, keyed) = (self.clone(), self.clone());
        el.a11y_id(id)
            .a11y_auto_focus(*self.wanted.peek() == Some(id))
            .a11y_member_of(self.button)
            .a11y_role(AccessibilityRole::ListBoxOption)
            .a11y_alt(name)
            .maybe(focus_of(id) == Focus::Keyboard, |el| {
                el.border(focus_ring())
            })
            .on_press({
                let choose = choose.clone();
                move |_| {
                    choose();
                    pressed.close(By::Pointer);
                }
            })
            .on_key_down(move |event: Event<KeyboardEventData>| {
                let is_handled = if event.is_press_event() {
                    choose();
                    keyed.close(By::Key);
                    true
                } else {
                    match event.key {
                        Key::Named(NamedKey::ArrowDown) => {
                            keyed.move_to(Some(index + 1));
                            true
                        }
                        Key::Named(NamedKey::ArrowUp) => {
                            keyed.move_to(index.checked_sub(1));
                            true
                        }
                        Key::Named(NamedKey::Tab) => {
                            event.prevent_default();
                            keyed.close(By::Key);
                            true
                        }
                        Key::Named(NamedKey::Escape) => keyed.escape(),
                        _ => false,
                    }
                };
                if is_handled {
                    event.stop_propagation();
                }
            })
    }
}
