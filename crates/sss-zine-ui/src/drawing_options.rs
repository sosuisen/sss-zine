use color_picker::{HoverLook, Hoverable, is_field_key, lighter, pointed_button, use_shown_text};
use drawing_function_api::{
    ChoiceItem, Field, FieldType, Localized, SliderSpan, Value, localized_text,
};
use freya::{i18n::t, prelude::*};
use sss_zine_core::{
    DrawFailure, DrawingPanel, DrawingSelectedEvent, FloatingDialog, Model, Selection,
};
use sss_zine_dispatcher::{Dispatcher, Store};
use sss_zine_document::{DrawingObject, ObjectId, RgbColor};

use number_slider::SliderRange;

use crate::{
    FileDialogs,
    color_swatch::{SWATCH_CORNER_RADIUS, SWATCH_SIZE, swatch_edge},
    drawing_menu::drawing_name,
    fields::{color_panel, number_field, text_field},
    floating_dialog::{DialogPlace, KeptPlace, floating_dialog},
    language::slider_button_name,
    object_options::ObjectOptions,
    random_number,
    rgb::{color_of, rgb_of},
    send_to_drawing,
    size_field::{SMALL_FONT_SIZE, small_input_layout},
    step_end::StepEnd,
    theme::colors,
};

const WIDTH: f32 = 264.;
const ROW_HEIGHT: f32 = 20.;
const FIELD_WIDTH: f32 = 82.;
const SHOWN_ROWS: usize = 6;
const SCROLL_SLACK: f32 = 0.5;
const RANGE_SPACING: f32 = 8.;
const RANGE_GAP: &str = "   ";
const SMALL_BUTTON_PADDING: (f32, f32) = (1., 6.);
const RANGE_SIZE: f32 = 11.;

/// Returns the text of `texts` in `language`, or an empty text when there is none.
pub(crate) fn text_in(texts: &[Localized], language: &str) -> String {
    localized_text(texts, language)
        .unwrap_or_default()
        .to_owned()
}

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

    fn step_end(self) -> StepEnd {
        StepEnd::new(self.store, self.dispatcher)
    }
}

#[derive(Clone, Copy, PartialEq)]
pub(crate) struct DrawingOptionsPlace {
    position: KeptPlace,
}

impl DrawingOptionsPlace {
    pub(crate) fn new(store: State<Store>, dispatcher: State<Dispatcher>) -> Self {
        Self {
            position: KeptPlace::use_new(FloatingDialog::DrawingOptions, store, dispatcher),
        }
    }
}

#[derive(PartialEq)]
pub(crate) struct DrawingOptionsDialog {
    pub(crate) target: DrawingTarget,
    pub(crate) options: ObjectOptions,
    pub(crate) place: DrawingOptionsPlace,
    pub(crate) is_modal: bool,
}

impl Component for DrawingOptionsDialog {
    fn render(&self) -> impl IntoElement {
        let place =
            DialogPlace::use_place(self.place.position, WIDTH, self.options.first_place(WIDTH));
        let target = self.target;
        let store_ref = target.store.read();
        let model = store_ref.model();
        floating_dialog(
            t!("drawing-options"),
            place,
            self.options,
            rect().maybe_child(content(model, target, self.is_modal)),
        )
    }
}

fn content(model: &Model, target: DrawingTarget, is_modal: bool) -> Option<Rect> {
    let panel = model.drawing_panel()?;
    let language = model.language().tag();
    let drawing = model.selected_object()?.as_drawing()?;
    let (name, description) = title(model, drawing);
    Some(
        rect()
            .width(Size::fill())
            .padding(8.)
            .spacing(6.)
            .font_size(SMALL_FONT_SIZE)
            .child(label().font_weight(FontWeight::BOLD).text(name))
            .maybe_child((!description.is_empty()).then(|| label().text(description)))
            .maybe_child(reason(panel).map(|reason| label().text(reason)))
            .children(panel_errors(panel, language))
            .children(inputs(drawing.id(), panel, target, (language, is_modal))),
    )
}

fn title(model: &Model, drawing: &DrawingObject) -> (String, String) {
    let description = model
        .drawing_function_of(drawing)
        .map(|function| function.description(model.language().tag()).to_owned())
        .unwrap_or_default();
    (drawing_name(model, drawing), description)
}

