use drawing_function_api::{ChoiceItem, Field, FieldType, Value};
use freya::prelude::*;
use sss_zine_core::{
    DrawFailure, DrawingObject, DrawingPanel, DrawingSelectedEvent, Model, ObjectId, Selection,
};
use sss_zine_dispatcher::{Dispatcher, Store};

use crate::{
    FileDialogs,
    floating_dialog::{Closing, DialogPlace, FieldFocuses, floating_dialog},
    object_options::ObjectOptions,
    objects::SELECTION_COLOR,
    random_number, send_to_drawing,
    shown_text::use_shown_text,
    text_editor::is_field_key,
};

const TITLE: &str = "描画オプション";
const WIDTH: f32 = 300.;
const FIRST_POSITION: (f32, f32) = (320., 120.);
const RANDOM: &str = "ランダム";
const ROW_HEIGHT: f32 = 28.;
const SHOWN_ROWS: usize = 6;
const RANGE_SPACING: f32 = 8.;
const RANGE_SIZE: f32 = 13.;
const RANGE_COLOR: (u8, u8, u8) = (110, 110, 110);
const COULD_NOT_DRAW: &str = "描けませんでした";
const MISSING: &str = "プラグインが見つかりません";
const UNUSABLE: &str = "使えないプラグインです";
const INCOMPATIBLE: &str = "互換性がありません";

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

#[derive(Clone, Copy, PartialEq)]
pub(crate) struct DrawingOptionsPlace {
    position: State<(f32, f32)>,
}

impl DrawingOptionsPlace {
    pub(crate) fn new() -> Self {
        Self {
            position: use_state(|| FIRST_POSITION),
        }
    }
}

#[derive(PartialEq)]
pub(crate) struct DrawingOptionsDialog {
    pub(crate) target: DrawingTarget,
    pub(crate) options: ObjectOptions,
    pub(crate) place: DrawingOptionsPlace,
    pub(crate) is_covered: bool,
}

impl Component for DrawingOptionsDialog {
    fn render(&self) -> impl IntoElement {
        let grab = use_state(|| None);
        let fields = use_hook(FieldFocuses::default);
        let mut content_height = use_state(|| f32::MAX);
        let target = self.target;
        let store_ref = target.store.read();
        let model = store_ref.model();
        let place = DialogPlace {
            position: self.place.position,
            grab,
            width: WIDTH,
        };
        floating_dialog(
            TITLE,
            place,
            Closing {
                options: self.options,
                store: target.store,
                is_covered: self.is_covered,
                fields: fields.clone(),
            },
        )
        .child(
            ScrollView::new()
                .width(Size::fill())
                .height(Size::px(content_height.read().min(place.body_height())))
                .maybe_child(content(model, target, &fields).map(|content| {
                    content.on_sized(move |event: Event<SizedEventData>| {
                        content_height.set_if_modified(event.area.height());
                    })
                })),
        )
    }
}

