use freya::prelude::*;
use sss_zine_core::{FontSize, TextSelectedEvent};
use sss_zine_dispatcher::{Dispatcher, Store};

const FONT_SIZE: &str = "フォントサイズ";
const FIELD_WIDTH: f32 = 48.;

#[derive(PartialEq)]
pub(crate) struct FontSizeField {
    pub(crate) font_size: u32,
    pub(crate) focus: AccessibilityId,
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
        let store = self.store;
        let dispatcher = self.dispatcher;
        let focus = self.focus;
        let setter = WritableSetter::new(field, move |text: String| {
            if *field.peek() == text {
                return;
            }
            if let Ok(size) = FontSize::parse(&text) {
                change_font_size(store, dispatcher, size);
            }
            field.set(text);
        });

        rect()
            .horizontal()
            .cross_align(Alignment::Center)
            .spacing(8.)
            .a11y_role(AccessibilityRole::Group)
            .a11y_alt(FONT_SIZE)
            .child(
                Input::new(setter)
                    .a11y_id(focus)
                    .on_submit(move |_| focus.request_unfocus())
                    .width(Size::px(FIELD_WIDTH)),
            )
            .child(label().text("px"))
    }
}

fn change_font_size(mut store: State<Store>, dispatcher: State<Dispatcher>, size: FontSize) {
    if let Some(mut text) = dispatcher.peek().selected_text(&mut store.write()) {
        text.dispatch(TextSelectedEvent::FontSizeChanged(size));
    }
}
