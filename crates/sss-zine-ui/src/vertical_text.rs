use std::{any::Any, borrow::Cow, cell::RefCell, rc::Rc};

use freya::{prelude::*, torin::prelude::Size2D};
use freya_core::{
    data::{AccessibilityData, EffectData, LayoutData, StyleState, TextStyleData},
    element::{ElementExt, EventHandlers, LayoutContext, RenderContext},
    layers::Layer,
    tree::DiffModifies,
};
use skia_safe::{
    BlurStyle, Color as SkColor, Font, FontStyle, GlyphId, MaskFilter, Paint, Point, RSXform,
    font_style::{Slant, Weight, Width},
    textlayout::{
        FontCollection, ParagraphBuilder, ParagraphStyle, RectHeightStyle, RectWidthStyle,
        TextStyle, paragraph::VisitorInfo,
    },
};
use sss_zine_core::{ObjectId, TextObject};

use crate::{
    objects::shadow_of,
    rgb::color_of,
    vertical_layout::{Caret, Geometry, Placer},
};

const HIGHLIGHT: SkColor = SkColor::from_argb(128, 87, 108, 188);
const MARK_THICKNESS: f32 = 2.;

#[derive(Clone, PartialEq, Debug)]
struct VerticalStyle {
    text: String,
    font_family: Option<String>,
    font_size: f32,
    color: SkColor,
    is_bold: bool,
    is_italic: bool,
    letter_spacing: f32,
    line_height: Option<f32>,
    shadow: Option<TextShadow>,
}

impl VerticalStyle {
    fn of(object: &TextObject, scale: f32) -> Self {
        Self {
            text: object.text().to_owned(),
            font_family: object.font_family().map(str::to_owned),
            font_size: object.font_size() as f32 * scale,
            color: color_of(object.color()).into(),
            is_bold: object.is_bold(),
            is_italic: object.is_italic(),
            letter_spacing: object.font_size() as f32
                * scale
                * object.letter_spacing().get() as f32
                / 100.,
            line_height: object
                .line_height()
                .get()
                .map(|percent| percent as f32 / 100.),
            shadow: object
                .shadow()
                .is_on()
                .then(|| shadow_of(object.shadow(), object.font_size() as f32 * scale)),
        }
    }

