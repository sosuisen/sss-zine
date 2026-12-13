use freya::prelude::*;

const FONT_SIZE: &str = "フォントサイズ";
const FIELD_WIDTH: f32 = 80.;

#[derive(PartialEq)]
pub(crate) struct FontSizeField {
    pub(crate) font_size: u32,
    pub(crate) focus: AccessibilityId,
}

impl Component for FontSizeField {
    fn render(&self) -> impl IntoElement {
        let font_size = self.font_size;
        let field = use_state(move || font_size.to_string());

        rect()
            .horizontal()
            .cross_align(Alignment::Center)
            .spacing(8.)
            .child(label().text(FONT_SIZE))
            .child(
                Input::new(field)
                    .a11y_id(self.focus)
                    .width(Size::px(FIELD_WIDTH)),
            )
            .child(label().text("px"))
    }
}
