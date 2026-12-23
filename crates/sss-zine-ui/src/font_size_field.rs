use color_picker::is_field_key;
use freya::{i18n::t, prelude::*};
use sss_zine_core::TextSelectedEvent;
use sss_zine_dispatcher::{Dispatcher, Store};
use sss_zine_document::{FontSize, ObjectId};

use number_slider::SliderRange;

use crate::{
    fields::{number_field, with_unit},
    language::slider_button_name,
    step_end::StepEnd,
    text_target::TextTarget,
};

const FIELD_WIDTH: f32 = 36.;
const SLIDER_RANGE: SliderRange = SliderRange::whole(1, 100);

#[derive(PartialEq)]
pub(crate) struct FontSizeField {
    pub(crate) id: ObjectId,
    pub(crate) font_size: u32,
    pub(crate) focus: AccessibilityId,
    pub(crate) is_modal: bool,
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
        let step_end = StepEnd::new(self.store, self.dispatcher);
        step_end.use_on_blur([focus], font_size);
        let send_size = move |text: &str| {
            if let Ok(size) = FontSize::parse(text) {
                target.send(TextSelectedEvent::FontSizeChanged(size));
            }
        };
        let on_slide = move |size: f64| send_size(&size.to_string());
        let setter = WritableSetter::new(field, move |text: String| {
            if *field.peek() == text {
                return;
            }
            send_size(&text);
            field.set(text);
        });

        rect()
            .horizontal()
            .cross_align(Alignment::Center)
            .spacing(8.)
            .a11y_role(AccessibilityRole::Group)
            .a11y_alt(t!("font-size"))
            .child(label().text(t!("size")))
            .child(with_unit(
                number_field(
                    setter,
                    focus,
                    SLIDER_RANGE,
                    EventHandler::new(on_slide),
                    |input| {
                        input
                            .theme_layout(crate::size_field::small_input_layout())
                            .on_submit(move |_| focus.request_unfocus())
                            .width(Size::px(FIELD_WIDTH))
                    },
                )
                .name(t!("font-size"))
                .button_name(slider_button_name(&t!("font-size")))
                .value(f64::from(font_size))
                .on_pre_key_down(is_field_key)
                .on_step_ended(step_end.handler())
                .blocked(self.is_modal),
                "px",
            ))
    }
}
