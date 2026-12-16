use std::hash::Hash;

use freya::prelude::*;
use sss_zine_core::RgbColor;

use crate::rgb::{color_of, rgb_of};

const SIZE: (f32, f32) = (40., 24.);

pub(crate) fn color_swatch(name: &'static str, picker: Option<ColorPicker>) -> TooltipContainer {
    TooltipContainer::new(Tooltip::new_text(name)).child(
        rect()
            .a11y_role(AccessibilityRole::Button)
            .a11y_alt(name)
            .child(match picker {
                Some(picker) => picker.into_element(),
                None => empty_swatch().into_element(),
            }),
    )
}

pub(crate) fn color_picker(
    color: RgbColor,
    key: impl Hash,
    mut code: State<String>,
    on_pick: impl Fn(RgbColor) + 'static,
) -> ColorPicker {
    ColorPicker::new(move |picked: Color| {
        let picked = rgb_of(picked);
        code.set(picked.to_hex());
        on_pick(picked);
    })
    .value(color_of(color))
    .key(key)
}

fn empty_swatch() -> Rect {
    rect()
        .width(Size::px(SIZE.0))
        .height(Size::px(SIZE.1))
        .corner_radius(4.)
        .border(
            Border::new()
                .fill((200, 200, 200))
                .width(1.)
                .alignment(BorderAlignment::Inner),
        )
}
