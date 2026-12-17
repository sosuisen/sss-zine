use freya::prelude::*;
use sss_zine_core::{RgbColor, RgbColorError};

use crate::text_editor::is_field_key;

pub(crate) const COLOR_CODE: &str = "色のコード";
const COLOR_CODE_REASON: &str = "色のコードは、「#RRGGBB」か「RRGGBB」の形で入力してください。";
const MAX_LENGTH: usize = 7;
const HEX_DIGITS: &str = "0123456789ABCDEFabcdef";
const TEXT_PADDING: f32 = 6.;

pub(crate) fn color_code_field(
    name: &'static str,
    value: State<String>,
    focus: AccessibilityId,
    shown: State<bool>,
    on_valid: impl Fn(RgbColor) + 'static,
    on_submit: impl Fn() + 'static,
) -> Rect {
    color_code_field_when(name, value, (focus, shown, true), on_valid, on_submit)
}

pub(crate) fn color_code_field_when(
    name: &'static str,
    mut value: State<String>,
    (focus, shown, enabled): (AccessibilityId, State<bool>, bool),
    on_valid: impl Fn(RgbColor) + 'static,
    on_submit: impl Fn() + 'static,
) -> Rect {
    let width = use_state(|| 0.);
    let setter = WritableSetter::new(value, move |text: String| {
        if !*shown.peek() || *value.peek() == text {
            return;
        }
        let parsed = RgbColor::parse(&text);
        value.set(text);
        if let Ok(color) = parsed {
            on_valid(color);
        }
    });
    rect()
        .a11y_role(AccessibilityRole::Group)
        .a11y_alt(name)
        .child(
            Input::new(setter)
                .a11y_id(focus)
                .on_pre_key_down(is_field_key)
                .enabled(enabled)
                .width(Size::px(*width.read()))
                .on_validate(|validator: InputValidator| {
                    let length = validator.text().chars().count();
                    validator.set_valid(length <= MAX_LENGTH);
                })
                .on_submit(move |_| on_submit()),
        )
        .child(widest_code_space(width))
}

fn widest_code_space(mut width: State<f32>) -> Rect {
    rect()
        .height(Size::px(0.))
        .on_sized(move |event: Event<SizedEventData>| {
            width.set_if_modified(event.area.width().ceil());
        })
        .overflow(Overflow::Clip)
        .padding((0., TEXT_PADDING))
        .children(HEX_DIGITS.chars().map(|digit| {
            rect()
                .horizontal()
                .child(hidden_label("#"))
                .child(hidden_label(digit.to_string().repeat(MAX_LENGTH - 1)))
                .into_element()
        }))
}

fn hidden_label(text: impl Into<String>) -> Label {
    label()
        .a11y_builder(|node| node.set_hidden())
        .text(text.into())
}

pub(crate) fn invalid_color_code_text() -> &'static str {
    COLOR_CODE_REASON
}

pub(crate) fn use_apply_on_blur<const N: usize>(
    focuses: [AccessibilityId; N],
    apply: impl Fn() + 'static,
) {
    let is_focused = focuses.map(|focus| use_focus(focus)().is_focused());
    let mut was_focused = use_state(|| [false; N]);
    use_side_effect_with_deps(&is_focused, move |&is_focused| {
        let was = *was_focused.peek();
        if was.iter().zip(is_focused).any(|(was, is)| *was && !is) {
            apply();
        }
        was_focused.set(is_focused);
    });
}

pub(crate) fn parse_code(code: State<String>) -> Result<RgbColor, RgbColorError> {
    let text = code.read().clone();
    RgbColor::parse(&text)
}
