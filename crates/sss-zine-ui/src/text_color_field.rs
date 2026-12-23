use freya::{i18n::t, prelude::*};
use sss_zine_core::TextSelectedEvent;
use sss_zine_dispatcher::{Dispatcher, Store};
use sss_zine_document::{ObjectId, RgbColor};

use crate::{
    color_code::small_color_code_field,
    color_swatch::{color_picker, color_swatch},
    step_end::StepEnd,
    text_target::TextTarget,
};

#[derive(PartialEq)]
pub(crate) struct TextColorField {
    pub(crate) id: ObjectId,
    pub(crate) color: RgbColor,
    pub(crate) focus: AccessibilityId,
    pub(crate) is_modal: bool,
    pub(crate) store: State<Store>,
    pub(crate) dispatcher: State<Dispatcher>,
}

impl Component for TextColorField {
    fn render(&self) -> impl IntoElement {
        let color = self.color;
        let mut code = use_state(move || color.to_hex());
        let shown = use_state(|| true);
        let is_focused = use_focus(self.focus)().is_focused();
        use_side_effect_with_deps(&(color, is_focused), move |&(color, is_focused)| {
            if !is_focused {
                code.set_if_modified(color.to_hex());
            }
        });
        let target = TextTarget {
            id: self.id,
            store: self.store,
            dispatcher: self.dispatcher,
        };
        let focus = self.focus;
        let step_end = StepEnd::new(self.store, self.dispatcher);
        step_end.use_on_blur([focus], color);

        rect()
            .horizontal()
            .cross_align(Alignment::Center)
            .spacing(8.)
            .child(label().text(t!("color")))
            .child(color_swatch(
                t!("text-color"),
                Some(color_picker(
                    color,
                    (self.id, self.is_modal),
                    code,
                    move |picked| {
                        target.send(TextSelectedEvent::ColorChanged(picked));
                    },
                    step_end,
                )),
            ))
            .child(small_color_code_field(
                t!("text-color-code"),
                code,
                (focus, shown, true),
                move |valid| target.send(TextSelectedEvent::ColorChanged(valid)),
                move || focus.request_unfocus(),
            ))
    }
}
