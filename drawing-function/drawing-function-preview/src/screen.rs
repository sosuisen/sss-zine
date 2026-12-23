use color_picker::ColorHistory;
use drawing_function_api::{Field, FrameSize, SvgProblem, UsageProblem, limits};
use freya::prelude::*;

use crate::{
    export::Exporter,
    export_row::ExportRow,
    fields::{ERROR_COLOR, FieldView, choice, text_in},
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
const FREE_SIZE: &str = "Free size";
// The languages of the texts of the plugin: the tag and the name of each.
const LANGUAGES: [(&str, &str); 2] = [("en", "English"), ("ja", "Japanese")];
const HANDLE_SIZE: f32 = 8.;
const SIZE_LABEL_GAP: f32 = 6.;
const SIZE_LABEL_BAND: f32 = 32.;
const SIZE_LABEL_FONT: f32 = 12.;
const SIZE_LABEL_COLOR: (u8, u8, u8) = (90, 90, 90);
const HANDLE_COLOR: (u8, u8, u8) = (255, 255, 255);
const HANDLE_LINE_COLOR: (u8, u8, u8) = (0, 120, 255);

/// Returns the screen of the preview of `plugin`.
///
/// It is the root of a window: it keeps the texts of the entries. Call it with the same
/// `plugin` and the same `exporter` each time the window is rendered.
///
/// With an `exporter`, the screen has the export row above the name of the plugin.
///
/// The screen has a choice of the language of the texts of the plugin: English or Japanese.
/// It starts in English, and the window forgets the choice when it closes. The texts of the
/// screen itself stay in English.
#[must_use]
pub fn screen(plugin: &Plugin, exporter: Option<&Exporter>) -> impl IntoElement + use<> {
    let texts = use_state(|| plugin.texts());
    ColorHistory::use_in_memory().provide();
    let place = Place {
        size: use_state(|| (0., 0.)),
        free_size: use_state(|| FILL),
        drag: use_state(|| None),
    };
    let keeps_ratio = use_state(|| true);
    let language = use_state(|| LANGUAGES[0].0);
    let drawn = use_memo({
        let plugin = plugin.clone();
        move || {
            let frame = (!keeps_ratio())
                .then(|| free_frame_size((place.size)(), (place.free_size)(), scale()));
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
        .child(picture_place(
            (&outcome, language()),
            &plugin.fields,
            place,
            keeps_ratio(),
        ))
        .child(column(
            plugin,
            exporter,
            texts,
            (keeps_ratio, language),
            place,
            &outcome,
        ))
}

fn column(
    plugin: &Plugin,
    exporter: Option<&Exporter>,
    texts: State<Vec<String>>,
    (keeps_ratio, language): (State<bool>, State<&'static str>),
    place: Place,
    outcome: &Outcome,
) -> impl IntoElement {
    let shown = language();
    let message = |name: &str| match outcome {
        Outcome::Unread(names) => names
            .iter()
            .any(|unread| unread == name)
            .then(|| UNREAD.to_owned()),
        Outcome::Invalid(errors) => {
            let messages: Vec<String> = errors
                .iter()
                .filter(|error| error.name == name)
                .map(|error| text_in(&error.message, shown))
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
                        .text(text_in(&plugin.name, shown))
                        .font_size(NAME_SIZE)
                        .font_weight(FontWeight::BOLD),
                )
                .maybe_child(
                    Some(text_in(&plugin.description, shown))
                        .filter(|description| !description.is_empty())
                        .map(|description| label().text(description)),
                )
                .child(frame_choice(keeps_ratio, place))
                .child(language_choice(language))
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
                        language: shown,
                    }
                    .into_element()
                })),
        )
}

fn usage_text(problem: UsageProblem) -> &'static str {
    match problem {
        UsageProblem::PluginVersion => "the plugin version is 0.",
        UsageProblem::FieldName => "a field name is empty, or two fields have the same name.",
        UsageProblem::FieldLabel => "a field label has no text, or one of its texts is empty.",
        UsageProblem::Range => "a minimum is above its maximum.",
        UsageProblem::NotFinite => "a limit or a default of a float field is not finite.",
        UsageProblem::ChoiceItems => {
            "a choice has no item, or an item has an empty or repeated value, or a label with no text or an empty text."
        }
        UsageProblem::Default => "a default value does not fit its own field.",
        UsageProblem::Limit => "there are too many fields or items, or a text is too long.",
    }
}

