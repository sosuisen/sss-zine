use color_picker::use_shown_text;
use freya::{i18n::t, prelude::*};
use sss_zine_core::SelectedEvent;
use sss_zine_dispatcher::{Dispatcher, Store};
use sss_zine_document::{Object, ObjectId, Opacity, Rotation};

use crate::{
    dropdown::Release,
    number_field::{NumberField, SliderRange},
    sample_width::{FIELD_SIDE_PADDING, hidden_label, widest_sample_space},
    size_field::{Typed, field_key_cancelling_on_escape, small_input_layout, take_typed},
    step_end::StepEnd,
    theme::input_colors,
};

const TENTHS: i32 = 10;

#[derive(Clone, Copy, PartialEq)]
pub(crate) enum LookValue {
    Opacity,
    Angle,
}

impl LookValue {
    fn name(self) -> String {
        match self {
            Self::Opacity => t!("opacity"),
            Self::Angle => t!("angle"),
        }
    }

    fn unit(self) -> &'static str {
        match self {
            Self::Opacity => "%",
            Self::Angle => "°",
        }
    }

    fn is_in_toolbar(self) -> bool {
        matches!(self, Self::Angle)
    }

    fn widest_samples(self) -> Vec<String> {
        match self {
            Self::Opacity => vec!["100".to_owned()],
            Self::Angle => ('0'..='9')
                .map(|digit| format!("-1{digit}{digit}.{digit}"))
                .collect(),
        }
    }

    fn slider_range(self) -> SliderRange {
        match self {
            Self::Opacity => SliderRange::whole(i64::from(Opacity::MIN), i64::from(Opacity::MAX)),
            Self::Angle => SliderRange::whole(
                i64::from(Rotation::MIN / TENTHS),
                i64::from(Rotation::MAX / TENTHS),
            ),
        }
    }

    fn slider_value(self, object: &Object) -> i64 {
        match self {
            Self::Opacity => i64::from(object.opacity().get()),
            Self::Angle => object.rotation().degrees().round() as i64,
        }
    }

    fn shown(self, object: &Object) -> String {
        match self {
            Self::Opacity => object.opacity().get().to_string(),
            Self::Angle => object.rotation().degrees().to_string(),
        }
    }

    fn event(self, text: &str) -> Option<SelectedEvent> {
        match self {
            Self::Opacity => Opacity::parse(text).ok().map(SelectedEvent::OpacityChanged),
            Self::Angle => Rotation::parse(text)
                .ok()
                .map(SelectedEvent::RotationChanged),
        }
    }
}

#[derive(PartialEq)]
pub(crate) struct LookField {
    value: LookValue,
    selected: Option<(ObjectId, String, i64)>,
    focus: AccessibilityId,
    is_modal: bool,
    store: State<Store>,
    dispatcher: State<Dispatcher>,
}

impl LookField {
    pub(crate) fn new(
        value: LookValue,
        selected: Option<&Object>,
        (focus, is_modal): (AccessibilityId, bool),
        (store, dispatcher): (State<Store>, State<Dispatcher>),
    ) -> Self {
        Self {
            value,
            selected: selected
                .map(|object| (object.id(), value.shown(object), value.slider_value(object))),
            focus,
            is_modal,
            store,
            dispatcher,
        }
    }
}

impl Component for LookField {
    fn render(&self) -> impl IntoElement {
        let shown = self
            .selected
            .as_ref()
            .map(|(_, shown, _)| shown.clone())
            .unwrap_or_default();
        let mut field = use_shown_text(shown, self.focus);
        let is_selected = self.selected.is_some();
        let (mut store, dispatcher) = (self.store, self.dispatcher);
        let (value, focus) = (self.value, self.focus);
        let mut typed: Typed = use_state(|| None);
        let id = self.selected.as_ref().map(|(id, _, _)| *id);
        let slid = self.selected.as_ref().map_or(0, |(_, _, slid)| *slid);
        let is_focused = use_focus(focus)().is_focused();
        let step_end = StepEnd::new(store, dispatcher);
        let mut was_focused = use_state(|| false);
        use_side_effect_with_deps(&is_focused, move |is_focused| {
            if *is_focused {
                was_focused.set(true);
                return;
            }
            let typed = take_typed(typed, store);
            let has_ended = typed.is_some() || *was_focused.peek();
            was_focused.set_if_modified(false);
            if let Some(event) = typed.and_then(|text| value.event(&text))
                && let Some(mut selected) = dispatcher.peek().selected(&mut store.write())
            {
                selected.dispatch(event);
            }
            if has_ended {
                step_end.send_after_a_field();
            }
        });
        let width = use_state(|| 0.);
        let samples = value
            .widest_samples()
            .into_iter()
            .map(|sample| hidden_label(sample).into_element());
        let setter = WritableSetter::new(field, move |text: String| {
            if *field.peek() == text {
                return;
            }
            if value.is_in_toolbar() {
                typed.set(id.map(|id| (id, text.clone())));
            } else if let Some(event) = value.event(&text)
                && let Some(mut selected) = dispatcher.peek().selected(&mut store.write())
            {
                selected.dispatch(event);
            }
            field.set(text);
        });
        let mut input = Input::new(setter)
            .a11y_id(focus)
            .on_pre_key_down(field_key_cancelling_on_escape(typed, focus))
            .enabled(is_selected)
            .theme_colors(input_colors(is_selected))
            .on_submit(move |_| focus.request_unfocus())
            .width(Size::px(*width.read()));
        let spacing = if value.is_in_toolbar() {
            input = input.theme_layout(small_input_layout());
            4.
        } else {
            8.
        };

        let field = NumberField {
            input,
            name: value.name(),
            range: value.slider_range(),
            value: slid as f64,
            on_slide: EventHandler::new(move |slid: f64| {
                if let Some(event) = value.event(&slid.to_string())
                    && let Some(mut selected) = dispatcher.peek().selected(&mut store.write())
                {
                    selected.dispatch(event);
                }
            }),
            release: Release::Unfocus,
            enabled: is_selected,
            is_blocked: self.is_modal,
        };

        rect()
            .horizontal()
            .spacing(spacing)
            .cross_align(Alignment::Center)
            .a11y_role(AccessibilityRole::Group)
            .a11y_alt(value.name())
            .child(
                rect()
                    .child(widest_sample_space(width, FIELD_SIDE_PADDING, samples))
                    .child(field),
            )
            .child(label().text(value.unit()))
    }
}
