use color_picker::{is_field_key, use_shown_text};
use freya::{i18n::t, prelude::*};
use sss_zine_core::{DrawingSelectedEvent, Object, SelectedEvent};
use sss_zine_dispatcher::{Dispatcher, Store};

use crate::{
    FileDialogs,
    sample_width::{FIELD_SIDE_PADDING, hidden_label, widest_sample_space},
    send_to_drawing,
};

pub(crate) const SMALL_FONT_SIZE: f32 = 12.;
const SMALL_FIELD_PADDING: (f32, f32) = (1., FIELD_SIDE_PADDING);

#[derive(Clone, Copy, PartialEq)]
pub(crate) enum Side {
    Width,
    Height,
}

impl Side {
    fn name(self) -> String {
        match self {
            Self::Width => t!("object-width"),
            Self::Height => t!("object-height"),
        }
    }

    fn label(self) -> &'static str {
        match self {
            Self::Width => "W:",
            Self::Height => "H:",
        }
    }

    fn of(self, object: &Object) -> f64 {
        match self {
            Self::Width => object.width(),
            Self::Height => object.height(),
        }
    }
}

pub(crate) fn small_input_layout() -> InputLayoutThemePartial {
    let (vertical, side) = SMALL_FIELD_PADDING;
    InputLayoutThemePartial::default().padding(Gaps::new(vertical, side, vertical, side))
}

fn parsed_length(text: &str) -> Option<f64> {
    text.trim()
        .parse::<f64>()
        .ok()
        .filter(|length| length.is_finite() && *length > 0.)
}

#[derive(PartialEq)]
pub(crate) struct SizeField {
    pub(crate) side: Side,
    pub(crate) shown: Option<String>,
    pub(crate) focus: AccessibilityId,
    pub(crate) store: State<Store>,
    pub(crate) dispatcher: State<Dispatcher>,
    pub(crate) dialogs: State<FileDialogs>,
}

impl SizeField {
    pub(crate) fn new(
        side: Side,
        selected: Option<&Object>,
        focus: AccessibilityId,
        (store, dispatcher, dialogs): (State<Store>, State<Dispatcher>, State<FileDialogs>),
    ) -> Self {
        Self {
            side,
            shown: selected.map(|object| side.of(object).to_string()),
            focus,
            store,
            dispatcher,
            dialogs,
        }
    }
}

fn give_size(
    side: Side,
    length: f64,
    (mut store, dispatcher, dialogs): (State<Store>, State<Dispatcher>, State<FileDialogs>),
) {
    let Some((from, is_drawing)) = store.peek().model().selected_object().map(|object| {
        (
            (object.width(), object.height()),
            object.as_drawing().is_some(),
        )
    }) else {
        return;
    };
    let (width, height) = match side {
        Side::Width => (length, from.1),
        Side::Height => (from.0, length),
    };
    if let Some(mut selected) = dispatcher.peek().selected(&mut store.write()) {
        selected.dispatch(SelectedEvent::SizeChanged { width, height });
    }
    if is_drawing {
        send_to_drawing(
            store,
            dispatcher,
            dialogs,
            DrawingSelectedEvent::ResizeEnded { from },
        );
    }
}

impl Component for SizeField {
    fn render(&self) -> impl IntoElement {
        let mut field = use_shown_text(self.shown.clone().unwrap_or_default(), self.focus);
        let mut typed = use_state(|| None::<String>);
        let (side, focus) = (self.side, self.focus);
        let states = (self.store, self.dispatcher, self.dialogs);
        let is_focused = use_focus(focus)().is_focused();
        use_side_effect_with_deps(&is_focused, move |is_focused| {
            if !*is_focused
                && let Some(length) = typed.write().take().as_deref().and_then(parsed_length)
            {
                give_size(side, length, states);
            }
        });
        let width = use_state(|| 0.);
        let label_width = use_state(|| 0.);
        let label_samples =
            [Side::Width, Side::Height].map(|sample| hidden_label(sample.label()).into_element());
        let samples = ["99999.99".to_owned()]
            .into_iter()
            .map(|sample| hidden_label(sample).into_element());
        let setter = WritableSetter::new(field, move |text: String| {
            if *field.peek() == text {
                return;
            }
            typed.set(Some(text.clone()));
            field.set(text);
        });

        rect()
            .horizontal()
            .spacing(4.)
            .cross_align(Alignment::Center)
            .a11y_role(AccessibilityRole::Group)
            .a11y_alt(side.name())
            .child(
                rect()
                    .child(widest_sample_space(label_width, 0., label_samples))
                    .child(
                        rect()
                            .width(Size::px(*label_width.read()))
                            .child(label().text(side.label())),
                    ),
            )
            .child(
                rect()
                    .child(widest_sample_space(width, FIELD_SIDE_PADDING, samples))
                    .child(
                        Input::new(setter)
                            .a11y_id(focus)
                            .on_pre_key_down(is_field_key)
                            .enabled(self.shown.is_some())
                            .theme_layout(small_input_layout())
                            .on_submit(move |_| focus.request_unfocus())
                            .width(Size::px(*width.read())),
                    ),
            )
            .child(label().text("px"))
    }
}
