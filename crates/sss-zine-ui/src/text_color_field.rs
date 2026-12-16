use freya::prelude::*;
use sss_zine_core::{ObjectId, RgbColor, TextSelectedEvent};
use sss_zine_dispatcher::{Dispatcher, Store};

use crate::{
    color_code::color_code_field,
    color_swatch::{color_picker, color_swatch},
    text_target::TextTarget,
};

const TEXT_COLOR: &str = "文字の色";
const SHOWN_NAME: &str = "色";
const TEXT_COLOR_CODE: &str = "文字の色のコード";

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

        rect()
            .horizontal()
            .cross_align(Alignment::Center)
            .spacing(8.)
            .child(label().text(SHOWN_NAME))
            .child(color_swatch(
                TEXT_COLOR,
                Some(color_picker(
                    color,
                    (self.id, self.is_modal),
                    code,
                    move |picked| {
                        target.send(TextSelectedEvent::ColorChanged(picked));
                    },
                )),
            ))
            .child(color_code_field(
                TEXT_COLOR_CODE,
                code,
                focus,
                shown,
                move |valid| target.send(TextSelectedEvent::ColorChanged(valid)),
                move || focus.request_unfocus(),
            ))
    }
}
