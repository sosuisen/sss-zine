use freya::prelude::*;
use sss_zine_core::{FontSize, ObjectId, TextSelectedEvent};
use sss_zine_dispatcher::{Dispatcher, Store};

use crate::text_editor::is_field_key;
use crate::{text_target::TextTarget, tool_field::tool_field};

const FONT_SIZE: &str = "フォントサイズ";
const FIELD_WIDTH: f32 = 48.;

#[derive(PartialEq)]
pub(crate) struct FontSizeField {
    pub(crate) id: ObjectId,
    pub(crate) font_size: u32,
    pub(crate) focus: AccessibilityId,
    pub(crate) area: State<Area>,
    pub(crate) store: State<Store>,
    pub(crate) dispatcher: State<Dispatcher>,
}

impl Component for FontSizeField {
    fn render(&self) -> impl IntoElement {
        let font_size = self.font_size;
        let mut field = use_state(move || font_size.to_string());
        let is_focused = use_focus(self.focus)().is_focused();
        use_side_effect_with_deps(&(font_size, is_focused), move |&(font_size, is_focused)| {
            if !is_focused {
                field.set_if_modified(font_size.to_string());
            }
        });
        let target = TextTarget {
            id: self.id,
            store: self.store,
            dispatcher: self.dispatcher,
        };
        let focus = self.focus;
        let setter = WritableSetter::new(field, move |text: String| {
            if *field.peek() == text {
                return;
            }
            if let Ok(size) = FontSize::parse(&text) {
                target.send(TextSelectedEvent::FontSizeChanged(size));
            }
            field.set(text);
        });

        rect()
            .horizontal()
            .cross_align(Alignment::Center)
            .spacing(8.)
            .a11y_role(AccessibilityRole::Group)
            .a11y_alt(FONT_SIZE)
            .child(tool_field(
                self.area,
                Input::new(setter)
                    .a11y_id(focus)
                    .on_pre_key_down(is_field_key)
                    .on_submit(move |_| {
                        target.leave_tool_field();
                        focus.request_unfocus();
                    })
                    .width(Size::px(FIELD_WIDTH)),
            ))
            .child(label().text("px"))
    }
}
