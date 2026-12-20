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
    Color as SkColor, Font, FontStyle, GlyphId, Paint, Point, RSXform,
    font_style::{Slant, Weight, Width},
    textlayout::{FontCollection, ParagraphBuilder, ParagraphStyle, TextStyle},
};
use sss_zine_core::TextObject;

use crate::rgb::color_of;

const BASELINE_FROM_TOP: f32 = 0.88;

#[derive(Clone, PartialEq, Debug)]
struct VerticalStyle {
    text: String,
    font_family: Option<String>,
    font_size: f32,
    color: SkColor,
    is_bold: bool,
    is_italic: bool,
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
    height: f32,
    right: f32,
    pitch: f32,
    down: f32,
}

impl Placer {
    fn place(&mut self, width: f32) -> RSXform {
        if self.down > 0. && self.down + self.em > self.height {
            self.right -= self.pitch;
            self.down = 0.;
        }
        let center = self.right - self.pitch / 2.;
        let place = RSXform::new(
            1.,
            0.,
            (center - width / 2., self.down + self.em * BASELINE_FROM_TOP),
        );
        self.down += self.em;
        place
    }

    fn next_column(&mut self) {
        self.right -= self.pitch;
        self.down = 0.;
    }
}

fn lay_out(
    style: &VerticalStyle,
    collection: &FontCollection,
    families: &[Cow<'static, str>],
    (scale_factor, frame): (f32, Size2D),
) -> Vec<PlacedRun> {
    let em = style.font_size * scale_factor;
    let mut text_style = style.text_style(families, em);
    text_style.add_font_feature("vert", 1);
    let mut placer = Placer {
        em,
        height: frame.height,
        right: frame.width,
        pitch: 0.,
        down: 0.,
    };
    let mut runs = Vec::new();
    for line in style.text.split('\n') {
        let mut paragraph_style = ParagraphStyle::new();
        paragraph_style.set_text_style(&text_style);
        let mut builder = ParagraphBuilder::new(&paragraph_style, collection.clone());
        builder.push_style(&text_style);
        builder.add_text(line);
        let mut paragraph = builder.build();
        paragraph.layout(f32::MAX);
        placer.pitch = paragraph.height();
        let mut shaped = Vec::new();
        paragraph.visit(|_, info| {
            if let Some(info) = info {
                shaped.push((info.font().clone(), info.glyphs().to_vec()));
            }
        });
        for (font, glyphs) in shaped {
            let mut widths = vec![0.; glyphs.len()];
            font.get_widths(&glyphs, &mut widths);
            let places = widths.iter().map(|width| placer.place(*width)).collect();
            runs.push(PlacedRun {
                font,
                glyphs,
                places,
            });
        }
        placer.next_column();
    }
    runs
}

fn paint_runs(canvas: &skia_safe::Canvas, runs: &[PlacedRun], origin: Point, color: SkColor) {
    let mut paint = Paint::default();
    paint.set_anti_alias(true);
    paint.set_color(color);
    for run in runs {
        canvas.draw_glyphs_at(
            &run.glyphs,
            run.places.as_slice(),
            origin,
            &run.font,
            &paint,
        );
    }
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
        paint_runs(
            context.canvas,
            &self.laid_out.borrow(),
            Point::new(area.min_x(), area.min_y()),
            self.style.color,
        );
    }

    fn finish_accessibility(&self, builder: &mut accesskit::Node) {
        self.inner.finish_accessibility(builder);
    }
}
