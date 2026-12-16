use freya::prelude::*;
use sss_zine_core::{ObjectId, RgbColor, ShadowBlur, ShadowOffset, TextSelectedEvent, TextShadow};
use sss_zine_dispatcher::{Dispatcher, Store};

use crate::{
    color_code::color_code_field_when,
    rgb::{color_of, rgb_of},
    shown_text::use_shown_text,
    text_editor::is_field_key,
    text_target::TextTarget,
};

const X: (&str, &str) = ("影の横のずれ", "横のずれ");
const Y: (&str, &str) = ("影の縦のずれ", "縦のずれ");
const BLUR: (&str, &str) = ("影のぼかし", "ぼかし");
const COLOR: &str = "影の色のコード";
const SHADOW_COLOR: &str = "影の色";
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
        let x = use_shown_text(
            shadow
                .map(|shadow| shadow.x().get().to_string())
                .unwrap_or_default(),
            x_focus,
        );
        let y = use_shown_text(
            shadow
                .map(|shadow| shadow.y().get().to_string())
                .unwrap_or_default(),
            y_focus,
        );
        let blur = use_shown_text(
            shadow
                .map(|shadow| shadow.blur().get().to_string())
                .unwrap_or_default(),
            blur_focus,
        );
        let color = use_shown_text(
            shadow
                .map(|shadow| shadow.color().to_hex())
                .unwrap_or_default(),
            color_focus,
        );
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
        let mut code = color;
        let picker = self.selected.map(|(id, shadow)| {
            ColorPicker::new(move |picked: Color| {
                let picked = rgb_of(picked);
                code.set(picked.to_hex());
                send(TextSelectedEvent::ShadowColorChanged(picked));
            })
            .value(color_of(shadow.color()))
            .key(id)
        });

        rect()
            .spacing(6.)
            .child(percent_field(
                X,
                x,
                (x_focus, enabled),
                (|text| ShadowOffset::parse(text).ok(), offset_range()),
                move |x| send(TextSelectedEvent::ShadowXChanged(x)),
            ))
            .child(percent_field(
                Y,
                y,
                (y_focus, enabled),
                (|text| ShadowOffset::parse(text).ok(), offset_range()),
                move |y| send(TextSelectedEvent::ShadowYChanged(y)),
            ))
            .child(percent_field(
                BLUR,
                blur,
                (blur_focus, enabled),
                (|text| ShadowBlur::parse(text).ok(), blur_range()),
                move |blur| send(TextSelectedEvent::ShadowBlurChanged(blur)),
            ))
            .child(
                rect()
                    .horizontal()
                    .cross_align(Alignment::Center)
                    .spacing(8.)
                    .child(label().width(Size::px(NAME_WIDTH - 8.)).text("色"))
                    .child(
                        TooltipContainer::new(Tooltip::new_text(SHADOW_COLOR)).child(
                            rect()
                                .a11y_role(AccessibilityRole::Button)
                                .a11y_alt(SHADOW_COLOR)
                                .child(match picker {
                                    Some(picker) => picker.into_element(),
                                    None => empty_swatch().into_element(),
                                }),
                        ),
                    )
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

fn percent_field<T: 'static>(
    (name, shown_name): (&'static str, &'static str),
    mut text: State<String>,
    (focus, enabled): (AccessibilityId, bool),
    (parse, range): (fn(&str) -> Option<T>, String),
    on_valid: impl Fn(T) + 'static,
) -> Rect {
    let setter = WritableSetter::new(text, move |typed: String| {
        if *text.peek() == typed {
            return;
        }
        let value = parse(&typed);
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
                .on_pre_key_down(is_field_key)
                .on_submit(move |_| focus.request_unfocus())
                .width(Size::px(FIELD_WIDTH)),
        )
        .child(label().margin((0., 0., 0., 6.)).text("%"))
        .child(label().margin((0., 0., 0., 8.)).text(range))
}

fn empty_swatch() -> Rect {
    rect()
        .width(Size::px(40.))
        .height(Size::px(24.))
        .corner_radius(4.)
        .border(
            Border::new()
                .fill((200, 200, 200))
                .width(1.)
                .alignment(BorderAlignment::Inner),
        )
}

fn offset_range() -> String {
    format!("({}%-{}%)", ShadowOffset::MIN, ShadowOffset::MAX)
}

fn blur_range() -> String {
    format!("({}%-{}%)", ShadowBlur::MIN, ShadowBlur::MAX)
}
