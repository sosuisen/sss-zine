use color_picker::{is_field_key, use_shown_text};
use freya::{i18n::t, prelude::*};
use sss_zine_core::{DrawingSelectedEvent, SelectedEvent};
use sss_zine_dispatcher::{Dispatcher, Store};
use sss_zine_document::{Object, ObjectId};

use crate::{
    FileDialogs,
    fields::text_field,
    sample_width::{FIELD_SIDE_PADDING, hidden_label, widest_sample_space},
    send_to_drawing,
    theme::input_colors,
};

const MIN_SIDE: f64 = 10.;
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

pub(crate) type Typed = State<Option<(ObjectId, String)>>;

pub(crate) fn take_typed(mut typed: Typed, store: State<Store>) -> Option<String> {
    let (id, text) = typed.write().take()?;
    let selected = store.peek().model().selected_object().map(Object::id);
    (selected == Some(id)).then_some(text)
}

pub(crate) fn field_key_cancelling_on_escape(
    typed: Typed,
    focus: AccessibilityId,
) -> impl Fn(Event<KeyboardEventData>) -> bool {
    move |event| {
        if event.key == Key::Named(NamedKey::Escape) {
            let mut typed = typed;
            typed.set(None);
            focus.request_unfocus();
        }
        is_field_key(event)
    }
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
    pub(crate) shown: Option<(ObjectId, String)>,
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
            shown: selected.map(|object| (object.id(), side.of(object).to_string())),
            focus,
            store,
            dispatcher,
            dialogs,
        }
    }
}

pub(crate) fn can_keep_ratio(object: &Object) -> bool {
    object.as_text().is_none()
}

fn sized(side: Side, length: f64, from: (f64, f64), keeps_ratio: bool) -> (f64, f64) {
    if !keeps_ratio {
        return match side {
            Side::Width => (length, from.1),
            Side::Height => (from.0, length),
        };
    }
    let scale = match side {
        Side::Width => length / from.0,
        Side::Height => length / from.1,
    };
    let scale = scale.max(MIN_SIDE / from.0.min(from.1));
    (from.0 * scale, from.1 * scale)
}

fn give_size(
    side: Side,
    length: f64,
    (mut store, dispatcher, dialogs): (State<Store>, State<Dispatcher>, State<FileDialogs>),
) {
    let Some((from, is_drawing, keeps_ratio)) = ({
        let store = store.peek();
        let model = store.model();
        model.selected_object().map(|object| {
            (
                (object.width(), object.height()),
                object.as_drawing().is_some(),
                model.keeps_ratio() && can_keep_ratio(object),
            )
        })
    }) else {
        return;
    };
    let (width, height) = sized(side, length, from, keeps_ratio);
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
        let shown = self.shown.as_ref().map(|(_, text)| text.clone());
        let mut field = use_shown_text(shown.unwrap_or_default(), self.focus);
        let mut typed: Typed = use_state(|| None);
        let id = self.shown.as_ref().map(|(id, _)| *id);
        let store = self.store;
        let (side, focus) = (self.side, self.focus);
        let states = (self.store, self.dispatcher, self.dialogs);
        let is_focused = use_focus(focus)().is_focused();
        use_side_effect_with_deps(&is_focused, move |is_focused| {
            if !*is_focused
                && let Some(length) = take_typed(typed, store).as_deref().and_then(parsed_length)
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
            typed.set(id.map(|id| (id, text.clone())));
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
                    .child(text_field(setter, |input| {
                        input
                            .a11y_id(focus)
                            .on_pre_key_down(field_key_cancelling_on_escape(typed, focus))
                            .enabled(self.shown.is_some())
                            .theme_colors(input_colors(self.shown.is_some()))
                            .theme_layout(small_input_layout())
                            .on_submit(move |_| focus.request_unfocus())
                            .width(Size::px(*width.read()))
                    })),
            )
            .child(label().text("px"))
    }
}
