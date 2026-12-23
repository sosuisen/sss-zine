use std::hash::Hash;

use color_picker::ColorPanel;
use freya::prelude::*;
use sss_zine_document::RgbColor;

use crate::{
    language::color_picker_texts,
    rgb::{color_of, rgb_of},
    step_end::StepEnd,
    theme::colors,
};

pub(crate) const SWATCH_SIZE: (f32, f32) = (28., 18.);
pub(crate) const SWATCH_CORNER_RADIUS: f32 = 4.;

pub(crate) fn swatch_edge() -> Border {
    Border::new()
        .fill(colors().border)
        .width(1.)
        .alignment(BorderAlignment::Outer)
}

pub(crate) fn color_swatch(name: String, picker: Option<ColorPanel>) -> TooltipContainer {
    TooltipContainer::new(Tooltip::new_text(name.clone())).child(
        rect()
            .a11y_role(AccessibilityRole::Button)
            .a11y_alt(name)
            .corner_radius(SWATCH_CORNER_RADIUS)
            .border(swatch_edge())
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
    step_end: StepEnd,
) -> ColorPanel {
    ColorPanel::new(
        color_of(color),
        color_picker_texts(),
        move |picked: Color| {
            let picked = rgb_of(picked);
            code.set(picked.to_hex());
            on_pick(picked);
        },
    )
    .on_settle(move |()| step_end.send())
    .swatch_size(SWATCH_SIZE)
    .key(key)
}

pub(crate) fn inactive_swatch(name: String, color: RgbColor) -> TooltipContainer {
    TooltipContainer::new(Tooltip::new_text(name.clone())).child(
        rect()
            .a11y_role(AccessibilityRole::Button)
            .a11y_alt(name)
            .a11y_enabled(false)
            .corner_radius(SWATCH_CORNER_RADIUS)
            .border(swatch_edge())
            .child(empty_swatch().opacity(0.35).background(color_of(color))),
    )
}

fn empty_swatch() -> Rect {
    rect()
        .width(Size::px(SWATCH_SIZE.0))
        .height(Size::px(SWATCH_SIZE.1))
        .corner_radius(SWATCH_CORNER_RADIUS)
}
