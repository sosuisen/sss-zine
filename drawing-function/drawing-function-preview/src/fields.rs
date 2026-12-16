use std::hash::{BuildHasher, RandomState};

use drawing_function_api::{ChoiceItem, Field, FieldType};
use drawing_function_sdk::Color as PluginColor;
use freya::prelude::*;

pub(crate) const ERROR_COLOR: (u8, u8, u8) = (200, 30, 30);
const SPACING: f32 = 4.;
const RANGE_SPACING: f32 = 8.;
const RANGE_SIZE: f32 = 13.;
const RANGE_COLOR: (u8, u8, u8) = (110, 110, 110);
const OPAQUE: u8 = 0xff;
const COLOR_ENTRY_WIDTH: f32 = 140.;
const SEED_ENTRY_WIDTH: f32 = 110.;
const ROW_HEIGHT: f32 = 28.;
const SHOWN_ROWS: usize = 6;
const CURRENT_ROW_COLOR: (u8, u8, u8) = (210, 230, 255);
const BORDER_COLOR: (u8, u8, u8) = (150, 150, 150);

#[derive(PartialEq)]
pub(crate) struct FieldView {
    pub(crate) field: Field,
    pub(crate) index: usize,
    pub(crate) texts: State<Vec<String>>,
    pub(crate) message: Option<String>,
}

impl Component for FieldView {
    fn render(&self) -> impl IntoElement {
        let (index, mut texts) = (self.index, self.texts);
        let mut shown = use_state(|| texts.peek()[index].clone());
        let mut put = move |text: String| {
            if *shown.peek() != text {
                shown.set(text.clone());
                texts.write()[index] = text;
            }
        };
        let mut typed = use_state(|| 0_u32);
        let entry = Input::new(WritableSetter::new(shown, move |text: String| {
            if *shown.peek() != text {
                *typed.write() += 1;
            }
            put(text);
        }));
        let control = match &self.field.field_type {
            FieldType::Integer { .. } | FieldType::Float { .. } => {
                entry.width(Size::fill()).into_element()
            }
            FieldType::Choice { items, .. } => choice(items, &shown.read(), put),
            FieldType::Color { .. } => line(
                entry.width(Size::px(COLOR_ENTRY_WIDTH)),
                picker(&shown.read(), typed(), put),
            ),
            FieldType::Seed { .. } => line(
                entry.width(Size::px(SEED_ENTRY_WIDTH)),
                Button::new()
                    .on_press(move |_| put(random_seed().to_string()))
                    .child("Random"),
            ),
        };

        rect()
            .width(Size::fill())
            .spacing(SPACING)
            .a11y_role(AccessibilityRole::Group)
            .a11y_alt(self.field.label.clone())
            .child(
                rect()
                    .horizontal()
                    .width(Size::fill())
                    .content(Content::Flex)
                    .cross_align(Alignment::Center)
                    .spacing(RANGE_SPACING)
                    .child(label().width(Size::flex(1.)).text(self.field.label.clone()))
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

fn line(entry: Input, beside: impl IntoElement) -> Element {
    rect()
        .horizontal()
        .width(Size::fill())
        .cross_align(Alignment::Center)
        .spacing(SPACING)
        .child(entry)
        .child(beside)
        .into_element()
}

fn picker(text: &str, typed: u32, mut put: impl FnMut(String) + 'static) -> Rect {
    let color = PluginColor::parse(text);
    let opacity = color.map_or(OPAQUE, |color| color.opacity);
    let shown = color.map_or(Color::TRANSPARENT, |color| {
        Color::from_argb(color.opacity, color.red, color.green, color.blue)
    });
    rect()
        .border(Border::new().fill(BORDER_COLOR).width(1.))
        .corner_radius(4.)
        .child(
            ColorPicker::new(move |picked: Color| {
                put(format!(
                    "{:02x}{:02x}{:02x}{opacity:02x}",
                    picked.r(),
                    picked.g(),
                    picked.b()
                ));
            })
            .value(shown)
            .key(typed),
        )
}

pub(crate) fn choice(
    items: &[ChoiceItem],
    current: &str,
    put: impl FnMut(String) + Copy + 'static,
) -> Element {
    let rows = items.iter().map(|item| {
        let value = item.value.clone();
        let mut put = put;
        rect()
            .key(item.value.clone())
            .width(Size::fill())
            .height(Size::px(ROW_HEIGHT))
            .padding((0., 8.))
            .main_align(Alignment::Center)
            .maybe(item.value == current, |el| el.background(CURRENT_ROW_COLOR))
            .on_press(move |_| put(value.clone()))
            .child(label().text(item.label.clone()))
            .into_element()
    });
    ScrollView::new()
        .width(Size::fill())
        .height(Size::px(ROW_HEIGHT * items.len().min(SHOWN_ROWS) as f32))
        .children(rows)
        .into_element()
}

fn random_seed() -> u32 {
    RandomState::new().hash_one(0) as u32
}
