use freya::{i18n::t, prelude::*};

use crate::{
    dropdown::{Release, use_dropdown},
    language::without_isolation,
    size_field::SMALL_FONT_SIZE,
    theme::colors,
};

const BUTTON_WIDTH: f32 = 16.;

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
        let colors = colors();
        let name = without_isolation(t!("slider-of", name: self.name.clone()));
        rect()
            .horizontal()
            .cross_align(Alignment::Center)
            .spacing(2.)
            .child(self.input.clone())
            .child(
                dropdown
                    .button(
                        rect()
                            .a11y_alt(name)
                            .width(Size::px(BUTTON_WIDTH))
                                .main_align(Alignment::Center)
                            .cross_align(Alignment::Center)
                            .color(colors.text_secondary)
                            .child(label().font_size(SMALL_FONT_SIZE).text("▼")),
                        true,
                        None,
                    )
                    .a11y_role(AccessibilityRole::Button),
            )
    }
}
