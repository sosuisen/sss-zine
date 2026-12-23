use std::{
    cell::{Cell, RefCell},
    collections::HashMap,
    rc::Rc,
};

use freya::prelude::*;

use crate::{PressedInside, focus_trap::NO_FOCUS, theme::colors, use_open_menu};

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

#[derive(Clone, Copy, PartialEq)]
pub(crate) struct Scroll {
    pub(crate) controller: ScrollController,
    pub(crate) row_height: f32,
    pub(crate) viewport: f32,
}

#[derive(Clone, PartialEq)]
pub(crate) struct Dropdown {
    hand_off: FocusHandOff,
    button: AccessibilityId,
    open: State<bool>,
    opened_by: State<By>,
    wanted: State<Option<AccessibilityId>>,
    held: State<bool>,
    rows: Rc<RefCell<Vec<AccessibilityId>>>,
    length: usize,
    release: Release,
    inside: PressedInside,
    scrolls: Rc<Cell<bool>>,
    scroll: Option<Scroll>,
    chosen: Option<usize>,
    is_open: bool,
}

const FOCUS_TRIES: u8 = 3;

#[derive(Clone, PartialEq)]
pub(crate) struct FocusHandOff {
    wanted: State<Option<AccessibilityId>>,
    held: State<bool>,
    groups: Rc<RefCell<HashMap<AccessibilityId, AccessibilityId>>>,
}

impl FocusHandOff {
    pub(crate) fn provide() {
        let mut wanted = use_state(|| None::<AccessibilityId>);
        let held = use_state(|| false);
        let seen = use_hook(|| Rc::new(Cell::new((None::<AccessibilityId>, 0_u8))));
        let groups = use_hook(|| Rc::new(RefCell::new(HashMap::new())));
        let watched = groups.clone();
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
            let has_landed = id == focused
                && watched
                    .borrow()
                    .get(&id)
                    .is_none_or(|button| member_of == Some(*button));
            if has_landed || tries >= FOCUS_TRIES {
                seen.set((None, 0));
                wanted.set(None);
            } else if last != Some(focused) {
                seen.set((Some(focused), tries + 1));
                id.request_focus();
            }
        });
        use_provide_context(move || Self {
            wanted,
            held,
            groups: groups.clone(),
        });
    }

    pub(crate) fn is_pending(&self) -> bool {
        self.wanted.read().is_some()
    }

    pub(crate) fn holds_focus(&self) -> bool {
        let focused = *Platform::get()
            .current_window()
            .focused_accessibility_id
            .peek();
        let groups = self.groups.borrow();
        groups.contains_key(&focused) || groups.values().any(|button| *button == focused)
    }

    pub(crate) fn has_focus(&self, button: AccessibilityId) -> bool {
        let window = Platform::get().current_window();
        let focused = *window.focused_accessibility_id.peek();
        button.is_focused()
            || window.focused_accessibility_node.peek().member_of() == Some(button)
            || self.groups.borrow().get(&focused) == Some(&button)
    }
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
    let opened_by = use_state(|| By::Key);
    let hand_off = use_consume::<FocusHandOff>();
    let (wanted, held) = (hand_off.wanted, hand_off.held);
    let rows = use_hook(|| Rc::new(RefCell::new(Vec::new())));
    {
        let mut rows = rows.borrow_mut();
        let missing = length.saturating_sub(rows.len());
        let added: Vec<AccessibilityId> = (0..missing)
            .map(|_| AccessibilityId::new_unique())
            .collect();
        hand_off
            .groups
            .borrow_mut()
            .extend(added.iter().map(|row| (*row, button)));
        rows.extend(added);
    }
    {
        let (groups, rows) = (hand_off.groups.clone(), rows.clone());
        use_drop(move || {
            let mut groups = groups.borrow_mut();
            for row in rows.borrow().iter() {
                groups.remove(row);
            }
        });
    }
    let in_group = hand_off.has_focus(button);
    let was_in_group = use_hook(|| Rc::new(Cell::new(false)));
    let scrolls = use_hook(|| Rc::new(Cell::new(false)));
    let is_wanted = wanted
        .peek()
        .is_some_and(|id| id == button || rows.borrow().contains(&id));
    if is_blocked && *open.peek() {
        let (mut wanted, mut held) = (wanted, held);
        open.set(false);
        held.set_if_modified(false);
        if is_wanted {
            wanted.set(None);
        }
    }
    let mut is_handed_back = is_wanted;
    if scrolls.get()
        && was_in_group.get()
        && !in_group
        && !is_handed_back
        && *open.peek()
        && !is_blocked
    {
        let focused = *Platform::get()
            .current_window()
            .focused_accessibility_id
            .peek();
        if focused == NO_FOCUS {
            let mut wanted = wanted;
            wanted.set(Some(button));
            is_handed_back = true;
        }
    }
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
        hand_off,
        button,
        open,
        opened_by,
        wanted,
        held,
        rows,
        length,
        release,
        inside,
        scrolls,
        scroll: None,
        chosen: None,
        is_open,
    }
}

