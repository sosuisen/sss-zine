use freya::prelude::*;

use crate::{
    format_dialog::SELECTED_COLOR,
    icon_button::{Icon, icon},
};

const BOX_SIZE: f32 = 11.;
const MARK_SIZE: f32 = 9.;
const DISABLED_COLOR: (u8, u8, u8) = (140, 140, 140);

pub(crate) struct CheckBox {
    pub(crate) name: String,
    pub(crate) focus: AccessibilityId,
    pub(crate) is_on: bool,
    pub(crate) is_enabled: bool,
}

pub(crate) fn check_box(check: CheckBox, on_press: impl Fn() + 'static) -> Rect {
    let CheckBox {
        name,
        focus,
        is_on,
        is_enabled,
    } = check;
    let fill = match (is_enabled, is_on) {
        (true, true) => SELECTED_COLOR,
        (false, true) => DISABLED_COLOR,
        (_, false) => (255, 255, 255),
    };
    let mark_box = rect()
        .width(Size::px(BOX_SIZE))
        .height(Size::px(BOX_SIZE))
        .corner_radius(2.)
        .center()
        .background(fill)
        .border(
            Border::new()
                .fill(if is_on { fill } else { DISABLED_COLOR })
                .width(1.)
                .alignment(BorderAlignment::Inner),
        )
        .maybe_child(is_on.then(|| icon(Icon::Check, MARK_SIZE).color((255, 255, 255))));
    rect()
        .a11y_id(focus)
        .a11y_role(AccessibilityRole::CheckBox)
        .a11y_alt(name.clone())
        .a11y_enabled(is_enabled)
        .a11y_focusable(is_enabled)
        .a11y_builder(move |node| node.set_toggled(is_on.into()))
        .horizontal()
        .cross_align(Alignment::Center)
        .spacing(4.)
        .padding((1., 3.))
        .corner_radius(3.)
        .border(
            Border::new()
                .fill(if focus.is_focused() {
                    Color::from(SELECTED_COLOR)
                } else {
                    Color::TRANSPARENT
                })
                .width(1.)
                .alignment(BorderAlignment::Inner),
        )
        .maybe(is_enabled, |el| {
            el.on_press(move |_| {
                focus.request_focus();
                on_press();
            })
        })
        .child(mark_box)
        .child(
            label()
                .maybe(!is_enabled, |el| el.color(DISABLED_COLOR))
                .text(name),
        )
}
