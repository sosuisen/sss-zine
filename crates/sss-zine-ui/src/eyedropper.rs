use freya::prelude::*;

use crate::{
    format_dialog::IDLE_COLOR,
    icon_button::{Icon, icon},
};

const EYEDROPPER: &str = "スポイト";
const ICON_SIZE: f32 = 16.;
const EDGE: (u8, u8, u8) = (190, 190, 190);

pub(crate) fn eyedropper_button() -> TooltipContainer {
    TooltipContainer::new(Tooltip::new_text(EYEDROPPER)).child(
        rect()
            .a11y_role(AccessibilityRole::Button)
            .a11y_alt(EYEDROPPER)
            .padding(4.)
            .corner_radius(4.)
            .background(IDLE_COLOR)
            .border(
                Border::new()
                    .fill(EDGE)
                    .width(1.)
                    .alignment(BorderAlignment::Inner),
            )
            .child(icon(Icon::Eyedropper, ICON_SIZE)),
    )
}
