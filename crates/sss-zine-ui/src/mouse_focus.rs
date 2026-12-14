use freya::prelude::*;

pub(crate) fn let_go_after_a_mouse_press(event: &Event<PressEventData>) {
    if matches!(event.data(), PressEventData::Mouse(_)) {
        Platform::get()
            .current_window()
            .send(UserEvent::FocusAccessibilityNode(
                AccessibilityFocusStrategy::Node(AccessibilityId(0)),
            ));
    }
}
