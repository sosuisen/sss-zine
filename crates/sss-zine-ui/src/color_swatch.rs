use std::hash::Hash;

use freya::prelude::*;
use sss_zine_core::RgbColor;

use crate::rgb::{color_of, rgb_of};

const SIZE: (f32, f32) = (40., 24.);

pub(crate) fn color_swatch(
    name: &'static str,
    picker: Option<CurrentColorPicker>,
) -> TooltipContainer {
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
) -> CurrentColorPicker {
    CurrentColorPicker::new(color_of(color), move |picked: Color| {
        let picked = rgb_of(picked);
        code.set(picked.to_hex());
        on_pick(picked);
    })
    .key(key)
}

#[derive(PartialEq)]
pub(crate) struct CurrentColorPicker {
    value: Color,
    on_change: EventHandler<Color>,
    key: DiffKey,
}

impl CurrentColorPicker {
    pub(crate) fn new(value: Color, on_change: impl Into<EventHandler<Color>>) -> Self {
        Self {
            value,
            on_change: on_change.into(),
            key: DiffKey::None,
        }
    }
}

impl KeyExt for CurrentColorPicker {
    fn key_mut(&mut self) -> &mut DiffKey {
        &mut self.key
    }
}

impl Component for CurrentColorPicker {
    fn render(&self) -> impl IntoElement {
        let value = rgb_of(self.value);
        let mut known = use_state(|| None::<RgbColor>);
        let mut generation = use_state(|| 0_u32);
        use_side_effect_with_deps(&value, move |&value| {
            if *known.peek() != Some(value) {
                *generation.write() += 1;
                known.set(Some(value));
            }
        });
        let generation = if *known.peek() == Some(value) {
            *generation.peek()
        } else {
            *generation.peek() + 1
        };
        let on_change = self.on_change.clone();
        ColorPicker::new(move |color: Color| {
            known.set(Some(rgb_of(color)));
            on_change.call(color);
        })
        .value(self.value)
        .key(generation)
    }

    fn render_key(&self) -> DiffKey {
        self.key.clone().or(self.default_key())
    }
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
