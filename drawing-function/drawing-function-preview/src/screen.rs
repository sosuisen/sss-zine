use drawing_function_api::SvgProblem;
use freya::prelude::*;

use crate::{
    fields::{ERROR_COLOR, FieldView},
    model::{Outcome, Plugin},
    picture::draw_svg,
};

const COLUMN_WIDTH: f32 = 240.;
const PADDING: f32 = 12.;
const SPACING: f32 = 12.;
const NAME_SIZE: f32 = 18.;
const UNREAD: &str = "Not a value of this field.";

/// Returns the screen of the preview of `plugin`.
#[must_use]
pub fn screen(plugin: Plugin) -> impl IntoElement {
    Preview { plugin }
}

#[derive(PartialEq)]
struct Preview {
    plugin: Plugin,
}

impl Component for Preview {
    fn render(&self) -> impl IntoElement {
        let plugin = self.plugin.clone();
        let texts = use_state(|| plugin.texts());
        let size = use_state(|| (0., 0.));
        let outcome = plugin.draw(&texts.read());

        rect()
            .horizontal()
            .width(Size::fill())
            .height(Size::fill())
            .background(Color::WHITE)
            .color(Color::BLACK)
            .child(column(&plugin, texts, &outcome))
            .child(picture_place(&outcome, size))
    }
}

fn column(plugin: &Plugin, texts: State<Vec<String>>, outcome: &Outcome) -> impl IntoElement {
    let message = |name: &str| match outcome {
        Outcome::Unread(names) => names
            .iter()
            .any(|unread| unread == name)
            .then(|| UNREAD.to_owned()),
        Outcome::Invalid(errors) => {
            let messages: Vec<&str> = errors
                .iter()
                .filter(|error| error.name == name)
                .map(|error| &*error.message)
                .collect();
            (!messages.is_empty()).then(|| messages.join("\n"))
        }
        _ => None,
    };
    ScrollView::new()
        .width(Size::px(COLUMN_WIDTH))
        .height(Size::fill())
        .child(
            rect()
                .width(Size::fill())
                .padding(PADDING)
                .spacing(SPACING)
                .child(
                    label()
                        .text(plugin.name)
                        .font_size(NAME_SIZE)
                        .font_weight(FontWeight::BOLD),
                )
                .child(label().text(plugin.description))
                .map(plugin.problem, |el, problem| {
                    el.child(
                        label()
                            .color(ERROR_COLOR)
                            .text(format!("The app refuses these fields: {problem:?}")),
                    )
                })
                .children(plugin.fields.iter().enumerate().map(|(index, field)| {
                    FieldView {
                        field: field.clone(),
                        index,
                        texts,
                        message: message(&field.name),
                    }
                    .into_element()
                })),
        )
}

fn problems(outcome: &Outcome) -> Vec<String> {
    match outcome {
        Outcome::Picture { .. } | Outcome::Unread(_) => Vec::new(),
        Outcome::Invalid(errors) => errors
            .iter()
            .filter(|error| error.name.is_empty())
            .map(|error| error.message.clone())
            .collect(),
        Outcome::Svg(problem) => vec![
            match problem {
                SvgProblem::TooLong => "The app refuses this SVG: it is longer than the limit.",
                SvgProblem::TooDeep => {
                    "The app refuses this SVG: its elements are nested deeper than the limit."
                }
                SvgProblem::Unreadable => {
                    "The app refuses this SVG: it cannot be read, or its root has no plain width and height."
                }
            }
            .to_owned(),
        ],
        Outcome::Panic(message) => vec![
            "The drawing function panicked:".to_owned(),
            message.clone(),
        ],
    }
}

fn picture_place(outcome: &Outcome, mut size: State<(f32, f32)>) -> impl IntoElement {
    let (width, height) = size();
    let scale = *Platform::get().current_window().scale_factor.read() as f32;
    let pixels = |length: f32| (length * scale).ceil() as u32;
    let picture = match outcome {
        Outcome::Picture { svg, .. } if width >= 1. && height >= 1. => {
            draw_svg(svg, (pixels(width), pixels(height)))
        }
        _ => None,
    };
    let cannot_draw =
        matches!(outcome, Outcome::Picture { .. }) && picture.is_none() && width >= 1.;
    rect()
        .width(Size::flex(1.))
        .height(Size::fill())
        .on_sized(move |event: Event<SizedEventData>| {
            size.set_if_modified((event.area.width(), event.area.height()));
        })
        .map(picture, |el, picture| {
            el.child(
                image(picture)
                    .a11y_role(AccessibilityRole::Image)
                    .a11y_alt("Picture")
                    .width(Size::fill())
                    .height(Size::fill())
                    .aspect_ratio(AspectRatio::None),
            )
        })
        .maybe(cannot_draw, |el| {
            el.child(problem_label("The app cannot draw this SVG."))
        })
        .children(
            problems(outcome)
                .into_iter()
                .map(|problem| problem_label(&problem).into_element()),
        )
}

fn problem_label(text: &str) -> Label {
    label()
        .margin((PADDING, PADDING, 0., PADDING))
        .color(ERROR_COLOR)
        .text(text.to_owned())
}
