use color_picker::is_field_key;
use freya::{i18n::t, prelude::*};
use sss_zine_document::{RgbColor, RgbColorError};

use crate::{
    fields::text_field,
    sample_width::{FIELD_SIDE_PADDING, hidden_label, widest_sample_space},
    size_field::small_input_layout,
    theme::input_colors,
};

const MAX_LENGTH: usize = 7;
const HEX_DIGITS: &str = "0123456789ABCDEFabcdef";

pub(crate) fn color_code_field(
    name: impl Into<String>,
    value: State<String>,
    focus: AccessibilityId,
    shown: State<bool>,
    on_valid: impl Fn(RgbColor) + 'static,
    on_submit: impl Fn() + 'static,
) -> Rect {
    field(name, value, (focus, shown, true), None, on_valid, on_submit)
}

pub(crate) fn small_color_code_field(
    name: impl Into<String>,
    value: State<String>,
    state: (AccessibilityId, State<bool>, bool),
    on_valid: impl Fn(RgbColor) + 'static,
    on_submit: impl Fn() + 'static,
) -> Rect {
    field(
        name,
        value,
        state,
        Some(small_input_layout()),
        on_valid,
        on_submit,
    )
}

fn field(
    name: impl Into<String>,
    mut value: State<String>,
    (focus, shown, enabled): (AccessibilityId, State<bool>, bool),
    layout: Option<InputLayoutThemePartial>,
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
        .a11y_alt(name.into())
        .child(widest_sample_space(
            width,
            FIELD_SIDE_PADDING,
            sample_codes(),
        ))
        .child(text_field(setter, |input| {
            input
                .a11y_id(focus)
                .on_pre_key_down(is_field_key)
                .map(layout, |input, layout| input.theme_layout(layout))
                .enabled(enabled)
                .theme_colors(input_colors(enabled))
                .width(Size::px(*width.read()))
                .on_validate(|validator: InputValidator| {
                    let length = validator.text().chars().count();
                    validator.set_valid(length <= MAX_LENGTH);
                })
                .on_submit(move |_| on_submit())
        }))
}

fn sample_codes() -> impl Iterator<Item = Element> {
    HEX_DIGITS.chars().map(|digit| {
        rect()
            .horizontal()
            .child(hidden_label("#"))
            .child(hidden_label(digit.to_string().repeat(MAX_LENGTH - 1)))
            .into_element()
    })
}

pub(crate) fn color_code_name() -> String {
    t!("color-code")
}

pub(crate) fn invalid_color_code_text() -> String {
    t!("color-code-reason")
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
