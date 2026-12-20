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

use crate::{objects::shadow_of, rgb::color_of};

const BASELINE_FROM_TOP: f32 = 0.88;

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

struct Placer {
    em: f32,
    spacing: f32,
    height: f32,
    right: f32,
    pitch: f32,
    down: f32,
}

impl Placer {
    fn place(&mut self, width: f32, is_sideways: bool) -> RSXform {
        let advance = if is_sideways { width } else { self.em };
        if self.down > 0. && self.down + advance > self.height {
            self.right -= self.pitch;
            self.down = 0.;
        }
        let center = self.right - self.pitch / 2.;
        let place = if is_sideways {
            let baseline = center - self.em * (BASELINE_FROM_TOP - 0.5);
            RSXform::new(0., 1., (baseline, self.down))
        } else {
            RSXform::new(
                1.,
                0.,
                (center - width / 2., self.down + self.em * BASELINE_FROM_TOP),
            )
        };
        self.down += advance + self.spacing;
        place
    }

    fn next_column(&mut self) {
        self.right -= self.pitch;
        self.down = 0.;
    }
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
) -> Vec<PlacedRun> {
    let em = style.font_size * scale_factor;
    let sideways = style.text_style(families, em);
    let mut upright = sideways.clone();
    upright.add_font_feature("vert", 1);
    let mut placer = Placer {
        em,
        spacing: style.letter_spacing * scale_factor,
        height: frame.height,
        right: frame.width,
        pitch: 0.,
        down: 0.,
    };
    let mut runs = Vec::new();
    for line in style.text.split('\n') {
        let (pitch, shaped) = shape_line(line, (&upright, &sideways), collection);
        placer.pitch = style.line_height.map_or(pitch, |height| em * height);
        for run in shaped {
            let mut widths = vec![0.; run.glyphs.len()];
            run.font.get_widths(&run.glyphs, &mut widths);
            let places = widths
                .iter()
                .zip(&run.starts)
                .map(|(width, start)| {
                    let character = line
                        .get(*start as usize..)
                        .and_then(|rest| rest.chars().next());
                    placer.place(*width, character.is_some_and(is_sideways))
                })
                .collect();
            runs.push(PlacedRun {
                font: run.font,
                glyphs: run.glyphs,
                places,
            });
        }
        placer.next_column();
    }
    runs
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

struct VerticalText {
    inner: Rc<dyn ElementExt>,
    style: VerticalStyle,
    laid_out: RefCell<Vec<PlacedRun>>,
}

pub(crate) fn with_vertical_text(frame: Rect, object: &TextObject, scale: f32) -> Element {
    match frame.into_element() {
        Element::Element {
            key,
            element,
            elements,
        } => Element::Element {
            key,
            element: Rc::new(VerticalText {
                inner: element,
                style: VerticalStyle::of(object, scale),
                laid_out: RefCell::default(),
            }),
            elements,
        },
        component @ Element::Component { .. } => component,
    }
}

impl VerticalText {
    fn of(other: &Rc<dyn ElementExt>) -> Option<&Self> {
        (other.as_ref() as &dyn Any).downcast_ref::<Self>()
    }
}

impl ElementExt for VerticalText {
    fn changed(&self, other: &Rc<dyn ElementExt>) -> bool {
        Self::of(other)
            .is_none_or(|other| self.style != other.style || self.inner.changed(&other.inner))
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
        *self.laid_out.borrow_mut() = lay_out(
            &self.style,
            context.font_collection,
            &families,
            (context.scale_factor as f32, frame),
        );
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
        let runs = self.laid_out.borrow();
        let scale_factor = context.scale_factor as f32;
        if let Some(shadow) = &self.style.shadow {
            let offset = Point::new(
                shadow.offset.0 * scale_factor,
                shadow.offset.1 * scale_factor,
            );
            let paint = shadow_paint(shadow, scale_factor);
            paint_runs(context.canvas, &runs, origin + offset, &paint);
        }
        let mut paint = Paint::default();
        paint.set_anti_alias(true);
        paint.set_color(self.style.color);
        paint_runs(context.canvas, &runs, origin, &paint);
    }

    fn finish_accessibility(&self, builder: &mut accesskit::Node) {
        self.inner.finish_accessibility(builder);
    }
}
