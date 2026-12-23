use std::{cell::Cell, rc::Rc};

use freya::prelude::*;

use crate::host::{SliderHost, Slot};

const FOCUS_TRIES: u8 = 3;

#[derive(Clone, Copy, PartialEq)]
enum By {
    Key,
    Pointer,
}

#[derive(Clone, PartialEq)]
pub(crate) struct Popup {
    button: AccessibilityId,
    strip: AccessibilityId,
    open: State<bool>,
    opened_by: State<By>,
    wanted: State<Option<AccessibilityId>>,
    held: State<bool>,
    inside: Rc<Cell<bool>>,
    is_open: bool,
}

pub(crate) fn use_popup(is_blocked: bool) -> Popup {
    let button = use_a11y();
    let strip = use_hook(AccessibilityId::new_unique);
    let mut open = use_state(|| false);
    let opened_by = use_state(|| By::Key);
    let wanted = use_state(|| None::<AccessibilityId>);
    let held = use_state(|| false);
    use_hand_off(button, wanted, held);
    let slot = SliderHost::use_for_slider(Slot {
        button,
        strip,
        is_open: Cell::new(false),
        wanted,
    });
    let in_group = has_focus(button, strip);
    let was_in_group = use_hook(|| Rc::new(Cell::new(false)));
    let is_wanted = wanted.peek().is_some_and(|id| id == button || id == strip);
    if is_blocked && *open.peek() {
        let (mut wanted, mut held) = (wanted, held);
        open.set(false);
        held.set_if_modified(false);
        if is_wanted {
            wanted.set(None);
        }
    }
    if was_in_group.replace(in_group || is_wanted) && !in_group && !is_wanted {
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
    let is_open = open() && (in_group || is_wanted) && !is_blocked;
    slot.is_open.set(is_open);
    let inside = use_hook(|| Rc::new(Cell::new(false)));
    Popup {
        button,
        strip,
        open,
        opened_by,
        wanted,
        held,
        inside,
        is_open,
    }
}

fn use_hand_off(
    button: AccessibilityId,
    mut wanted: State<Option<AccessibilityId>>,
    held: State<bool>,
) {
    let seen = use_hook(|| Rc::new(Cell::new((None::<AccessibilityId>, 0_u8))));
    use_side_effect(move || {
        let window = Platform::get().current_window();
        let focused = *window.focused_accessibility_id.read();
        let member_of = window.focused_accessibility_node.read().member_of();
        let Some(id) = wanted() else {
            seen.set((None, 0));
            return;
        };
        if held() {
            return;
        }
        let (last, tries) = seen.get();
        let has_landed = id == focused && (id == button || member_of == Some(button));
        if has_landed || tries >= FOCUS_TRIES {
            seen.set((None, 0));
            wanted.set(None);
        } else if last != Some(focused) {
            seen.set((Some(focused), tries + 1));
            id.request_focus();
        }
    });
}

fn has_focus(button: AccessibilityId, strip: AccessibilityId) -> bool {
    let window = Platform::get().current_window();
    let focused = *window.focused_accessibility_id.peek();
    button.is_focused()
        || window.focused_accessibility_node.peek().member_of() == Some(button)
        || focused == strip
}

fn focus_ring() -> Border {
    Border::new()
        .fill(get_theme_or_default().read().colors.border_focus)
        .width(2.)
        .alignment(BorderAlignment::Inner)
}

fn is_keyboard_focused(id: AccessibilityId) -> bool {
    let window = Platform::get().current_window();
    *window.focused_accessibility_id.read() == id
        && *window.navigation_mode.read() == NavigationMode::Keyboard
}

impl Popup {
    pub(crate) fn is_open(&self) -> bool {
        self.is_open
    }

    fn close(&self, by: By) {
        if by == By::Key && *self.opened_by.peek() == By::Key {
            self.shut();
            self.focus(self.button);
        } else {
            self.shut();
            self.unfocus();
        }
    }

    fn shut(&self) {
        let (mut open, mut held) = (self.open, self.held);
        open.set_if_modified(false);
        held.set_if_modified(false);
    }

    fn let_go(&self) {
        let mut held = self.held;
        held.set_if_modified(false);
    }

    fn toggle(&self, by: By) {
        if has_focus(self.button, self.strip) && *self.open.peek() {
            self.close(by);
        } else {
            let (mut open, mut opened_by) = (self.open, self.opened_by);
            opened_by.set(by);
            open.set(true);
            self.focus(self.strip);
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

    fn escape(&self) -> bool {
        self.shut();
        self.unfocus();
        true
    }

    pub(crate) fn control(&self, el: Rect, on_key: impl Fn(&Key) -> bool + 'static) -> Rect {
        let keyed = self.clone();
        el.a11y_id(self.strip)
            .a11y_member_of(self.button)
            .on_key_down(move |event: Event<KeyboardEventData>| {
                let is_handled = match &event.key {
                    Key::Named(NamedKey::Enter) => {
                        keyed.close(By::Key);
                        true
                    }
                    Key::Named(NamedKey::Tab) => {
                        keyed.shut();
                        false
                    }
                    Key::Named(NamedKey::Escape) => keyed.escape(),
                    key => on_key(key),
                };
                if is_handled {
                    event.stop_propagation();
                }
            })
    }

    pub(crate) fn button(&self, el: Rect, is_enabled: bool) -> Rect {
        let (pressed, keyed, inside, outside) = (
            self.clone(),
            self.clone(),
            self.inside.clone(),
            self.clone(),
        );
        el.a11y_id(self.button)
            .a11y_focusable(is_enabled)
            .a11y_role(AccessibilityRole::Button)
            .maybe(is_keyboard_focused(self.button), |el| {
                el.border(focus_ring())
            })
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
                } else if keyed.is_open
                    && matches!(
                        event.key,
                        Key::Named(NamedKey::ArrowDown | NamedKey::ArrowUp)
                    )
                {
                    keyed.focus(keyed.strip);
                }
            })
            .on_mouse_down(move |_| inside.set(true))
            .on_global_pointer_down(move |_| {
                if !outside.inside.replace(false) && *outside.open.peek() {
                    outside.shut();
                    if has_focus(outside.button, outside.strip) {
                        outside.unfocus();
                    }
                }
            })
    }

    pub(crate) fn list(&self, el: Rect) -> Rect {
        let colors = get_theme_or_default().read().colors.clone();
        let pressed = self.clone();
        let (released, moved) = (self.clone(), self.clone());
        el.a11y_role(AccessibilityRole::Pane)
            .layer(Layer::Overlay)
            .on_mouse_down(move |_| {
                pressed.inside.set(true);
                let mut held = pressed.held;
                held.set(true);
                let focused = *Platform::get()
                    .current_window()
                    .focused_accessibility_id
                    .peek();
                if focused == pressed.strip {
                    pressed.focus(pressed.strip);
                } else {
                    pressed.focus(pressed.button);
                }
            })
            .on_global_pointer_up(move |_| released.let_go())
            .on_global_pointer_move(move |_| moved.let_go())
            .border(
                Border::new()
                    .fill(colors.border)
                    .width(1.)
                    .alignment(BorderAlignment::Outer),
            )
            .background(colors.surface_tertiary)
            .color(colors.text_primary)
    }
}