fn inputs(
    id: ObjectId,
    panel: &DrawingPanel,
    target: DrawingTarget,
    (language, is_modal): (&'static str, bool),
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
                errors: errors_of(fields.failure.as_ref(), &field.name, language),
                target,
                language,
                is_modal,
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
    language: &'static str,
    is_modal: bool,
}

impl Component for FieldInput {
    fn render(&self) -> impl IntoElement {
        let focus = use_a11y();
        let mut text = use_shown_text(shown(&self.value), focus);
        self.target
            .step_end()
            .use_on_blur([focus], self.value.clone());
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
        let name = text_in(&self.field.label, self.language);
        let (beside, below): (Option<Element>, Option<Element>) = match &self.field.field_type {
            FieldType::Choice { items, .. } => (
                None,
                Some(choice(items, &self.value, &sender, self.language)),
            ),
            FieldType::Color { .. } => (
                Some(
                    color((self.id, self.is_modal), &name, &self.value, sender.clone())
                        .into_element(),
                ),
                None,
            ),
            _ => (
                Some(number_input(
                    (setter, focus),
                    (&self.field.field_type, &self.value, &name),
                    sender.clone(),
                    self.is_modal,
                )),
                None,
            ),
        };
        rect()
            .a11y_role(AccessibilityRole::Group)
            .a11y_alt(name.clone())
            .width(Size::fill())
            .spacing(4.)
            .child(
                label_row(&self.field, name)
                    .maybe_child(beside)
                    .maybe_child(is_seed.then(|| random_button(sender))),
            )
            .maybe_child(below)
            .children(self.errors.iter().map(|message| error_label(message)))
    }
}

fn label_row(field: &Field, name: String) -> Rect {
    let shown = match field.field_type.range_text() {
        Some(range) => paragraph()
            .width(Size::flex(1.))
            .span(Span::new(name))
            .span(
                Span::new(format!("{RANGE_GAP}{range}"))
                    .color(colors().text_secondary)
                    .font_size(RANGE_SIZE),
            )
            .into_element(),
        None => label().width(Size::flex(1.)).text(name).into_element(),
    };
    rect()
        .horizontal()
        .width(Size::fill())
        .content(Content::Flex)
        .cross_align(Alignment::Center)
        .spacing(RANGE_SPACING)
        .child(shown)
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

    fn send_as_one_step(&self, value: Value) {
        self.send(value);
        self.target.step_end().send();
    }
}

fn choice(items: &[ChoiceItem], value: &Value, sender: &ValueSender, language: &str) -> Element {
    let current = match value {
        Value::Choice(current) => current.as_str(),
        _ => "",
    };
    let rows = items.iter().map(|item| {
        let sender = sender.clone();
        let value = item.value.clone();
        let is_current = item.value == current;
        let text = text_in(&item.label, language);
        let look = if is_current {
            HoverLook::Background(lighter(colors().surface_primary))
        } else {
            HoverLook::Button
        };
        Hoverable::new(
            rect()
                .a11y_role(AccessibilityRole::ListBoxOption)
                .a11y_alt(text.clone())
                .a11y_focusable(true)
                .a11y_builder(move |node| node.set_selected(is_current))
                .width(Size::fill())
                .height(Size::px(ROW_HEIGHT))
                .padding((0., 8.))
                .main_align(Alignment::Center)
                .maybe(is_current, |row| row.background(colors().surface_primary))
                .on_press(move |_| sender.send_as_one_step(Value::Choice(value.clone())))
                .child(label().text(text)),
        )
        .look(look)
        .key(item.value.clone())
        .into_element()
    });
    let list = if items.len() <= SHOWN_ROWS {
        rect().width(Size::fill()).children(rows).into_element()
    } else {
        ScrollView::new()
            .scroll_with_arrows(false)
            .width(Size::fill())
            .height(Size::px(ROW_HEIGHT * SHOWN_ROWS as f32))
            .children(rows)
            .child(rect().height(Size::px(SCROLL_SLACK)))
            .into_element()
    };
    rect()
        .width(Size::fill())
        .background(colors().surface_tertiary)
        .child(list)
        .into_element()
}

fn reason(panel: &DrawingPanel) -> Option<String> {
    match panel {
        DrawingPanel::Missing => Some(t!("plugin-missing")),
        DrawingPanel::Unusable => Some(t!("plugin-unusable-short")),
        DrawingPanel::Incompatible => Some(t!("plugin-incompatible")),
        DrawingPanel::Fields(_) => None,
    }
}

fn panel_errors(panel: &DrawingPanel, language: &str) -> Vec<Element> {
    let DrawingPanel::Fields(fields) = panel else {
        return Vec::new();
    };
    match &fields.failure {
        Some(DrawFailure::Invalid(errors)) => errors
            .iter()
            .filter(|error| !fields.fields.iter().any(|field| field.name == error.name))
            .map(|error| error_label(&text_in(&error.message, language)))
            .collect(),
        Some(DrawFailure::Failed) => vec![error_label(&t!("could-not-draw"))],
        None => Vec::new(),
    }
}

fn errors_of(failure: Option<&DrawFailure>, name: &str, language: &str) -> Vec<String> {
    let Some(DrawFailure::Invalid(errors)) = failure else {
        return Vec::new();
    };
    errors
        .iter()
        .filter(|error| error.name == name)
        .map(|error| text_in(&error.message, language))
        .collect()
}

fn error_label(message: &str) -> Element {
    label()
        .color(colors().error)
        .width(Size::fill())
        .text(message.to_owned())
        .into_element()
}

fn random_button(sender: ValueSender) -> Button {
    let (vertical, side) = SMALL_BUTTON_PADDING;
    pointed_button()
        .theme_layout(
            ButtonLayoutThemePartial::default().padding(Gaps::new(vertical, side, vertical, side)),
        )
        .on_press(move |_| sender.send_as_one_step(Value::Seed(random_number())))
        .child(t!("random"))
}

fn color(key: (ObjectId, bool), name: &str, value: &Value, sender: ValueSender) -> Rect {
    let shown = match value {
        Value::Color(code) => RgbColor::parse(code).ok(),
        _ => None,
    }
    .unwrap_or(RgbColor::WHITE);
    let step_end = sender.target.step_end();
    rect()
        .a11y_role(AccessibilityRole::Button)
        .a11y_alt(name.to_owned())
        .corner_radius(SWATCH_CORNER_RADIUS)
        .border(swatch_edge())
        .child(
            color_panel(color_of(shown), move |picked: Color| {
                let picked = rgb_of(picked);
                sender.send(Value::Color(picked.to_hex()[1..].to_uppercase()));
            })
            .on_settle(move |()| step_end.send())
            .swatch_size(SWATCH_SIZE)
            .key(key),
        )
}

fn number_input(
    (setter, focus): (WritableSetter<String>, AccessibilityId),
    (field_type, value, name): (&FieldType, &Value, &str),
    sender: ValueSender,
    is_modal: bool,
) -> Element {
    let dress = move |input: Input| {
        input
            .theme_layout(small_input_layout())
            .on_submit(move |_| focus.request_unfocus())
            .width(Size::px(FIELD_WIDTH))
    };
    let Some(range) = slider_of(field_type) else {
        return text_field(setter, |input| {
            dress(input).a11y_id(focus).on_pre_key_down(is_field_key)
        })
        .into_element();
    };
    let value = match value {
        Value::Integer(value) => f64::from(*value),
        Value::Float(value) => *value,
        _ => range.min,
    };
    let field_type = field_type.clone();
    let step_end = sender.target.step_end();
    number_field(
        setter,
        focus,
        range,
        EventHandler::new(move |slid: f64| {
            if let Some(value) = slid_value(&field_type, slid) {
                sender.send(value);
            }
        }),
        dress,
    )
    .name(name.to_owned())
    .button_name(slider_button_name(name))
    .value(value)
    .on_pre_key_down(is_field_key)
    .on_step_ended(step_end.handler())
    .blocked(is_modal)
    .into_element()
}

fn slider_of(field_type: &FieldType) -> Option<SliderRange> {
    field_type
        .slider_span()
        .map(|SliderSpan { min, max, step }| SliderRange { min, max, step })
}

fn slid_value(field_type: &FieldType, slid: f64) -> Option<Value> {
    let value = match field_type {
        FieldType::Integer { .. } => Value::Integer(slid as i32),
        _ => Value::Float(slid),
    };
    field_type.accepts(&value).then_some(value)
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