fn language_choice(mut language: State<&'static str>) -> impl IntoElement {
    let rows = LANGUAGES.map(|(tag, name)| (tag.to_owned(), name.to_owned()));
    rect()
        .width(Size::fill())
        .a11y_role(AccessibilityRole::Group)
        .a11y_alt("Language")
        .child(choice(&rows, language(), move |chosen| {
            if let Some((tag, _)) = LANGUAGES.iter().find(|(tag, _)| *tag == chosen) {
                language.set_if_modified(tag);
            }
        }))
}

fn problems(outcome: &Outcome, fields: &[Field], language: &str) -> Vec<String> {
    match outcome {
        Outcome::Picture { .. } | Outcome::Unread(_) => Vec::new(),
        Outcome::Invalid(errors) => errors
            .iter()
            .filter(|error| fields.iter().all(|field| field.name != error.name))
            .map(|error| {
                let message = text_in(&error.message, language);
                if error.name.is_empty() {
                    message
                } else {
                    format!("{}: {message}", error.name)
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

fn frame_choice(mut keeps_ratio: State<bool>, mut place: Place) -> impl IntoElement {
    let labels = [(true, KEEP), (false, FREE_SIZE)]
        .map(|(keeps, text)| (keeps.to_string(), text.to_owned()));
    rect()
        .width(Size::fill())
        .a11y_role(AccessibilityRole::Group)
        .a11y_alt("Frame")
        .child(choice(&labels, &keeps_ratio().to_string(), move |value| {
            let keeps = value == true.to_string();
            if !keeps && keeps_ratio() {
                place
                    .free_size
                    .set(fitted(FILL, *place.size.peek(), scale()));
            }
            keeps_ratio.set_if_modified(keeps);
        }))
}

#[derive(Clone, Copy)]
struct Place {
    size: State<(f32, f32)>,
    free_size: State<(f32, f32)>,
    drag: State<Option<Drag>>,
}

// A drag of a handle: whether it resizes the width and the height, where the cursor
// started, and the size of the frame then.
#[derive(Clone, Copy, PartialEq)]
struct Drag {
    resizes: (bool, bool),
    from: (f64, f64),
    size: (f32, f32),
}

impl Drag {
    // The size that the frame takes with the cursor at `at`.
    fn size_at(self, at: CursorPoint) -> (f32, f32) {
        let side = |resizes: bool, start: f32, by: f64| {
            if resizes { start + by as f32 } else { start }
        };
        (
            side(self.resizes.0, self.size.0, at.x - self.from.0),
            side(self.resizes.1, self.size.1, at.y - self.from.1),
        )
    }
}

// The size that fills the place.
const FILL: (f32, f32) = (f32::INFINITY, f32::INFINITY);

#[derive(Clone, Copy)]
enum Shape {
    Ratio(f64),
    Size((f32, f32)),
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

// The size `wanted`, made to fit the frame in `place`.
fn fitted(wanted: (f32, f32), place: (f32, f32), scale: f32) -> (f32, f32) {
    frame(place, Shape::Size(wanted), scale).map_or(wanted, |frame| (frame.width, frame.height))
}

fn free_frame_size(place: (f32, f32), wanted: (f32, f32), scale: f32) -> FrameSize {
    let side = |length: f32| {
        ((f64::from(length) * 100.).round() / 100.)
            .clamp(limits::FRAME_SIZE_MIN, limits::FRAME_SIZE_MAX)
    };
    let (width, height) = frame(place, Shape::Size(wanted), scale)
        .map_or((1., 1.), |frame| (frame.width, frame.height));
    FrameSize::new(side(width), side(height)).expect("a side within the limits of a frame")
}

// The frame of the picture in `place`: in the middle with the ratio of the SVG, or at the top
// left with a size.
fn frame(place: (f32, f32), shape: Shape, scale: f32) -> Option<Frame> {
    let scale = f64::from(scale);
    let pixels = |length: f32| (f64::from(length) * scale).floor();
    let place = (pixels(place.0), pixels(place.1));
    let margin = (f64::from(FRAME_MARGIN) * scale).round();
    let bottom = match shape {
        Shape::Ratio(_) => margin,
        Shape::Size(_) => (f64::from(SIZE_LABEL_BAND) * scale).round(),
    };
    let room = (place.0 - 2. * margin, place.1 - margin - bottom);
    if room.0 < 1. || room.1 < 1. {
        return None;
    }
    let (width, height) = match shape {
        Shape::Size(wanted) => {
            let smallest = (limits::FRAME_SIZE_MIN * scale).ceil();
            let largest = (limits::FRAME_SIZE_MAX * scale).floor();
            let side = |length: f32, room: f64| {
                (f64::from(length) * scale)
                    .round()
                    .max(smallest)
                    .min(room.min(largest))
            };
            (side(wanted.0, room.0), side(wanted.1, room.1))
        }
        Shape::Ratio(ratio) if ratio >= room.0 / room.1 => {
            (room.0, (room.0 / ratio).round().clamp(1., room.1))
        }
        Shape::Ratio(ratio) => ((room.1 * ratio).round().clamp(1., room.0), room.1),
    };
    let (left, top) = match shape {
        Shape::Size(_) => (margin, margin),
        Shape::Ratio(_) => (
            ((place.0 - width) / 2.).floor(),
            ((place.1 - height) / 2.).floor(),
        ),
    };
    let logical = |length: f64| (length / scale) as f32;
    Some(Frame {
        left: logical(left),
        top: logical(top),
        width: logical(width),
        height: logical(height),
        pixels: (width as u32, height as u32),
    })
}

fn picture_place(
    (outcome, language): (&Outcome, &str),
    fields: &[Field],
    place: Place,
    keeps_ratio: bool,
) -> impl IntoElement {
    let Place {
        mut size,
        mut free_size,
        mut drag,
    } = place;
    let framed = match outcome {
        Outcome::Picture {
            svg,
            size: svg_size,
        } => frame(
            size(),
            if keeps_ratio {
                Shape::Ratio(svg_size.width / svg_size.height)
            } else {
                Shape::Size(free_size())
            },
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
            let new_size = (event.area.width(), event.area.height());
            size.set_if_modified(new_size);
            let wanted = *free_size.peek();
            free_size.set_if_modified(fitted(wanted, new_size, scale()));
        })
        .on_global_pointer_move(move |event: Event<PointerEventData>| {
            if let Some(drag) = *drag.peek() {
                let wanted = drag.size_at(event.global_location());
                free_size.set_if_modified(fitted(wanted, *size.peek(), scale()));
            }
        })
        .on_global_pointer_up(move |_| drag.set_if_modified(None))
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
                                el.children(handles((frame.width, frame.height), drag))
                            }),
                    )
                    .maybe(!keeps_ratio, |el| {
                        el.child(size_label((frame.width, frame.height)))
                    }),
            )
        })
        .children(
            problems(outcome, fields, language)
                .into_iter()
                .map(|problem| problem_label(&problem).into_element()),
        )
}