fn content(model: &Model, target: DrawingTarget, fields: &FieldFocuses) -> Option<Rect> {
    let panel = model.drawing_panel()?;
    let drawing = model.selected_object()?.as_drawing()?;
    let (name, description) = title(model, drawing);
    Some(
        rect()
            .width(Size::fill())
            .padding(8.)
            .spacing(6.)
            .child(label().font_weight(FontWeight::BOLD).text(name))
            .maybe_child((!description.is_empty()).then(|| label().text(description)))
            .maybe_child(reason(panel).map(|reason| label().text(reason)))
            .children(panel_errors(panel))
            .children(inputs(drawing.id(), panel, target, fields)),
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

fn inputs(
    id: ObjectId,
    panel: &DrawingPanel,
    target: DrawingTarget,
    focuses: &FieldFocuses,
) -> Vec<Element> {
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
                errors: errors_of(fields.failure.as_ref(), &field.name),
                target,
                focuses: focuses.clone(),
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
    errors: Vec<String>,
    target: DrawingTarget,
    focuses: FieldFocuses,
}

impl Component for FieldInput {
    fn render(&self) -> impl IntoElement {
        let focus = use_a11y();
        self.focuses.add(focus);
        let mut text = use_shown_text(shown(&self.value), focus);
        let sender = self.sender();
        let field_type = self.field.field_type.clone();
        let typed_sender = sender.clone();
        let setter = WritableSetter::new(text, move |typed: String| {
            if *text.peek() == typed {
                return;
            }
            if let Some(value) = parse(&field_type, &typed) {
                typed_sender.send(value);
            }
            text.set(typed);
        });
        let is_seed = matches!(self.field.field_type, FieldType::Seed { .. });
        let input: Element = match &self.field.field_type {
            FieldType::Choice { items, .. } => choice(items, &self.value, &sender).into_element(),
            FieldType::Color { .. } => {
                color(self.id, &self.field.label, &self.value, sender.clone()).into_element()
            }
            _ => Input::new(setter)
                .a11y_id(focus)
                .on_pre_key_down(is_field_key)
                .on_submit(move |_| focus.request_unfocus())
                .width(Size::fill())
                .into_element(),
        };
        rect()
            .a11y_role(AccessibilityRole::Group)
            .a11y_alt(self.field.label.clone())
            .width(Size::fill())
            .spacing(4.)
            .child(label_row(&self.field))
            .child(input)
            .maybe_child(is_seed.then(|| random_button(sender)))
            .children(self.errors.iter().map(|message| error_label(message)))
    }
}

fn label_row(field: &Field) -> Rect {
    rect()
        .horizontal()
        .width(Size::fill())
        .content(Content::Flex)
        .cross_align(Alignment::Center)
        .spacing(RANGE_SPACING)
        .child(label().width(Size::flex(1.)).text(field.label.clone()))
        .maybe_child(
            field
                .field_type
                .range_text()
                .map(|range| label().color(RANGE_COLOR).font_size(RANGE_SIZE).text(range)),
        )
}

impl FieldInput {
    fn sender(&self) -> ValueSender {
        ValueSender {
            id: self.id,
            name: self.field.name.clone(),
            target: self.target,
        }
    }
}

#[derive(Clone)]
struct ValueSender {
    id: ObjectId,
    name: String,
    target: DrawingTarget,
}

impl ValueSender {
    fn send(&self, value: Value) {
        self.target.send(
            self.id,
            DrawingSelectedEvent::ValueChanged {
                name: self.name.clone(),
                value,
            },
        );
    }
}

fn choice(items: &[ChoiceItem], value: &Value, sender: &ValueSender) -> ScrollView {
    let current = match value {
        Value::Choice(current) => current.as_str(),
        _ => "",
    };
    let rows = items.iter().map(|item| {
        let sender = sender.clone();
        let value = item.value.clone();
        let is_current = item.value == current;
        rect()
            .key(item.value.clone())
            .a11y_role(AccessibilityRole::ListBoxOption)
            .a11y_alt(item.label.clone())
            .a11y_focusable(true)
            .a11y_builder(move |node| node.set_selected(is_current))
            .width(Size::fill())
            .height(Size::px(ROW_HEIGHT))
            .padding((0., 8.))
            .main_align(Alignment::Center)
            .maybe(is_current, |row| row.background(SELECTION_COLOR))
            .on_press(move |_| sender.send(Value::Choice(value.clone())))
            .child(label().text(item.label.clone()))
            .into_element()
    });
    ScrollView::new()
        .width(Size::fill())
        .height(Size::px(ROW_HEIGHT * items.len().min(SHOWN_ROWS) as f32))
        .children(rows)
}

fn reason(panel: &DrawingPanel) -> Option<&'static str> {
    match panel {
        DrawingPanel::Missing => Some(MISSING),
        DrawingPanel::Unusable => Some(UNUSABLE),
        DrawingPanel::Incompatible => Some(INCOMPATIBLE),
        DrawingPanel::Fields(_) => None,
    }
}

fn panel_errors(panel: &DrawingPanel) -> Vec<Element> {
    let DrawingPanel::Fields(fields) = panel else {
        return Vec::new();
    };
    match &fields.failure {
        Some(DrawFailure::Invalid(errors)) => errors
            .iter()
            .filter(|error| !fields.fields.iter().any(|field| field.name == error.name))
            .map(|error| error_label(&error.message))
            .collect(),
        Some(DrawFailure::Failed) => vec![error_label(COULD_NOT_DRAW)],
        None => Vec::new(),
    }
}

fn errors_of(failure: Option<&DrawFailure>, name: &str) -> Vec<String> {
    let Some(DrawFailure::Invalid(errors)) = failure else {
        return Vec::new();
    };
    errors
        .iter()
        .filter(|error| error.name == name)
        .map(|error| error.message.clone())
        .collect()
}

fn error_label(message: &str) -> Element {
    label()
        .color((255, 120, 120))
        .width(Size::fill())
        .text(message.to_owned())
        .into_element()
}

fn random_button(sender: ValueSender) -> Button {
    Button::new()
        .on_press(move |_| sender.send(Value::Seed(random_number())))
        .child(RANDOM)
}

fn color(id: ObjectId, name: &str, value: &Value, sender: ValueSender) -> Rect {
    let code = match value {
        Value::Color(code) => code.clone(),
        _ => String::new(),
    };
    let opacity = code.get(6..8).unwrap_or("FF").to_owned();
    let shown = code
        .get(..6)
        .and_then(|rgb| u32::from_str_radix(rgb, 16).ok())
        .map_or(Color::WHITE, |rgb| {
            let [_, red, green, blue] = rgb.to_be_bytes();
            Color::from_rgb(red, green, blue)
        });
    rect()
        .a11y_role(AccessibilityRole::Button)
        .a11y_alt(name.to_owned())
        .child(
            ColorPicker::new(move |picked: Color| {
                sender.send(Value::Color(format!(
                    "{:02X}{:02X}{:02X}{opacity}",
                    picked.r(),
                    picked.g(),
                    picked.b()
                )));
            })
            .value(shown)
            .key(id),
        )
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
        FieldType::Seed { .. } => Value::Seed(text.parse().ok()?),
        _ => return None,
    };
    field_type.accepts(&value).then_some(value)
}