impl Dropdown {
    pub(crate) fn is_open(&self) -> bool {
        self.is_open
    }

    pub(crate) fn scrolled(mut self, scroll: Scroll) -> Self {
        self.scrolls.set(true);
        self.scroll = Some(scroll);
        self
    }

    pub(crate) fn chosen(mut self, index: Option<usize>) -> Self {
        self.chosen = index;
        self
    }

    fn close(&self, by: By) {
        let is_keyed = by == By::Key && *self.opened_by.peek() == By::Key;
        if is_keyed || self.release == Release::KeepFocus {
            self.close_onto_button();
        } else {
            self.shut();
            self.unfocus();
        }
    }

    fn shut(&self) {
        let mut open = self.open;
        open.set_if_modified(false);
        self.let_go();
    }

    fn release(&self) {
        if !*self.held.peek() {
            return;
        }
        self.let_go();
        let wanted = *self.wanted.peek();
        if wanted.is_some_and(|id| !self.is_shown(id)) {
            self.focus(self.button);
        }
    }

    fn is_shown(&self, id: AccessibilityId) -> bool {
        let index = self.rows.borrow().iter().position(|row| *row == id);
        let (
            Some(index),
            Some(Scroll {
                controller,
                row_height,
                viewport,
            }),
        ) = (index, self.scroll)
        else {
            return true;
        };
        let top = index as f32 * row_height;
        let shown = -controller.position().y;
        top + row_height > shown && top < shown + viewport
    }

    fn let_go(&self) {
        let mut held = self.held;
        held.set_if_modified(false);
    }

    fn close_onto_button(&self) {
        self.shut();
        self.focus(self.button);
    }

    fn open_on_the_chosen_row(&self, by: By) {
        let (mut open, mut opened_by) = (self.open, self.opened_by);
        opened_by.set(by);
        open.set(true);
        self.move_to(Some(self.chosen.unwrap_or(0)));
    }

    fn toggle(&self, by: By) {
        if !self.hand_off.has_focus(self.button) {
            self.open_on_the_chosen_row(by);
        } else if *self.open.peek() {
            self.close(by);
        } else {
            self.open_on_the_chosen_row(by);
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
            controller.stop();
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
            self.shut();
            self.unfocus();
            true
        } else {
            false
        }
    }

    pub(crate) fn control(&self, el: Rect, on_key: impl Fn(&Key) -> bool + 'static) -> Rect {
        let id = self.rows.borrow()[0];
        let keyed = self.clone();
        el.a11y_id(id).a11y_member_of(self.button).on_key_down(
            move |event: Event<KeyboardEventData>| {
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
            },
        )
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
                    outside.shut();
                    if outside.hand_off.has_focus(outside.button) {
                        match outside.release {
                            Release::Unfocus => outside.unfocus(),
                            Release::KeepFocus => outside.button.request_focus(),
                        }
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
                    let focused = *Platform::get()
                        .current_window()
                        .focused_accessibility_id
                        .peek();
                    if pressed.rows.borrow().contains(&focused) {
                        pressed.focus(focused);
                    } else {
                        pressed.focus(pressed.button);
                    }
                }
            })
            .on_global_pointer_up({
                let pressed = pressed.clone();
                move |_| pressed.release()
            })
            .on_global_pointer_move(move |_| pressed.release())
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
        let (pressed, keyed, hovered) = (self.clone(), self.clone(), self.clone());
        el.a11y_id(id)
            .a11y_auto_focus(*self.wanted.peek() == Some(id))
            .a11y_member_of(self.button)
            .a11y_role(AccessibilityRole::ListBoxOption)
            .a11y_alt(name)
            .maybe(focus_of(id) != Focus::Not, |el| {
                el.background(colors().surface_primary)
            })
            .on_pointer_enter(move |_| hovered.focus(id))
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
                            keyed.close_onto_button();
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
