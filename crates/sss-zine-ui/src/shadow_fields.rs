use std::ops::RangeInclusive;

use freya::prelude::*;
use sss_zine_core::{ObjectId, RgbColor, TextSelectedEvent, TextShadow};
use sss_zine_dispatcher::{Dispatcher, Store};

use crate::{color_code::color_code_field_when, text_target::TextTarget};

const X: (&str, &str) = ("影の横のずれ", "横のずれ");
const Y: (&str, &str) = ("影の縦のずれ", "縦のずれ");
const BLUR: (&str, &str) = ("影のぼかし", "ぼかし");
const COLOR: &str = "影の色のコード";
const OFFSET_RANGE: RangeInclusive<i32> = -100..=100;
const BLUR_RANGE: RangeInclusive<i32> = 0..=100;
const NAME_WIDTH: f32 = 72.;
const FIELD_WIDTH: f32 = 64.;

#[derive(PartialEq)]
pub(crate) struct ShadowFields {
    pub(crate) selected: Option<(ObjectId, TextShadow)>,
    pub(crate) store: State<Store>,
    pub(crate) dispatcher: State<Dispatcher>,
    pub(crate) focuses: [AccessibilityId; 4],
}

impl Component for ShadowFields {
    fn render(&self) -> impl IntoElement {
        let shadow = self.selected.map(|(_, shadow)| shadow);
        let [x_focus, y_focus, blur_focus, color_focus] = self.focuses;
        let x = use_shown_text(shadow.map(|shadow| shadow.x().to_string()), x_focus);
        let y = use_shown_text(shadow.map(|shadow| shadow.y().to_string()), y_focus);
        let blur = use_shown_text(shadow.map(|shadow| shadow.blur().to_string()), blur_focus);
        let color = use_shown_text(shadow.map(|shadow| shadow.color().to_hex()), color_focus);
        let shown = use_state(|| true);
        let (store, dispatcher) = (self.store, self.dispatcher);
        let target = self.selected.map(|(id, _)| TextTarget {
            id,
            store,
            dispatcher,
        });
        let send = move |event: TextSelectedEvent| {
            if let Some(target) = target {
                target.send(event);
            }
        };
        let enabled = target.is_some();

        rect()
            .spacing(6.)
            .child(percent_field(
                X,
                x,
                (x_focus, enabled),
                &OFFSET_RANGE,
                move |x| {
                    send(TextSelectedEvent::ShadowXChanged(x));
                },
            ))
            .child(percent_field(
                Y,
                y,
                (y_focus, enabled),
                &OFFSET_RANGE,
                move |y| {
                    send(TextSelectedEvent::ShadowYChanged(y));
                },
            ))
            .child(percent_field(
                BLUR,
                blur,
                (blur_focus, enabled),
                &BLUR_RANGE,
                move |blur| send(TextSelectedEvent::ShadowBlurChanged(blur)),
            ))
            .child(
                rect()
                    .horizontal()
                    .cross_align(Alignment::Center)
                    .child(label().width(Size::px(NAME_WIDTH)).text("色"))
                    .child(color_code_field_when(
                        COLOR,
                        color,
                        (color_focus, shown, enabled),
                        move |color: RgbColor| send(TextSelectedEvent::ShadowColorChanged(color)),
                        move || color_focus.request_unfocus(),
                    )),
            )
    }
}

fn use_shown_text(value: Option<String>, focus: AccessibilityId) -> State<String> {
    let value = value.unwrap_or_default();
    let mut text = use_state({
        let value = value.clone();
        move || value
    });
    let is_focused = use_focus(focus)().is_focused();
    use_side_effect_with_deps(&(value, is_focused), move |(value, is_focused)| {
        if !*is_focused {
            text.set_if_modified(value.clone());
        }
    });
    text
}

fn percent_field(
    (name, shown_name): (&'static str, &'static str),
    mut text: State<String>,
    (focus, enabled): (AccessibilityId, bool),
    range: &'static RangeInclusive<i32>,
    on_valid: impl Fn(i32) + 'static,
) -> Rect {
    let setter = WritableSetter::new(text, move |typed: String| {
        if *text.peek() == typed {
            return;
        }
        let value = typed
            .parse::<i32>()
            .ok()
            .filter(|value| range.contains(value));
        text.set(typed);
        if let Some(value) = value {
            on_valid(value);
        }
    });
    rect()
        .horizontal()
        .cross_align(Alignment::Center)
        .a11y_role(AccessibilityRole::Group)
        .a11y_alt(name)
        .child(label().width(Size::px(NAME_WIDTH)).text(shown_name))
        .child(
            Input::new(setter)
                .a11y_id(focus)
                .enabled(enabled)
                .on_submit(move |_| focus.request_unfocus())
                .width(Size::px(FIELD_WIDTH)),
        )
        .child(label().margin((0., 0., 0., 6.)).text("%"))
}
