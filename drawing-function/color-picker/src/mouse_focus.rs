use freya::prelude::*;

/// Takes the keyboard focus away from a button that the mouse pressed.
///
/// A button that the keyboard pressed keeps the focus.
pub fn let_go_after_a_mouse_press(event: &Event<PressEventData>) {
    if matches!(event.data(), PressEventData::Mouse(_)) {
        Platform::get()
            .current_window()
            .send(UserEvent::FocusAccessibilityNode(
                AccessibilityFocusStrategy::Node(AccessibilityId(0)),
            ));
    }
}
