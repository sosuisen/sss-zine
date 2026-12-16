use drawing_function_api::{Field, SvgProblem, UsageProblem};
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
///
/// It is the root of a window: it keeps the texts of the entries. Call it with the same
/// `plugin` each time the window is rendered.
#[must_use]
pub fn screen(plugin: &Plugin) -> impl IntoElement + use<> {
    let texts = use_state(|| plugin.texts());
    let size = use_state(|| (0., 0.));
    let drawn = use_memo({
        let plugin = plugin.clone();
        move || plugin.draw(&texts.read())
    });
    let outcome = drawn.read();

    rect()
        .horizontal()
        .content(Content::Flex)
        .width(Size::fill())
        .height(Size::fill())
        .background(Color::WHITE)
        .color(Color::BLACK)
        .child(picture_place(&outcome, &plugin.fields, size))
        .child(column(plugin, texts, &outcome))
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
                    el.child(label().color(ERROR_COLOR).text(format!(
                        "The app refuses these fields: {}",
                        usage_text(problem)
                    )))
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

fn usage_text(problem: UsageProblem) -> &'static str {
    match problem {
        UsageProblem::PluginVersion => "the plugin version is 0.",
        UsageProblem::FieldName => "a field name is empty, or two fields have the same name.",
        UsageProblem::FieldLabel => "a field label is empty.",
        UsageProblem::Range => "a minimum is above its maximum.",
        UsageProblem::NotFinite => "a limit or a default of a float field is not finite.",
        UsageProblem::ChoiceItems => {
            "a choice has no item, or an item has an empty or repeated value, or an empty label."
        }
        UsageProblem::Default => "a default value does not fit its own field.",
        UsageProblem::Limit => "there are too many fields or items, or a text is too long.",
    }
}

fn problems(outcome: &Outcome, fields: &[Field]) -> Vec<String> {
    match outcome {
        Outcome::Picture { .. } | Outcome::Unread(_) => Vec::new(),
        Outcome::Invalid(errors) => errors
            .iter()
            .filter(|error| fields.iter().all(|field| field.name != error.name))
            .map(|error| {
                if error.name.is_empty() {
                    error.message.clone()
                } else {
                    format!("{}: {}", error.name, error.message)
                }
            })
            .collect(),
        Outcome::Errors => vec![
            "The app refuses these validation errors: there is none, there are more than 64, or a text is longer than 1024 bytes."
                .to_owned(),
        ],
        Outcome::Svg(problem) => vec![
            match problem {
                SvgProblem::TooLong => "The app refuses this SVG: it is longer than the limit.",
                SvgProblem::TooDeep => {
                    "The app refuses this SVG: its elements are nested deeper than the limit."
                }
                SvgProblem::TooMuchToDraw => {
                    "The app refuses this SVG: it has more to draw than the limit."
                }
                SvgProblem::Unreadable => {
                    "The app refuses this SVG: it cannot be read, or its root has no plain width and height."
                }
            }
            .to_owned(),
        ],
        Outcome::Panic(message) => vec![
            "The drawing function panicked:".to_owned(),
            Some(message)
                .filter(|message| !message.is_empty())
                .map_or_else(|| "(no message)".to_owned(), Clone::clone),
        ],
    }
}

fn picture_place(
    outcome: &Outcome,
    fields: &[Field],
    mut size: State<(f32, f32)>,
) -> impl IntoElement {
    let (width, height) = size();
    let scale = *Platform::get().current_window().scale_factor.read() as f32;
    let pixels = |length: f32| (length * scale).ceil() as u32;
    let is_sized = width.min(height) >= 1.;
    let picture = match outcome {
        Outcome::Picture { svg, .. } => draw_svg(svg, (pixels(width), pixels(height))),
        _ => None,
    };
    let cannot_draw = matches!(outcome, Outcome::Picture { .. } if is_sized && picture.is_none());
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
            problems(outcome, fields)
                .into_iter()
                .map(|problem| problem_label(&problem).into_element()),
        )
}

fn problem_label(text: &str) -> Rect {
    rect()
        .width(Size::fill())
        .padding((PADDING, PADDING, 0., PADDING))
        .child(
            label()
                .width(Size::fill())
                .color(ERROR_COLOR)
                .text(text.to_owned()),
        )
}
