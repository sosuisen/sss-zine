use color_picker::ColorHistory;
use drawing_function_api::{ChoiceItem, Field, FrameSize, SvgProblem, UsageProblem, limits};
use freya::prelude::*;

use crate::{
    export::Exporter,
    export_row::ExportRow,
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
const HANDLE_SIZE: f32 = 8.;
const HANDLE_COLOR: (u8, u8, u8) = (255, 255, 255);
const HANDLE_LINE_COLOR: (u8, u8, u8) = (0, 120, 255);

/// Returns the screen of the preview of `plugin`.
///
/// It is the root of a window: it keeps the texts of the entries. Call it with the same
/// `plugin` and the same `exporter` each time the window is rendered.
///
/// With an `exporter`, the screen has the export row above the name of the plugin.
#[must_use]
pub fn screen(plugin: &Plugin, exporter: Option<&Exporter>) -> impl IntoElement + use<> {
    let texts = use_state(|| plugin.texts());
    ColorHistory::use_in_memory().provide();
    let size = use_state(|| (0., 0.));
    let keeps_ratio = use_state(|| true);
    let drawn = use_memo({
        let plugin = plugin.clone();
        move || {
            let frame = (!keeps_ratio()).then(|| stretched_frame_size(size(), scale()));
            plugin.draw(&texts.read(), frame)
        }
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
        .child(column(plugin, exporter, texts, keeps_ratio, &outcome))
}

fn column(
    plugin: &Plugin,
    exporter: Option<&Exporter>,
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
                .map(exporter.cloned(), |el, exporter| {
                    el.child(ExportRow { exporter })
                })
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

struct Frame {
    left: f32,
    top: f32,
    width: f32,
    height: f32,
    pixels: (u32, u32),
}

fn scale() -> f32 {
    *Platform::get().current_window().scale_factor.read() as f32
}

fn stretched_frame_size(place: (f32, f32), scale: f32) -> FrameSize {
    let side = |length: f32| {
        ((f64::from(length) * 100.).round() / 100.)
            .clamp(limits::FRAME_SIZE_MIN, limits::FRAME_SIZE_MAX)
    };
    let (width, height) =
        frame(place, None, scale).map_or((1., 1.), |frame| (frame.width, frame.height));
    FrameSize::new(side(width), side(height)).expect("a side within the limits of a frame")
}

/// Returns the frame of the picture in `place`: with the `ratio` of the SVG, or filling the
/// place without one.
fn frame(place: (f32, f32), ratio: Option<f64>, scale: f32) -> Option<Frame> {
    let scale = f64::from(scale);
    let pixels = |length: f32| (f64::from(length) * scale).floor();
    let place = (pixels(place.0), pixels(place.1));
    let margin = (f64::from(FRAME_MARGIN) * scale).round();
    let room = (place.0 - 2. * margin, place.1 - 2. * margin);
    if room.0 < 1. || room.1 < 1. {
        return None;
    }
    let (width, height) = match ratio {
        None => room,
        Some(ratio) if ratio >= room.0 / room.1 => {
            (room.0, (room.0 / ratio).round().clamp(1., room.1))
        }
        Some(ratio) => ((room.1 * ratio).round().clamp(1., room.0), room.1),
    };
    let logical = |length: f64| (length / scale) as f32;
    Some(Frame {
        left: logical(((place.0 - width) / 2.).floor()),
        top: logical(((place.1 - height) / 2.).floor()),
        width: logical(width),
        height: logical(height),
        pixels: (width as u32, height as u32),
    })
}

fn picture_place(
    outcome: &Outcome,
    fields: &[Field],
    mut size: State<(f32, f32)>,
    keeps_ratio: bool,
) -> impl IntoElement {
    let framed = match outcome {
        Outcome::Picture {
            svg,
            size: svg_size,
        } => frame(
            size(),
            keeps_ratio.then(|| svg_size.width / svg_size.height),
            scale(),
        )
        .map(|frame| {
            let picture = draw_svg(svg, frame.pixels);
            (frame, picture)
        }),
        _ => None,
    };
    rect()
        .width(Size::flex(1.))
        .height(Size::fill())
        .background(GROUND_COLOR)
        .on_sized(move |event: Event<SizedEventData>| {
            size.set_if_modified((event.area.width(), event.area.height()));
        })
        .map(framed, |el, (frame, picture)| {
            let cannot_draw = picture.is_none();
            el.child(
                rect()
                    .width(Size::fill())
                    .height(Size::fill())
                    .padding((frame.top, 0., 0., frame.left))
                    .child(
                        rect()
                            .width(Size::px(frame.width))
                            .height(Size::px(frame.height))
                            .background(Color::WHITE)
                            .border(
                                Border::new()
                                    .fill(FRAME_LINE_COLOR)
                                    .width(1.)
                                    .alignment(BorderAlignment::Outer),
                            )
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
                            .maybe(!keeps_ratio, |el| {
                                el.children(handles((frame.width, frame.height)))
                            }),
                    ),
            )
        })
        .children(
            problems(outcome, fields)
                .into_iter()
                .map(|problem| problem_label(&problem).into_element()),
        )
}

fn handles((width, height): (f32, f32)) -> [Element; 3] {
    [
        ("Bottom-right handle", (1., 1.), CursorIcon::NwseResize),
        ("Right handle", (1., 0.5), CursorIcon::EwResize),
        ("Bottom handle", (0.5, 1.), CursorIcon::NsResize),
    ]
    .map(|(name, (across, down), cursor)| {
        rect()
            .a11y_alt(name)
            .position(
                Position::new_absolute()
                    .left(width * across - HANDLE_SIZE / 2.)
                    .top(height * down - HANDLE_SIZE / 2.),
            )
            .width(Size::px(HANDLE_SIZE))
            .height(Size::px(HANDLE_SIZE))
            .cursor(cursor)
            .background(HANDLE_COLOR)
            .border(
                Border::new()
                    .fill(HANDLE_LINE_COLOR)
                    .width(1.)
                    .alignment(BorderAlignment::Inner),
            )
            .into_element()
    })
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
