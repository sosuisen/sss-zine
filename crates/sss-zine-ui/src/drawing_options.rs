use drawing_function_api::{Field, FieldType, Value};
use freya::prelude::*;
use sss_zine_core::{
    DrawingObject, DrawingPanel, DrawingSelectedEvent, Model, ObjectId, Selection,
};
use sss_zine_dispatcher::{Dispatcher, Store};

use crate::{FileDialogs, send_to_drawing, shown_text::use_shown_text, text_editor::is_field_key};

const OPTIONS: &str = "描画オプションパネル";

#[derive(Clone, Copy, PartialEq)]
pub(crate) struct DrawingTarget {
    pub(crate) store: State<Store>,
    pub(crate) dispatcher: State<Dispatcher>,
    pub(crate) dialogs: State<FileDialogs>,
}

impl DrawingTarget {
    fn send(self, id: ObjectId, event: DrawingSelectedEvent) {
        if self.store.peek().model().selection() != Selection::DrawingSelected(id) {
            return;
        }
        send_to_drawing(self.store, self.dispatcher, self.dialogs, event);
    }
}

pub(crate) fn drawing_options(model: &Model, target: DrawingTarget) -> Option<Rect> {
    let panel = model.drawing_panel()?;
    let drawing = model.selected_object()?.as_drawing()?;
    let (name, description) = title(model, drawing);
    Some(
        rect()
            .a11y_role(AccessibilityRole::Group)
            .a11y_alt(OPTIONS)
            .width(Size::fill())
            .height(Size::flex(1.))
            .background((38, 38, 38))
            .child(
                ScrollView::new()
                    .width(Size::fill())
                    .height(Size::fill())
                    .child(
                        rect()
                            .width(Size::fill())
                            .padding(8.)
                            .spacing(6.)
                            .child(label().font_weight(FontWeight::BOLD).text(name))
                            .maybe_child(
                                (!description.is_empty()).then(|| label().text(description)),
                            )
                            .children(inputs(drawing.id(), panel, target)),
                    ),
            ),
    )
}

fn title(model: &Model, drawing: &DrawingObject) -> (String, String) {
    let function = model
        .drawing_functions()
        .iter()
        .find(|function| function.plugin == drawing.plugin());
    match function {
        Some(function) => (
            function.menu_name().to_owned(),
            function
                .metadata
                .as_ref()
                .map(|metadata| metadata.description.clone())
                .unwrap_or_default(),
        ),
        None => (drawing.plugin().to_owned(), String::new()),
    }
}

fn inputs(id: ObjectId, panel: &DrawingPanel, target: DrawingTarget) -> Vec<Element> {
    let DrawingPanel::Fields(fields) = panel else {
        return Vec::new();
    };
    fields
        .fields
        .iter()
        .zip(&fields.values)
        .map(|(field, value)| {
            FieldInput {
                id,
                field: field.clone(),
                value: value.clone(),
                target,
            }
            .into_element()
        })
        .collect()
}

#[derive(PartialEq)]
struct FieldInput {
    id: ObjectId,
    field: Field,
    value: Value,
    target: DrawingTarget,
}

impl Component for FieldInput {
    fn render(&self) -> impl IntoElement {
        let focus = use_a11y();
        let mut text = use_shown_text(shown(&self.value), focus);
        let (id, target) = (self.id, self.target);
        let name = self.field.name.clone();
        let field_type = self.field.field_type.clone();
        let setter = WritableSetter::new(text, move |typed: String| {
            if *text.peek() == typed {
                return;
            }
            if let Some(value) = parse(&field_type, &typed) {
                target.send(
                    id,
                    DrawingSelectedEvent::ValueChanged {
                        name: name.clone(),
                        value,
                    },
                );
            }
            text.set(typed);
        });
        rect()
            .a11y_role(AccessibilityRole::Group)
            .a11y_alt(self.field.label.clone())
            .width(Size::fill())
            .spacing(4.)
            .child(label().text(self.field.label.clone()))
            .child(
                Input::new(setter)
                    .a11y_id(focus)
                    .on_pre_key_down(is_field_key)
                    .on_submit(move |_| focus.request_unfocus())
                    .width(Size::fill()),
            )
    }

    fn render_key(&self) -> DiffKey {
        DiffKey::from(&self.field.name)
    }
}

fn shown(value: &Value) -> String {
    match value {
        Value::Integer(value) => value.to_string(),
        Value::Float(value) => value.to_string(),
        Value::Choice(value) | Value::Color(value) => value.clone(),
        Value::Seed(value) => value.to_string(),
    }
}

fn parse(field_type: &FieldType, text: &str) -> Option<Value> {
    let value = match field_type {
        FieldType::Integer { .. } => Value::Integer(text.parse().ok()?),
        FieldType::Float { .. } => Value::Float(text.parse().ok()?),
        _ => return None,
    };
    field_type.accepts(&value).then_some(value)
}
