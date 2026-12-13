use freya::prelude::*;
use sss_zine_core::{BackgroundColor, BackgroundColorError};

const COLOR_CODE: &str = "色のコード";
const COLOR_CODE_REASON: &str = "色のコードは、「#RRGGBB」か「RRGGBB」の形で入力してください。";

pub(crate) fn color_code_field(
    mut value: State<String>,
    focus: AccessibilityId,
    shown: State<bool>,
    on_valid: impl Fn(BackgroundColor) + 'static,
    on_submit: impl Fn() + 'static,
) -> Rect {
    let setter = WritableSetter::new(value, move |text: String| {
        if !*shown.peek() || *value.peek() == text {
            return;
        }
        let parsed = BackgroundColor::parse(&text);
        value.set(text);
        if let Ok(color) = parsed {
            on_valid(color);
        }
    });
    rect()
        .a11y_role(AccessibilityRole::Group)
        .a11y_alt(COLOR_CODE)
        .child(
            Input::new(setter)
                .a11y_id(focus)
                .width(Size::px(100.))
                .on_submit(move |_| on_submit()),
        )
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

pub(crate) fn parse_code(code: State<String>) -> Result<BackgroundColor, BackgroundColorError> {
    let text = code.read().clone();
    BackgroundColor::parse(&text)
}
