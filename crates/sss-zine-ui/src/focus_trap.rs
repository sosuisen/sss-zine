use std::{cell::Cell, rc::Rc};

use freya::prelude::*;

const NO_FOCUS: AccessibilityId = AccessibilityId(0);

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

#[derive(Clone, Copy, PartialEq)]
enum Pending {
    Entering(bool),
    Stay,
    Forward,
    LeftStart,
    Backward,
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
        let seen = use_hook(|| Rc::new(Cell::new(None)));
        let (watched, watched_direction) = (pending.clone(), is_forward.clone());
        use_side_effect(move || {
            let focused = *Platform::get()
                .current_window()
                .focused_accessibility_id
                .read();
            if stack.read().last() != Some(&start) || seen.replace(Some(focused)) == Some(focused) {
                return;
            }
            follow(focused, (start, end), &watched, watched_direction.get());
        });
        let (back, entering, direction) = (pending.clone(), pending, is_forward);
        rect()
            .on_global_key_down(move |event: Event<KeyboardEventData>| {
                if event.key != Key::Named(NamedKey::Tab) {
                    return;
                }
                let forward = event.modifiers != Modifiers::SHIFT;
                direction.set(forward);
                let window = Platform::get().current_window();
                if *window.focused_accessibility_id.peek() == NO_FOCUS
                    && stack.peek().last() == Some(&start)
                {
                    entering.set(Some(Pending::Entering(forward)));
                }
            })
            .child(
                stop(start).on_key_down(move |event: Event<KeyboardEventData>| {
                    if event.key == Key::Named(NamedKey::Tab) && event.modifiers == Modifiers::SHIFT
                    {
                        event.prevent_default();
                        back.set(Some(Pending::Backward));
                        end.request_focus();
                    }
                }),
            )
            .child(self.dialog.clone())
            .child(stop(end))
    }
}

fn stop(id: AccessibilityId) -> Rect {
    rect().a11y_id(id).a11y_focusable(true)
}

fn follow(
    focused: AccessibilityId,
    (start, end): (AccessibilityId, AccessibilityId),
    pending: &Cell<Option<Pending>>,
    is_forward: bool,
) {
    let was = match pending.get() {
        Some(Pending::Entering(true)) if focused != start => {
            return ask(
                pending,
                Pending::Forward,
                AccessibilityFocusStrategy::Node(start),
            );
        }
        Some(Pending::Entering(false)) if focused != end => {
            return ask(
                pending,
                Pending::Backward,
                AccessibilityFocusStrategy::Node(end),
            );
        }
        Some(Pending::Entering(true)) => Some(Pending::Forward),
        Some(Pending::Entering(false)) => Some(Pending::Backward),
        was => was,
    };
    if focused == start {
        match was {
            Some(Pending::Forward) => ask(pending, Pending::LeftStart, moving(true)),
            None if is_forward => ask(pending, Pending::LeftStart, moving(true)),
            None => ask(
                pending,
                Pending::Backward,
                AccessibilityFocusStrategy::Node(end),
            ),
            _ => pending.set(None),
        }
    } else if focused == end {
        match was {
            Some(Pending::Backward) => ask(pending, Pending::LeftEnd, moving(false)),
            Some(Pending::LeftStart) => {
                ask(
                    pending,
                    Pending::Stay,
                    AccessibilityFocusStrategy::Node(start),
                );
            }
            None if !is_forward => ask(pending, Pending::LeftEnd, moving(false)),
            _ => ask(
                pending,
                Pending::Forward,
                AccessibilityFocusStrategy::Node(start),
            ),
        }
    } else if let Some(Pending::LeftStart | Pending::LeftEnd) = was {
        pending.set(None);
    }
}

fn ask(pending: &Cell<Option<Pending>>, next: Pending, request: AccessibilityFocusStrategy) {
    pending.set(Some(next));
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
