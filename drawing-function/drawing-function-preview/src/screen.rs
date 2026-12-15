use drawing_function_api::{ChoiceItem, Field, SvgProblem, SvgSize, UsageProblem};
use freya::prelude::*;

use crate::{
    fields::{ERROR_COLOR, FieldView, choice},
    model::{Outcome, Plugin},
    picture::draw_svg,
};

const COLUMN_WIDTH: f32 = 240.;
const PADDING: f32 = 12.;
const SPACING: f32 = 12.;
const NAME_SIZE: f32 = 18.;
const UNREAD: &str = "Not a value of this field.";
const FRAME_MARGIN: f32 = 12.;
const GROUND_COLOR: (u8, u8, u8) = (232, 232, 232);
const FRAME_LINE_COLOR: (u8, u8, u8) = (120, 120, 120);
const KEEP: &str = "Keep the ratio";
const STRETCH: &str = "Stretch to the window";

/// Returns the screen of the preview of `plugin`.
///
/// It is the root of a window: it keeps the texts of the entries. Call it with the same
/// `plugin` each time the window is rendered.
#[must_use]
pub fn screen(plugin: &Plugin) -> impl IntoElement + use<> {
    let texts = use_state(|| plugin.texts());
    let size = use_state(|| (0., 0.));
    let keeps_ratio = use_state(|| true);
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
        .child(picture_place(&outcome, &plugin.fields, size, keeps_ratio()))
        .child(column(plugin, texts, keeps_ratio, &outcome))
}

fn column(
    plugin: &Plugin,
    texts: State<Vec<String>>,
    keeps_ratio: State<bool>,
    outcome: &Outcome,
) -> impl IntoElement {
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
                .child(frame_choice(keeps_ratio))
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

fn frame_choice(mut keeps_ratio: State<bool>) -> impl IntoElement {
    let labels = [(true, KEEP), (false, STRETCH)].map(|(keeps, text)| ChoiceItem {
        value: keeps.to_string(),
        label: text.to_owned(),
    });
    rect()
        .width(Size::fill())
        .a11y_role(AccessibilityRole::Group)
        .a11y_alt("Frame")
        .child(choice(&labels, &keeps_ratio().to_string(), move |value| {
            keeps_ratio.set_if_modified(value == true.to_string());
        }))
}

fn frame_size(place: (f32, f32), svg: SvgSize, keeps_ratio: bool) -> (f32, f32) {
    let room = (
        (place.0 - 2. * FRAME_MARGIN).max(0.),
        (place.1 - 2. * FRAME_MARGIN).max(0.),
    );
    if !keeps_ratio {
        return room;
    }
    let (width, height) = (svg.width as f32, svg.height as f32);
    let scale = (room.0 / width).min(room.1 / height);
    (width * scale, height * scale)
}

fn picture_place(
    outcome: &Outcome,
    fields: &[Field],
    mut size: State<(f32, f32)>,
    keeps_ratio: bool,
) -> impl IntoElement {
    let scale = *Platform::get().current_window().scale_factor.read() as f32;
    let pixels = |length: f32| (length * scale).ceil() as u32;
    let frame = match outcome {
        Outcome::Picture {
            svg,
            size: svg_size,
        } => {
            let (width, height) = frame_size(size(), *svg_size, keeps_ratio);
            let picture = draw_svg(svg, (pixels(width), pixels(height)));
            Some((width, height, picture))
        }
        _ => None,
    };
    let cannot_draw = matches!(&frame, Some((width, height, None)) if width.min(*height) >= 1.);
    rect()
        .width(Size::flex(1.))
        .height(Size::fill())
        .background(GROUND_COLOR)
        .on_sized(move |event: Event<SizedEventData>| {
            size.set_if_modified((event.area.width(), event.area.height()));
        })
        .map(
            frame.and_then(|(width, height, picture)| Some((width, height, picture?))),
            |el, (width, height, picture)| {
                el.child(
                    rect()
                        .width(Size::fill())
                        .height(Size::fill())
                        .center()
                        .child(
                            rect()
                                .width(Size::px(width))
                                .height(Size::px(height))
                                .background(Color::WHITE)
                                .border(
                                    Border::new()
                                        .fill(FRAME_LINE_COLOR)
                                        .width(1.)
                                        .alignment(BorderAlignment::Outer),
                                )
                                .child(
                                    image(picture)
                                        .a11y_role(AccessibilityRole::Image)
                                        .a11y_alt("Picture")
                                        .width(Size::fill())
                                        .height(Size::fill())
                                        .aspect_ratio(AspectRatio::None),
                                ),
                        ),
                )
            },
        )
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
