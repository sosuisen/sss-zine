use std::{cell::Cell, rc::Rc};

use freya::prelude::*;

pub(crate) const NO_FOCUS: AccessibilityId = AccessibilityId(0);

/// The modal dialogs on the screen, in the order they came up.
/// Only the last one keeps the keyboard focus.
#[derive(Clone, Copy, PartialEq)]
pub(crate) struct ModalStack(State<Vec<AccessibilityId>>);

impl ModalStack {
    pub(crate) fn provide() {
        let stack = use_state(Vec::new);
        use_provide_context(move || Self(stack));
    }
}

pub(crate) fn use_modal_coming_up(mut on_coming_up: impl FnMut() + 'static) {
    let ModalStack(stack) = use_consume::<ModalStack>();
    let mut known = stack.peek().len();
    use_side_effect(move || {
        let count = stack.read().len();
        if count > known {
            on_coming_up();
        }
        known = count;
    });
}

#[derive(Clone, Copy, PartialEq)]
enum Pending {
    Entering,
    Stay,
    LeftStart,
    LeftEnd,
}

/// Keeps the keyboard focus inside `dialog` while it is the top modal dialog.
///
/// When it comes up, the focus moves to an empty stop before `dialog`.
/// Tab and Shift+Tab go around the elements of `dialog` and never reach the elements under it.
#[derive(PartialEq)]
pub(crate) struct FocusTrap {
    pub(crate) dialog: Element,
}

impl Component for FocusTrap {
    fn render(&self) -> impl IntoElement {
        let ModalStack(mut stack) = use_consume::<ModalStack>();
        let start = use_a11y();
        let end = use_a11y();
        let pending = use_hook(|| Rc::new(Cell::new(Some(Pending::Stay))));
        let is_forward = use_hook(|| Rc::new(Cell::new(true)));
        use_hook(move || {
            stack.write().push(start);
            start.request_focus();
        });
        use_drop(move || stack.write().retain(|id| *id != start));
        let (watched, watched_direction) = (pending.clone(), is_forward.clone());
        use_side_effect(move || {
            let window = Platform::get().current_window();
            window.focused_accessibility_node.read();
            let focused = *window.focused_accessibility_id.peek();
            if stack.read().last() == Some(&start) {
                follow(focused, (start, end), &watched, watched_direction.get());
            }
        });
        let (entering, direction, back) = (pending, is_forward.clone(), is_forward);
        rect()
            .on_global_key_down(move |event: Event<KeyboardEventData>| {
                if event.key != Key::Named(NamedKey::Tab)
                    || !(event.modifiers.is_empty() || event.modifiers == Modifiers::SHIFT)
                {
                    return;
                }
                direction.set(event.modifiers != Modifiers::SHIFT);
                let window = Platform::get().current_window();
                if *window.focused_accessibility_id.peek() == NO_FOCUS
                    && stack.peek().last() == Some(&start)
                {
                    entering.set(Some(Pending::Entering));
                }
            })
            .child(
                stop(start).on_key_down(move |event: Event<KeyboardEventData>| {
                    if event.key == Key::Named(NamedKey::Tab) && event.modifiers == Modifiers::SHIFT
                    {
                        event.prevent_default();
                        back.set(false);
                        end.request_focus();
                    }
                }),
            )
            .child(self.dialog.clone())
            .child(stop(end))
    }
}

fn stop(id: AccessibilityId) -> Rect {
    rect()
        .a11y_id(id)
        .a11y_focusable(true)
        .a11y_builder(|node| node.set_author_id(id.0.to_string()))
}

fn follow(
    focused: AccessibilityId,
    (start, end): (AccessibilityId, AccessibilityId),
    pending: &Cell<Option<Pending>>,
    is_forward: bool,
) {
    let first = if is_forward { start } else { end };
    let was = match pending.get() {
        Some(Pending::Entering) if focused != first => {
            return ask(pending, None, AccessibilityFocusStrategy::Node(first));
        }
        Some(Pending::Entering) => None,
        was => was,
    };
    if focused == start {
        match was {
            None if is_forward => ask(pending, Some(Pending::LeftStart), moving(true)),
            None => ask(pending, None, AccessibilityFocusStrategy::Node(end)),
            _ => pending.set(None),
        }
    } else if focused == end {
        match was {
            Some(Pending::LeftStart) => ask(
                pending,
                Some(Pending::Stay),
                AccessibilityFocusStrategy::Node(start),
            ),
            None if !is_forward => ask(pending, Some(Pending::LeftEnd), moving(false)),
            _ => ask(pending, None, AccessibilityFocusStrategy::Node(start)),
        }
    } else if let Some(Pending::LeftStart | Pending::LeftEnd) = was {
        pending.set(None);
    }
}

fn ask(
    pending: &Cell<Option<Pending>>,
    next: Option<Pending>,
    request: AccessibilityFocusStrategy,
) {
    pending.set(next);
    Platform::get()
        .current_window()
        .send(UserEvent::FocusAccessibilityNode(request));
}

fn moving(is_forward: bool) -> AccessibilityFocusStrategy {
    if is_forward {
        AccessibilityFocusStrategy::Forward(AccessibilityFocusMovement::OutsideGroup)
    } else {
        AccessibilityFocusStrategy::Backward(AccessibilityFocusMovement::OutsideGroup)
    }
}
