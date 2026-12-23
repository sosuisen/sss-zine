use std::rc::Rc;

use color_picker::{is_field_key, use_shown_text};
use freya::{i18n::t, prelude::*};
use sss_zine_core::TextSelectedEvent;
use sss_zine_dispatcher::{Dispatcher, Store};
use sss_zine_document::{ObjectId, RgbColor, ShadowBlur, ShadowOffset, TextShadow};

use number_slider::SliderRange;

use crate::{
    color_code::small_color_code_field,
    color_swatch::{color_picker, color_swatch, inactive_swatch},
    fields::number_field,
    language::slider_button_name,
    step_end::StepEnd,
    text_target::TextTarget,
    theme::{colors, input_colors},
};

const NAME_WIDTH: f32 = 56.;
const COLOR_NAME_WIDTH: f32 = 48.;
const FIELD_WIDTH: f32 = 40.;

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
        let [x, y, blur, color] = use_texts(shadow, self.focuses);
        let values = shadow.map_or([0; 3], |shadow| {
            [
                i64::from(shadow.x().get()),
                i64::from(shadow.y().get()),
                i64::from(shadow.blur().get()),
            ]
        });
        let shown = use_state(|| true);
        let step_end = StepEnd::new(self.store, self.dispatcher);
        step_end.use_on_blur(self.focuses, self.selected);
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
        let is_on = self.selected.is_some_and(|(_, shadow)| shadow.is_on());
        let enabled = target.is_some() && is_on;
        let picker = self.selected.filter(|_| is_on).map(|(id, shadow)| {
            color_picker(
                shadow.color(),
                id,
                color,
                move |picked| send(TextSelectedEvent::ShadowColorChanged(picked)),
                step_end,
            )
        });

        rect()
            .spacing(6.)
            .maybe(!enabled, |el| el.color(colors().text_placeholder))
            .child(percent_field(
                (t!("shadow-x"), t!("x-offset")),
                x,
                (x_focus, enabled, step_end),
                (|text| ShadowOffset::parse(text).ok(), offset_range()),
                (offset_slider(), values[0]),
                move |x| send(TextSelectedEvent::ShadowXChanged(x)),
            ))
            .child(percent_field(
                (t!("shadow-y"), t!("y-offset")),
                y,
                (y_focus, enabled, step_end),
                (|text| ShadowOffset::parse(text).ok(), offset_range()),
                (offset_slider(), values[1]),
                move |y| send(TextSelectedEvent::ShadowYChanged(y)),
            ))
            .child(percent_field(
                (t!("shadow-blur"), t!("blur")),
                blur,
                (blur_focus, enabled, step_end),
                (|text| ShadowBlur::parse(text).ok(), blur_range()),
                (blur_slider(), values[2]),
                move |blur| send(TextSelectedEvent::ShadowBlurChanged(blur)),
            ))
            .child(
                rect()
                    .horizontal()
                    .cross_align(Alignment::Center)
                    .spacing(8.)
                    .child(label().width(Size::px(COLOR_NAME_WIDTH)).text(t!("color")))
                    .child(match (self.selected, is_on) {
                        (Some((_, shadow)), false) => {
                            inactive_swatch(t!("shadow-color"), shadow.color()).into_element()
                        }
                        _ => color_swatch(t!("shadow-color"), picker).into_element(),
                    })
                    .child(small_color_code_field(
                        t!("shadow-color-code"),
                        color,
                        (color_focus, shown, enabled),
                        move |color: RgbColor| send(TextSelectedEvent::ShadowColorChanged(color)),
                        move || color_focus.request_unfocus(),
                    )),
            )
    }
}

fn use_texts(shadow: Option<TextShadow>, focuses: [AccessibilityId; 4]) -> [State<String>; 4] {
    let [x, y, blur, color] = shadow.map_or_else(Default::default, |shadow| {
        [
            shadow.x().get().to_string(),
            shadow.y().get().to_string(),
            shadow.blur().get().to_string(),
            shadow.color().to_hex(),
        ]
    });
    let [x_focus, y_focus, blur_focus, color_focus] = focuses;
    [
        use_shown_text(x, x_focus),
        use_shown_text(y, y_focus),
        use_shown_text(blur, blur_focus),
        use_shown_text(color, color_focus),
    ]
}

fn percent_field<T: 'static>(
    (name, shown_name): (String, String),
    mut text: State<String>,
    (focus, enabled, step_end): (AccessibilityId, bool, StepEnd),
    (parse, range): (fn(&str) -> Option<T>, String),
    (slider, value): (SliderRange, i64),
    on_valid: impl Fn(T) + 'static,
) -> Rect {
    let on_valid = Rc::new(on_valid);
    let on_typed = on_valid.clone();
    let setter = WritableSetter::new(text, move |typed: String| {
        if *text.peek() == typed {
            return;
        }
        let value = parse(&typed);
        text.set(typed);
        if let Some(value) = value {
            on_typed(value);
        }
    });
    let on_slide = move |slid: f64| {
        if let Some(value) = parse(&slid.to_string()) {
            on_valid(value);
        }
    };
    let name_for_slider = name.clone();
    rect()
        .horizontal()
        .cross_align(Alignment::Center)
        .a11y_role(AccessibilityRole::Group)
        .a11y_alt(name)
        .child(label().width(Size::px(NAME_WIDTH)).text(shown_name))
        .child(
            number_field(
                setter,
                focus,
                slider,
                EventHandler::new(on_slide),
                |input| {
                    input
                        .enabled(enabled)
                        .theme_colors(input_colors(enabled))
                        .theme_layout(crate::size_field::small_input_layout())
                        .on_submit(move |_| focus.request_unfocus())
                        .width(Size::px(FIELD_WIDTH))
                },
            )
            .button_name(slider_button_name(&name_for_slider))
            .name(name_for_slider)
            .value(value as f64)
            .on_pre_key_down(is_field_key)
            .on_step_ended(step_end.handler())
            .enabled(enabled),
        )
        .child(label().margin((0., 0., 0., 6.)).text("%"))
        .child(label().margin((0., 0., 0., 8.)).text(range))
}

fn offset_slider() -> SliderRange {
    SliderRange::whole(i64::from(ShadowOffset::MIN), i64::from(ShadowOffset::MAX))
}

fn blur_slider() -> SliderRange {
    SliderRange::whole(i64::from(ShadowBlur::MIN), i64::from(ShadowBlur::MAX))
}

fn offset_range() -> String {
    format!("({}%-{}%)", ShadowOffset::MIN, ShadowOffset::MAX)
}

fn blur_range() -> String {
    format!("({}%-{}%)", ShadowBlur::MIN, ShadowBlur::MAX)
}
