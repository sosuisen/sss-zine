use freya::prelude::*;
use sss_zine_dispatcher::{Dispatcher, Store};

use crate::FontFamilies;

const FONT: &str = "フォント";
const DEFAULT_FONT: &str = "既定のフォント";
const MENU_WIDTH: f32 = 200.;

#[derive(PartialEq)]
pub(crate) struct FontFamilyMenu {
    pub(crate) font_family: Option<String>,
    pub(crate) families: State<FontFamilies>,
    pub(crate) focus: AccessibilityId,
    pub(crate) store: State<Store>,
    pub(crate) dispatcher: State<Dispatcher>,
}

impl Component for FontFamilyMenu {
    fn render(&self) -> impl IntoElement {
        rect()
            .horizontal()
            .cross_align(Alignment::Center)
            .spacing(8.)
            .child(label().text(FONT))
            .child(menu_button(self.font_family.as_deref(), self.focus))
    }
}

fn menu_button(family: Option<&str>, focus: AccessibilityId) -> Rect {
    let shown = family.unwrap_or(DEFAULT_FONT).to_owned();
    rect()
        .a11y_id(focus)
        .a11y_focusable(true)
        .a11y_role(AccessibilityRole::ComboBox)
        .a11y_alt(shown.clone())
        .width(Size::px(MENU_WIDTH))
        .padding((6., 10.))
        .corner_radius(6.)
        .background((90, 90, 90))
        .child(
            label()
                .max_lines(1)
                .text_overflow(TextOverflow::Ellipsis)
                .text(shown),
        )
}
