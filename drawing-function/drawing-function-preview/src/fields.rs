use std::hash::{BuildHasher, RandomState};

use color_picker::{ColorPanel, ColorPickerTexts, HoverLook, Hoverable, TextField, pointed_button};
use drawing_function_api::{Field, FieldType, Localized, localized_text};
use drawing_function_sdk::Color as PluginColor;
use freya::prelude::*;
use number_slider::{NumberField, SliderRange};

pub(crate) const ERROR_COLOR: (u8, u8, u8) = (200, 30, 30);
const SPACING: f32 = 4.;
const RANGE_SPACING: f32 = 8.;
const RANGE_SIZE: f32 = 13.;
const RANGE_COLOR: (u8, u8, u8) = (110, 110, 110);
const COLOR_ENTRY_WIDTH: f32 = 140.;
const SEED_ENTRY_WIDTH: f32 = 110.;
const NUMBER_ENTRY_WIDTH: f32 = 140.;
const ROW_HEIGHT: f32 = 28.;
const SHOWN_ROWS: usize = 6;
const CURRENT_ROW_COLOR: (u8, u8, u8) = (210, 230, 255);
const HOVERED_CURRENT_ROW_COLOR: Color = Color::from_rgb(180, 210, 250);
const BORDER_COLOR: (u8, u8, u8) = (150, 150, 150);

/// Returns the text of `texts` in `language`, or an empty text when there is none.
pub(crate) fn text_in(texts: &[Localized], language: &str) -> String {
    localized_text(texts, language)
        .unwrap_or_default()
        .to_owned()
}

#[derive(PartialEq)]
pub(crate) struct FieldView {
    pub(crate) field: Field,
    pub(crate) index: usize,
    pub(crate) texts: State<Vec<String>>,
    pub(crate) message: Option<String>,
    pub(crate) language: &'static str,
}

impl Component for FieldView {
    fn render(&self) -> impl IntoElement {
        let (index, mut texts) = (self.index, self.texts);
        let mut shown = use_state(|| texts.peek()[index].clone());
        let input_id = use_hook(AccessibilityId::new_unique);
        let mut put = move |text: String| {
            if *shown.peek() != text {
                shown.set(text.clone());
                texts.write()[index] = text;
            }
        };
        let entry = Input::new(WritableSetter::new(shown, put));
        let control = match &self.field.field_type {
            FieldType::Integer { .. } | FieldType::Float { .. } => {
                let label = text_in(&self.field.label, self.language);
                number(
                    &self.field.field_type,
                    (entry, input_id),
                    label,
                    &shown.read(),
                    put,
                )
            }
            FieldType::Choice { items, .. } => {
                let rows: Vec<(String, String)> = items
                    .iter()
                    .map(|item| (item.value.clone(), text_in(&item.label, self.language)))
                    .collect();
                choice(&rows, &shown.read(), put)
            }
            FieldType::Color { .. } => line(
                entry.width(Size::px(COLOR_ENTRY_WIDTH)),
                picker(&shown.read(), put),
            ),
            FieldType::Seed { .. } => line(
                entry.width(Size::px(SEED_ENTRY_WIDTH)),
                pointed_button()
                    .on_press(move |_| put(random_seed().to_string()))
                    .child("Random"),
            ),
        };

        rect()
            .width(Size::fill())
            .spacing(SPACING)
            .a11y_role(AccessibilityRole::Group)
            .a11y_alt(text_in(&self.field.label, self.language))
            .child(
                rect()
                    .horizontal()
                    .width(Size::fill())
                    .content(Content::Flex)
                    .cross_align(Alignment::Center)
                    .spacing(RANGE_SPACING)
                    .child(
                        label()
                            .width(Size::flex(1.))
                            .text(text_in(&self.field.label, self.language)),
                    )
                    .map(self.field.field_type.range_text(), |el, range| {
                        el.child(label().color(RANGE_COLOR).font_size(RANGE_SIZE).text(range))
                    }),
            )
            .child(control)
            .map(self.message.clone(), |el, message| {
                el.child(label().color(ERROR_COLOR).text(message))
            })
    }
}

fn number(
    field_type: &FieldType,
    (entry, input_id): (Input, AccessibilityId),
    label: String,
    text: &str,
    put: impl FnMut(String) + Copy + 'static,
) -> Element {
    let Some(span) = field_type.slider_span() else {
        return TextField::new(entry.width(Size::fill())).into_element();
    };
    let is_integer = matches!(field_type, FieldType::Integer { .. });
    NumberField::new(
        entry.width(Size::px(NUMBER_ENTRY_WIDTH)),
        input_id,
        SliderRange {
            min: span.min,
            max: span.max,
            step: span.step,
        },
        EventHandler::new(move |slid: f64| {
            let mut put = put;
            put(if is_integer {
                format!("{}", slid.round() as i64)
            } else {
                slid.to_string()
            });
        }),
    )
    .button_name(format!("{label} slider"))
    .name(label)
    .value(text.trim().parse().unwrap_or(span.min))
    .into_element()
}

fn line(entry: Input, beside: impl IntoElement) -> Element {
    rect()
        .horizontal()
        .width(Size::fill())
        .cross_align(Alignment::Center)
        .spacing(SPACING)
        .child(TextField::new(entry))
        .child(beside)
        .into_element()
}

fn picker(text: &str, mut put: impl FnMut(String) + 'static) -> Rect {
    let shown = PluginColor::parse(text).map_or(Color::TRANSPARENT, |color| {
        Color::from_rgb(color.red, color.green, color.blue)
    });
    rect()
        .border(Border::new().fill(BORDER_COLOR).width(1.))
        .corner_radius(4.)
        .child(
            ColorPanel::new(shown, color_picker_texts(), move |picked: Color| {
                put(format!(
                    "{:02x}{:02x}{:02x}",
                    picked.r(),
                    picked.g(),
                    picked.b()
                ));
            })
            .without_eyedropper(),
        )
}

fn color_picker_texts() -> ColorPickerTexts {
    ColorPickerTexts {
        panel: "Color picker".to_owned(),
        saturation_and_value: "Saturation and value".to_owned(),
        hue: "Hue".to_owned(),
        sliders: ["R", "G", "B"].map(|channel| format!("{channel} slider")),
        eyedropper: "Eyedropper".to_owned(),
        history: "Color history".to_owned(),
        history_color: "History color".to_owned(),
    }
}

/// Returns the list of `rows`: the value and the label of each row.
pub(crate) fn choice(
    rows: &[(String, String)],
    current: &str,
    put: impl FnMut(String) + Copy + 'static,
) -> Element {
    let count = rows.len();
    let rows = rows.iter().map(|(value, text)| {
        let key = value.clone();
        let is_current = value == current;
        let value = value.clone();
        let mut put = put;
        let look = if is_current {
            HoverLook::Background(HOVERED_CURRENT_ROW_COLOR)
        } else {
            HoverLook::Button
        };
        Hoverable::new(
            rect()
                .width(Size::fill())
                .height(Size::px(ROW_HEIGHT))
                .padding((0., 8.))
                .main_align(Alignment::Center)
                .maybe(is_current, |el| el.background(CURRENT_ROW_COLOR))
                .on_press(move |_| put(value.clone()))
                .child(label().text(text.clone())),
        )
        .look(look)
        .key(key)
        .into_element()
    });
    ScrollView::new()
        .width(Size::fill())
        .height(Size::px(ROW_HEIGHT * count.min(SHOWN_ROWS) as f32))
        .children(rows)
        .into_element()
}

fn random_seed() -> u32 {
    RandomState::new().hash_one(0) as u32
}
