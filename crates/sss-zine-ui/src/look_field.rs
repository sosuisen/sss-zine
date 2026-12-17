use freya::prelude::*;
use sss_zine_core::{Object, ObjectId, Opacity, Rotation, SelectedEvent};
use sss_zine_dispatcher::{Dispatcher, Store};

use crate::{
    sample_width::{FIELD_SIDE_PADDING, hidden_label, widest_sample_space},
    shown_text::use_shown_text,
    text_editor::is_field_key,
};

#[derive(Clone, Copy, PartialEq)]
pub(crate) enum LookValue {
    Opacity,
    Angle,
}

impl LookValue {
    fn name(self) -> &'static str {
        match self {
            Self::Opacity => "不透明度",
            Self::Angle => "角度",
        }
    }

    fn unit(self) -> &'static str {
        match self {
            Self::Opacity => "%",
            Self::Angle => "°",
        }
    }

    fn widest_samples(self) -> Vec<String> {
        match self {
            Self::Opacity => vec!["100".to_owned()],
            Self::Angle => ('0'..='9')
                .map(|digit| format!("-1{digit}{digit}.{digit}"))
                .collect(),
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
    selected: Option<(ObjectId, String)>,
    focus: AccessibilityId,
    store: State<Store>,
    dispatcher: State<Dispatcher>,
}

impl LookField {
    pub(crate) fn new(
        value: LookValue,
        selected: Option<&Object>,
        focus: AccessibilityId,
        (store, dispatcher): (State<Store>, State<Dispatcher>),
    ) -> Self {
        Self {
            value,
            selected: selected.map(|object| (object.id(), value.shown(object))),
            focus,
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
            .map(|(_, shown)| shown.clone())
            .unwrap_or_default();
        let mut field = use_shown_text(shown, self.focus);
        let is_selected = self.selected.is_some();
        let (mut store, dispatcher) = (self.store, self.dispatcher);
        let (value, focus) = (self.value, self.focus);
        let width = use_state(|| 0.);
        let samples = value
            .widest_samples()
            .into_iter()
            .map(|sample| hidden_label(sample).into_element());
        let setter = WritableSetter::new(field, move |text: String| {
            if *field.peek() == text {
                return;
            }
            if let Some(event) = value.event(&text)
                && let Some(mut selected) = dispatcher.peek().selected(&mut store.write())
            {
                selected.dispatch(event);
            }
            field.set(text);
        });

        rect()
            .horizontal()
            .spacing(8.)
            .cross_align(Alignment::Center)
            .a11y_role(AccessibilityRole::Group)
            .a11y_alt(value.name())
            .child(
                rect()
                    .child(widest_sample_space(width, FIELD_SIDE_PADDING, samples))
                    .child(
                        Input::new(setter)
                            .a11y_id(focus)
                            .on_pre_key_down(is_field_key)
                            .enabled(is_selected)
                            .on_submit(move |_| focus.request_unfocus())
                            .width(Size::px(*width.read())),
                    ),
            )
            .child(label().text(value.unit()))
    }
}