    fn text_style(&self, families: &[Cow<'static, str>], em: f32) -> TextStyle {
        let mut style = TextStyle::new();
        let mut names: Vec<&str> = self.font_family.iter().map(String::as_str).collect();
        names.extend(families.iter().map(AsRef::as_ref));
        style.set_font_families(&names);
        style.set_font_size(em);
        style.set_font_style(FontStyle::new(
            if self.is_bold {
                Weight::BOLD
            } else {
                Weight::NORMAL
            },
            Width::NORMAL,
            if self.is_italic {
                Slant::Italic
            } else {
                Slant::Upright
            },
        ));
        style
    }
}

struct PlacedRun {
    font: Font,
    glyphs: Vec<GlyphId>,
    places: Vec<RSXform>,
}

fn is_sideways(character: char) -> bool {
    matches!(character, '\0'..='\u{10FF}')
}

struct Shaped {
    font: Font,
    glyphs: Vec<GlyphId>,
    starts: Vec<u32>,
    xs: Vec<f32>,
    advances: Vec<f32>,
}

struct ShapedLine {
    pitch: f32,
    runs: Vec<Shaped>,
    trailing: Vec<(usize, f32)>,
}

fn advances_of(info: &VisitorInfo) -> (Vec<f32>, Vec<f32>) {
    let xs: Vec<f32> = info.positions().iter().map(|point| point.x).collect();
    let first = xs.first().copied().unwrap_or(0.);
    let ends = xs.iter().skip(1).copied().chain([first + info.advance_x()]);
    let advances = xs.iter().zip(ends).map(|(x, end)| end - x).collect();
    (xs, advances)
}

fn trailing_widths(
    line: &str,
    covered: usize,
    paragraph: &skia_safe::textlayout::Paragraph,
) -> Vec<(usize, f32)> {
    line.char_indices()
        .filter(|(start, _)| *start >= covered)
        .map(|(start, character)| {
            let from = utf16_len(&line[..start]);
            let to = from + character.len_utf16();
            let width = paragraph
                .get_rects_for_range(from..to, RectHeightStyle::Tight, RectWidthStyle::Tight)
                .iter()
                .map(|text_box| text_box.rect.width())
                .sum();
            (start, width)
        })
        .collect()
}

fn shape_line(
    line: &str,
    (upright, sideways): (&TextStyle, &TextStyle),
    collection: &FontCollection,
) -> ShapedLine {
    let mut paragraph_style = ParagraphStyle::new();
    paragraph_style.set_text_style(upright);
    let mut builder = ParagraphBuilder::new(&paragraph_style, collection.clone());
    let mut rest = line;
    while let Some(first) = rest.chars().next() {
        let kind = is_sideways(first);
        let end = rest
            .find(|character| is_sideways(character) != kind)
            .unwrap_or(rest.len());
        builder.push_style(if kind { sideways } else { upright });
        builder.add_text(&rest[..end]);
        builder.pop();
        rest = &rest[end..];
    }
    let mut paragraph = builder.build();
    paragraph.layout(f32::MAX);
    let mut runs = Vec::new();
    paragraph.visit(|_, info| {
        if let Some(info) = info {
            let (xs, advances) = advances_of(info);
            runs.push(Shaped {
                font: info.font().clone(),
                glyphs: info.glyphs().to_vec(),
                starts: info.utf8_starts().to_vec(),
                xs,
                advances,
            });
        }
    });
    let covered = runs
        .iter()
        .flat_map(|run| run.starts.iter().take(run.glyphs.len()))
        .map(|start| {
            let start = *start as usize;
            start + line[start..].chars().next().map_or(0, char::len_utf8)
        })
        .max()
        .unwrap_or(0);
    let trailing = trailing_widths(line, covered, &paragraph);
    eprintln!(
        "DEBUG line={line:?} covered={covered} trailing={trailing:?} runs={:?}",
        runs.iter()
            .map(|run| (
                run.font.typeface().family_name(),
                run.glyphs.clone(),
                run.starts.clone(),
                run.xs.clone(),
                run.advances.clone()
            ))
            .collect::<Vec<_>>()
    );
    ShapedLine {
        pitch: paragraph.height(),
        runs,
        trailing,
    }
}

struct Attached {
    place: RSXform,
    x: f32,
}

fn shifted(base: &Attached, x: f32) -> RSXform {
    let offset = x - base.x;
    RSXform::new(
        base.place.scos,
        base.place.ssin,
        (
            base.place.tx + offset * base.place.scos,
            base.place.ty + offset * base.place.ssin,
        ),
    )
}

struct LineCursor<'a> {
    line: &'a str,
    line_start: usize,
    utf16_at: Vec<usize>,
}

impl<'a> LineCursor<'a> {
    fn new(line: &'a str, line_start: usize) -> Self {
        let mut utf16_at = vec![0; line.len() + 1];
        for (start, character) in line.char_indices() {
            let end = start + character.len_utf8();
            utf16_at[end] = utf16_at[start] + character.len_utf16();
        }
        Self {
            line,
            line_start,
            utf16_at,
        }
    }

    fn index_of(&self, start: usize) -> usize {
        self.line_start + self.utf16_at[start]
    }
}

fn place_run(
    run: Shaped,
    placer: &mut Placer,
    cursor: &LineCursor,
    base: &mut Option<Attached>,
) -> PlacedRun {
    let mut widths = vec![0.; run.glyphs.len()];
    run.font.get_widths(&run.glyphs, &mut widths);
    let places = (0..run.glyphs.len())
        .map(|glyph| {
            let start = (run.starts[glyph] as usize).min(cursor.line.len());
            let x = run.xs[glyph];
            let character = cursor.line[start..].chars().next();
            let is_zero_width =
                run.advances[glyph].abs() < 0.01 && !character.is_some_and(char::is_whitespace);
            if let Some(attached) = base.as_ref().filter(|_| is_zero_width) {
                return shifted(attached, x);
            }
            let index = cursor.index_of(start);
            let place = placer.place(widths[glyph], character.is_some_and(is_sideways), index);
            *base = Some(Attached { place, x });
            place
        })
        .collect();
    PlacedRun {
        font: run.font,
        glyphs: run.glyphs,
        places,
    }
}

