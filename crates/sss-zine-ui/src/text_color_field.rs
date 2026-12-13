use freya::prelude::*;
use sss_zine_core::{ObjectId, RgbColor, Selection, TextSelectedEvent};
use sss_zine_dispatcher::{Dispatcher, Store};

use crate::{
    color_code::color_code_field,
    rgb::{color_of, rgb_of},
};

const TEXT_COLOR: &str = "文字の色";
const TEXT_COLOR_CODE: &str = "文字の色のコード";

#[derive(PartialEq)]
pub(crate) struct TextColorField {
    pub(crate) id: ObjectId,
    pub(crate) color: RgbColor,
    pub(crate) focus: AccessibilityId,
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
        let target = ColorTarget {
            id: self.id,
            store: self.store,
            dispatcher: self.dispatcher,
        };
        let focus = self.focus;

        rect()
            .horizontal()
            .cross_align(Alignment::Center)
            .spacing(8.)
            .child(
                TooltipContainer::new(Tooltip::new_text(TEXT_COLOR)).child(
                    rect()
                        .a11y_role(AccessibilityRole::Button)
                        .a11y_alt(TEXT_COLOR)
                        .child(
                            ColorPicker::new(move |picked: Color| {
                                let picked = rgb_of(picked);
                                code.set(picked.to_hex());
                                target.change(picked);
                            })
                            .value(color_of(color))
                            .key(self.id),
                        ),
                ),
            )
            .child(color_code_field(
                TEXT_COLOR_CODE,
                code,
                focus,
                shown,
                move |valid| target.change(valid),
                move || focus.request_unfocus(),
            ))
    }
}

#[derive(Clone, Copy)]
struct ColorTarget {
    id: ObjectId,
    store: State<Store>,
    dispatcher: State<Dispatcher>,
}

impl ColorTarget {
    fn change(mut self, color: RgbColor) {
        if self.store.peek().model().selection() != Selection::TextSelected(self.id) {
            return;
        }
        if let Some(mut text) = self
            .dispatcher
            .peek()
            .selected_text(&mut self.store.write())
        {
            text.dispatch(TextSelectedEvent::ColorChanged(color));
        }
    }
}
