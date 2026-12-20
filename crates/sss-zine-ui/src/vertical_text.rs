use std::{any::Any, borrow::Cow, cell::RefCell, rc::Rc};

use freya::{
    prelude::*,
    torin::prelude::{PostMeasure, Size2D},
};
use freya_core::{
    data::{AccessibilityData, EffectData, LayoutData, StyleState, TextStyleData},
    element::{
        ClipContext, ElementExt, EventHandlers, EventMeasurementContext, LayoutContext,
        PostMeasureContext, RenderContext,
    },
    layers::Layer,
    node_id::NodeId,
    tree::DiffModifies,
};
use skia_safe::{
    BlurStyle, Color as SkColor, Font, FontStyle, GlyphId, MaskFilter, Paint, Point, RSXform,
    font_style::{Slant, Weight, Width},
    textlayout::{FontCollection, ParagraphBuilder, ParagraphStyle, TextStyle},
};
use sss_zine_core::TextObject;

use crate::{
    objects::shadow_of,
    rgb::color_of,
    vertical_layout::{Geometry, Placer},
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
    character < '\u{1100}'
}

struct Shaped {
    font: Font,
    glyphs: Vec<GlyphId>,
    starts: Vec<u32>,
}

fn shape_line(
    line: &str,
    (upright, sideways): (&TextStyle, &TextStyle),
    collection: &FontCollection,
) -> (f32, Vec<Shaped>) {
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
    let mut shaped = Vec::new();
    paragraph.visit(|_, info| {
        if let Some(info) = info {
            shaped.push(Shaped {
                font: info.font().clone(),
                glyphs: info.glyphs().to_vec(),
                starts: info.utf8_starts().to_vec(),
            });
        }
    });
    (paragraph.height(), shaped)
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
    let mut runs = Vec::new();
    let mut line_start = 0;
    for line in style.text.split('\n') {
        let (pitch, shaped) = shape_line(line, (&upright, &sideways), collection);
        placer.start_line(
            line_start,
            style.line_height.map_or(pitch, |height| em * height),
        );
        for run in shaped {
            let mut widths = vec![0.; run.glyphs.len()];
            run.font.get_widths(&run.glyphs, &mut widths);
            let places = widths
                .iter()
                .zip(&run.starts)
                .map(|(width, start)| {
                    let start = (*start as usize).min(line.len());
                    let character = line.get(start..).and_then(|rest| rest.chars().next());
                    let index = line_start + utf16_len(line.get(..start).unwrap_or(line));
                    placer.place(*width, character.is_some_and(is_sideways), index)
                })
                .collect();
            runs.push(PlacedRun {
                font: run.font,
                glyphs: run.glyphs,
                places,
            });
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
    pub(crate) caret: Option<usize>,
    pub(crate) selection: Option<(usize, usize)>,
    pub(crate) composing: Option<(usize, usize)>,
}

pub(crate) struct VerticalLaidOut {
    pub(crate) text: String,
    pub(crate) geometry: Geometry,
    pub(crate) scale_factor: f32,
}

pub(crate) type VerticalHolder = Rc<RefCell<Option<VerticalLaidOut>>>;

struct VerticalText {
    inner: Rc<dyn ElementExt>,
    style: VerticalStyle,
    marks: Marks,
    holder: Option<VerticalHolder>,
    laid_out: RefCell<(Vec<PlacedRun>, Geometry)>,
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
    (marks, holder): (Marks, VerticalHolder),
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
    holder: Option<VerticalHolder>,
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
                laid_out: RefCell::default(),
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
        self.inner.diff(&other.inner) | DiffModifies::LAYOUT | DiffModifies::STYLE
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
        if let Some(holder) = &self.holder {
            *holder.borrow_mut() = Some(VerticalLaidOut {
                text: self.style.text.clone(),
                geometry: geometry.clone(),
                scale_factor,
            });
        }
        *self.laid_out.borrow_mut() = (runs, geometry);
        Some((frame, Rc::new(())))
    }

    fn should_hook_measurement(&self) -> bool {
        true
    }

    fn should_measure_inner_children(&self) -> bool {
        self.inner.should_measure_inner_children()
    }

    fn needs_post_measure(&self) -> bool {
        self.inner.needs_post_measure()
    }

    fn post_measure(&self, context: PostMeasureContext) -> PostMeasure<NodeId> {
        self.inner.post_measure(context)
    }

    fn is_point_inside(&self, context: EventMeasurementContext) -> bool {
        self.inner.is_point_inside(context)
    }

    fn clip(&self, context: ClipContext) {
        self.inner.clip(context);
    }

    fn render(&self, context: RenderContext) {
        let area = context.layout_node.visible_area();
        let origin = Point::new(area.min_x(), area.min_y());
        let laid_out = self.laid_out.borrow();
        let (runs, geometry) = (&laid_out.0, &laid_out.1);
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

    fn finish_accessibility(&self, builder: &mut accesskit::Node) {
        self.inner.finish_accessibility(builder);
    }
}