fn lay_out(
    style: &VerticalStyle,
    collection: &FontCollection,
    families: &[Cow<'static, str>],
    (scale_factor, frame): (f32, Size2D),
) -> (Vec<PlacedRun>, Geometry) {
    let em = style.font_size * scale_factor;
    let sideways = style.text_style(families, em);
    let mut upright = sideways.clone();
    upright.add_font_feature("vert", 1);
    let mut placer = Placer::new(
        em,
        style.letter_spacing * scale_factor,
        (frame.width, frame.height),
    );
    eprintln!("DEBUG families={families:?} style={:?}", style.font_family);
    let mut runs = Vec::new();
    let mut line_start = 0;
    for line in style.text.split('\n') {
        let shaped = shape_line(line, (&upright, &sideways), collection);
        placer.start_line(
            line_start,
            style.line_height.map_or(shaped.pitch, |height| em * height),
        );
        let cursor = LineCursor::new(line, line_start);
        let mut base = None;
        for run in shaped.runs {
            runs.push(place_run(run, &mut placer, &cursor, &mut base));
        }
        for (start, width) in shaped.trailing {
            let character = line[start..].chars().next();
            let index = cursor.index_of(start);
            placer.place(width, character.is_some_and(is_sideways), index);
        }
        line_start += utf16_len(line);
        placer.end_line(line_start);
        line_start += 1;
    }
    (runs, placer.geometry)
}

fn utf16_len(text: &str) -> usize {
    text.encode_utf16().count()
}

fn paint_runs(canvas: &skia_safe::Canvas, runs: &[PlacedRun], origin: Point, paint: &Paint) {
    for run in runs {
        canvas.draw_glyphs_at(&run.glyphs, run.places.as_slice(), origin, &run.font, paint);
    }
}

fn shadow_paint(shadow: &TextShadow, scale_factor: f32) -> Paint {
    let mut paint = Paint::default();
    paint.set_anti_alias(true);
    paint.set_color(SkColor::from(shadow.color));
    let sigma = shadow.blur_sigma as f32 * scale_factor;
    if sigma > 0. {
        paint.set_mask_filter(MaskFilter::blur(BlurStyle::Normal, sigma, false));
    }
    paint
}

#[derive(Clone, Copy, PartialEq, Debug, Default)]
pub(crate) struct Marks {
    pub(crate) caret: Option<Caret>,
    pub(crate) selection: Option<(usize, usize)>,
    pub(crate) composing: Option<(usize, usize)>,
}

pub(crate) struct VerticalLaidOut {
    pub(crate) id: ObjectId,
    pub(crate) text: String,
    pub(crate) geometry: Geometry,
    pub(crate) scale_factor: f32,
}

pub(crate) type VerticalHolder = Rc<RefCell<Option<VerticalLaidOut>>>;

struct LaidOut {
    runs: Vec<PlacedRun>,
    geometry: Geometry,
}

struct VerticalText {
    inner: Rc<dyn ElementExt>,
    style: VerticalStyle,
    marks: Marks,
    holder: Option<(VerticalHolder, ObjectId)>,
    laid_out: RefCell<Rc<LaidOut>>,
}

pub(crate) fn with_vertical_text(frame: Rect, object: &TextObject, scale: f32) -> Element {
    wrap(
        frame,
        VerticalStyle::of(object, scale),
        Marks::default(),
        None,
    )
}

pub(crate) fn with_vertical_editor(
    frame: Rect,
    (object, text): (&TextObject, String),
    (marks, holder): (Marks, (VerticalHolder, ObjectId)),
    scale: f32,
) -> Element {
    let style = VerticalStyle {
        text,
        ..VerticalStyle::of(object, scale)
    };
    wrap(frame, style, marks, Some(holder))
}

fn wrap(
    frame: Rect,
    style: VerticalStyle,
    marks: Marks,
    holder: Option<(VerticalHolder, ObjectId)>,
) -> Element {
    match frame.into_element() {
        Element::Element {
            key,
            element,
            elements,
        } => Element::Element {
            key,
            element: Rc::new(VerticalText {
                inner: element,
                style,
                marks,
                holder,
                laid_out: RefCell::new(Rc::new(LaidOut {
                    runs: Vec::new(),
                    geometry: Geometry::default(),
                })),
            }),
            elements,
        },
        component @ Element::Component { .. } => component,
    }
}

fn fill_paint(color: SkColor) -> Paint {
    let mut paint = Paint::default();
    paint.set_anti_alias(true);
    paint.set_color(color);
    paint
}

fn paint_boxes(
    canvas: &skia_safe::Canvas,
    origin: Point,
    boxes: &[(f32, f32, f32, f32)],
    color: SkColor,
) {
    let paint = fill_paint(color);
    for &(left, top, right, bottom) in boxes {
        canvas.draw_rect(
            skia_safe::Rect::new(left, top, right, bottom).with_offset(origin),
            &paint,
        );
    }
}

impl VerticalText {
    fn of(other: &Rc<dyn ElementExt>) -> Option<&Self> {
        (other.as_ref() as &dyn Any).downcast_ref::<Self>()
    }
}

impl ElementExt for VerticalText {
    fn changed(&self, other: &Rc<dyn ElementExt>) -> bool {
        Self::of(other).is_none_or(|other| {
            self.style != other.style
                || self.marks != other.marks
                || self.inner.changed(&other.inner)
        })
    }

    fn diff(&self, other: &Rc<dyn ElementExt>) -> DiffModifies {
        let Some(other) = Self::of(other) else {
            return DiffModifies::all();
        };
        if self.style != other.style {
            return DiffModifies::all();
        }
        *self.laid_out.borrow_mut() = other.laid_out.borrow().clone();
        self.inner.diff(&other.inner).union(DiffModifies::STYLE)
    }

    fn layout(&'_ self) -> Cow<'_, LayoutData> {
        self.inner.layout()
    }

    fn accessibility(&'_ self) -> Cow<'_, AccessibilityData> {
        self.inner.accessibility()
    }

    fn effect(&'_ self) -> Option<Cow<'_, EffectData>> {
        self.inner.effect()
    }

    fn style(&'_ self) -> Cow<'_, StyleState> {
        self.inner.style()
    }

    fn text_style(&'_ self) -> Cow<'_, TextStyleData> {
        self.inner.text_style()
    }

    fn layer(&self) -> Layer {
        self.inner.layer()
    }

    fn events_handlers(&'_ self) -> Option<Cow<'_, EventHandlers>> {
        self.inner.events_handlers()
    }

    fn measure(&self, context: LayoutContext) -> Option<(Size2D, Rc<dyn Any>)> {
        let mut families = context.text_style_state.font_families.clone();
        families.extend_from_slice(context.fallback_fonts);
        let frame = *context.area_size;
        let scale_factor = context.scale_factor as f32;
        let (runs, geometry) = lay_out(
            &self.style,
            context.font_collection,
            &families,
            (scale_factor, frame),
        );
        if let Some((holder, id)) = &self.holder {
            *holder.borrow_mut() = Some(VerticalLaidOut {
                id: *id,
                text: self.style.text.clone(),
                geometry: geometry.clone(),
                scale_factor,
            });
        }
        *self.laid_out.borrow_mut() = Rc::new(LaidOut { runs, geometry });
        Some((frame, Rc::new(())))
    }

    fn should_hook_measurement(&self) -> bool {
        true
    }

    fn render(&self, context: RenderContext) {
        let area = context.layout_node.visible_area();
        let origin = Point::new(area.min_x(), area.min_y());
        let laid_out = self.laid_out.borrow().clone();
        let (runs, geometry) = (&laid_out.runs, &laid_out.geometry);
        let scale_factor = context.scale_factor as f32;
        if let Some(selection) = self.marks.selection {
            let boxes = geometry.selection_boxes(selection);
            paint_boxes(context.canvas, origin, &boxes, HIGHLIGHT);
        }
        if let Some(shadow) = &self.style.shadow {
            let offset = Point::new(
                shadow.offset.0 * scale_factor,
                shadow.offset.1 * scale_factor,
            );
            let paint = shadow_paint(shadow, scale_factor);
            paint_runs(context.canvas, runs, origin + offset, &paint);
        }
        paint_runs(context.canvas, runs, origin, &fill_paint(self.style.color));
        let thickness = MARK_THICKNESS * scale_factor;
        if let Some(composing) = self.marks.composing {
            let boxes: Vec<_> = geometry
                .cell_boxes(composing)
                .into_iter()
                .map(|(x, top, bottom)| (x, top, x + thickness, bottom))
                .collect();
            paint_boxes(context.canvas, origin, &boxes, self.style.color);
        }
        if let Some((left, right, y)) = self.marks.caret.and_then(|caret| geometry.caret_bar(caret))
        {
            paint_boxes(
                context.canvas,
                origin,
                &[(left, y - thickness / 2., right, y + thickness / 2.)],
                SkColor::BLACK,
            );
        }
    }
}
