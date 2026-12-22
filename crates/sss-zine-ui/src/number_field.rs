use freya::{i18n::t, prelude::*};

use crate::{
    dropdown::{Dropdown, Release, use_dropdown},
    language::without_isolation,
    size_field::SMALL_FONT_SIZE,
    theme::colors,
};

const BUTTON_WIDTH: f32 = 16.;
const MIN_SLIDER_WIDTH: f32 = 160.;
const SLIDER_HEIGHT: f32 = 24.;
const SLIDER_PADDING: f32 = 6.;
const GAP_BELOW_FIELD: f32 = 2.;

#[derive(PartialEq)]
pub(crate) struct NumberField {
    pub(crate) input: Input,
    pub(crate) name: String,
    pub(crate) release: Release,
    pub(crate) is_blocked: bool,
}

impl Component for NumberField {
    fn render(&self) -> impl IntoElement {
        let button = use_a11y();
        let dropdown = use_dropdown(button, 1, self.release, self.is_blocked);
        let mut width = use_state(|| 0.);
        let colors = colors();
        let button_name = without_isolation(t!("slider-of", name: self.name.clone()));
        rect()
            .child(
                rect()
                    .horizontal()
                    .cross_align(Alignment::Center)
                    .spacing(2.)
                    .on_sized(move |event: Event<SizedEventData>| {
                        width.set_if_modified(event.area.width());
                    })
                    .child(self.input.clone())
                    .child(
                        dropdown
                            .button(
                                rect()
                                    .a11y_alt(button_name)
                                    .width(Size::px(BUTTON_WIDTH))
                                    .main_align(Alignment::Center)
                                    .cross_align(Alignment::Center)
                                    .color(colors.text_secondary)
                                    .child(label().font_size(SMALL_FONT_SIZE).text("▼")),
                                true,
                                None,
                            )
                            .a11y_role(AccessibilityRole::Button),
                    ),
            )
            .maybe(dropdown.is_open(), |el| {
                el.child(slider_layer(
                    &dropdown,
                    self.name.clone(),
                    width.read().max(MIN_SLIDER_WIDTH),
                ))
            })
    }
}

fn slider_layer(dropdown: &Dropdown, name: String, width: f32) -> Rect {
    rect()
        .width(Size::px(0.))
        .height(Size::px(0.))
        .offset_y(GAP_BELOW_FIELD)
        .child(
            dropdown.list(
                rect()
                    .width(Size::px(width))
                    .padding((SLIDER_PADDING, 0.))
                    .child(
                        dropdown.control(
                            rect()
                                .a11y_role(AccessibilityRole::Slider)
                                .a11y_alt(name)
                                .width(Size::fill())
                                .height(Size::px(SLIDER_HEIGHT)),
                            |_| false,
                        ),
                    ),
            ),
        )
}
