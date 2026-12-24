use color_picker::Hoverable;
use freya::prelude::*;
use sss_zine_core::Event as ModelEvent;
use sss_zine_dispatcher::{Dispatcher, Store};

use crate::{
    FileDialogs,
    icon_button::{Icon, icon},
    send,
    theme::colors,
};

const BOX_SIZE: f32 = 11.;
const MARK_SIZE: f32 = 9.;

pub(crate) struct CheckBox {
    pub(crate) name: String,
    pub(crate) focus: AccessibilityId,
    pub(crate) is_on: bool,
    pub(crate) is_enabled: bool,
}

pub(crate) fn check_box(check: CheckBox, on_press: impl Fn() + 'static) -> Hoverable {
    let CheckBox {
        name,
        focus,
        is_on,
        is_enabled,
    } = check;
    let colors = colors();
    let fill = match (is_enabled, is_on) {
        (true, true) => colors.active,
        (false, true) => colors.text_placeholder,
        (_, false) => Color::TRANSPARENT,
    };
    let mark_box = rect()
        .width(Size::px(BOX_SIZE))
        .height(Size::px(BOX_SIZE))
        .corner_radius(2.)
        .center()
        .background(fill)
        .border(
            Border::new()
                .fill(if is_on { fill } else { colors.border })
                .width(1.)
                .alignment(BorderAlignment::Inner),
        )
        .maybe_child(is_on.then(|| icon(Icon::Check, MARK_SIZE).color(colors.text_inverse)));
    Hoverable::new(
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
                        colors.border_focus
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
                    .maybe(!is_enabled, |el| el.color(colors.text_placeholder))
                    .text(name),
            ),
    )
    .enabled(is_enabled)
}

pub(crate) fn start_screen_check_box(
    name: String,
    focus: AccessibilityId,
    (store, dispatcher, dialogs): (State<Store>, State<Dispatcher>, State<FileDialogs>),
) -> Hoverable {
    let is_on = store.read().model().shows_start_screen();
    let check = CheckBox {
        name,
        focus,
        is_on,
        is_enabled: true,
    };
    check_box(check, move || {
        send(
            store,
            dispatcher,
            dialogs,
            ModelEvent::ShowsStartScreenChosen(!is_on),
        );
    })
}