fn handles((width, height): (f32, f32), mut drag: State<Option<Drag>>) -> [Element; 3] {
    [
        ("Right handle", (true, false), CursorIcon::EwResize),
        ("Bottom handle", (false, true), CursorIcon::NsResize),
        ("Bottom-right handle", (true, true), CursorIcon::NwseResize),
    ]
    .map(|(name, resizes, cursor)| {
        let at_side = |resizes: bool, length: f32| if resizes { length } else { length / 2. };
        rect()
            .a11y_alt(name)
            .layer(i16::from(resizes == (true, true)))
            .on_pointer_down(move |event: Event<PointerEventData>| {
                if event.is_primary() {
                    let at = event.global_location();
                    drag.set(Some(Drag {
                        resizes,
                        from: (at.x, at.y),
                        size: (width, height),
                    }));
                }
            })
            .position(
                Position::new_absolute()
                    .left(at_side(resizes.0, width) - HANDLE_SIZE / 2.)
                    .top(at_side(resizes.1, height) - HANDLE_SIZE / 2.),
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

fn size_label((width, height): (f32, f32)) -> Rect {
    let hundredth = |length: f32| (f64::from(length) * 100.).round() / 100.;
    rect().padding((SIZE_LABEL_GAP, 0., 0., 0.)).child(
        label()
            .font_size(SIZE_LABEL_FONT)
            .color(SIZE_LABEL_COLOR)
            .text(format!("{}×{} px", hundredth(width), hundredth(height))),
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
