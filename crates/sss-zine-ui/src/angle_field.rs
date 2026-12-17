use freya::prelude::*;
use sss_zine_core::{ObjectId, Rotation, SelectedEvent};
use sss_zine_dispatcher::{Dispatcher, Store};

use crate::{shown_text::use_shown_text, text_editor::is_field_key};

const ANGLE: &str = "角度";
const FIELD_WIDTH: f32 = 72.;

#[derive(PartialEq)]
pub(crate) struct AngleField {
    pub(crate) selected: Option<(ObjectId, Rotation)>,
    pub(crate) focus: AccessibilityId,
    pub(crate) store: State<Store>,
    pub(crate) dispatcher: State<Dispatcher>,
}

impl Component for AngleField {
    fn render(&self) -> impl IntoElement {
        let shown = self
            .selected
            .map(|(_, rotation)| rotation.degrees().to_string())
            .unwrap_or_default();
        let mut field = use_shown_text(shown, self.focus);
        let is_selected = self.selected.is_some();
        let (mut store, dispatcher) = (self.store, self.dispatcher);
        let focus = self.focus;
        let setter = WritableSetter::new(field, move |text: String| {
            if *field.peek() == text {
                return;
            }
            if let Ok(rotation) = Rotation::parse(&text)
                && let Some(mut selected) = dispatcher.peek().selected(&mut store.write())
            {
                selected.dispatch(SelectedEvent::RotationChanged(rotation));
            }
            field.set(text);
        });

        rect()
            .horizontal()
            .spacing(8.)
            .cross_align(Alignment::Center)
            .a11y_role(AccessibilityRole::Group)
            .a11y_alt(ANGLE)
            .child(
                Input::new(setter)
                    .a11y_id(focus)
                    .on_pre_key_down(is_field_key)
                    .enabled(is_selected)
                    .on_submit(move |_| focus.request_unfocus())
                    .width(Size::px(FIELD_WIDTH)),
            )
            .child(label().text("°"))
    }
}
