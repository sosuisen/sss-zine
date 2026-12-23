#![expect(
    clippy::disallowed_methods,
    reason = "this is the one place that makes the fields of the app"
)]

use color_picker::{ColorPanel, TextField};
use freya::prelude::*;
use number_slider::{NumberField, SliderRange};

use crate::language::color_picker_texts;

pub(crate) fn text_field(
    value: impl Into<WritableSetter<String>>,
    dress: impl FnOnce(Input) -> Input,
) -> TextField {
    TextField::new(dress(Input::new(value))).own_undo(false)
}

pub(crate) fn number_field(
    value: impl Into<WritableSetter<String>>,
    focus: AccessibilityId,
    range: SliderRange,
    on_slide: EventHandler<f64>,
    dress: impl FnOnce(Input) -> Input,
) -> NumberField {
    NumberField::new(dress(Input::new(value)), focus, range, on_slide).own_undo(false)
}

pub(crate) fn color_panel(value: Color, on_change: impl Into<EventHandler<Color>>) -> ColorPanel {
    ColorPanel::new(value, color_picker_texts(), on_change).own_undo(false)
}
