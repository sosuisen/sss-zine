use std::{any::Any, borrow::Cow, cell::RefCell, rc::Rc};

use freya::{prelude::*, torin::prelude::Size2D};
use freya_core::{
    data::{AccessibilityData, EffectData, LayoutData, StyleState, TextStyleData},
    element::{ElementExt, EventHandlers, LayoutContext, RenderContext},
    layers::Layer,
    tree::DiffModifies,
};
use skia_safe::{Color as SkColor, Paint, Point};
use sss_zine_document::{ObjectId, TextObject};
use sss_zine_render::{
    Resources, TextLayout,
    vertical::{Caret, Geometry},
};

const HIGHLIGHT: SkColor = SkColor::from_argb(128, 87, 108, 188);
const MARK_THICKNESS: f32 = 2.;

#[derive(Clone, Copy, PartialEq, Default, Debug)]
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

struct VerticalEditor {
    inner: Rc<dyn ElementExt>,
    text: TextObject,
    scale: f32,
    resources: Rc<Resources>,
    marks: Marks,
    holder: VerticalHolder,
    laid_out: RefCell<Option<Rc<TextLayout>>>,
}

pub(crate) fn with_vertical_editor(
    frame: Rect,
    (object, text): (&TextObject, String),
    (marks, holder): (Marks, VerticalHolder),
    (scale, resources): (f32, Rc<Resources>),
) -> Element {
    let mut edited = object.clone();
    edited.set_text(text);
    match frame.into_element() {
        Element::Element {
            key,
            element,
            elements,
        } => Element::Element {
            key,
            element: Rc::new(VerticalEditor {
                inner: element,
                text: edited,
                scale,
                resources,
                marks,
                holder,
                laid_out: RefCell::new(None),
            }),
            elements,
        },
        component @ Element::Component { .. } => component,
    }
}

fn paint_boxes(
    canvas: &skia_safe::Canvas,
    origin: Point,
    boxes: &[(f32, f32, f32, f32)],
    color: SkColor,
) {
    let mut paint = Paint::default();
    paint.set_anti_alias(true);
    paint.set_color(color);
    for &(left, top, right, bottom) in boxes {
        canvas.draw_rect(
            skia_safe::Rect::new(left, top, right, bottom).with_offset(origin),
            &paint,
        );
    }
}

impl VerticalEditor {
    fn of(other: &Rc<dyn ElementExt>) -> Option<&Self> {
        (other.as_ref() as &dyn Any).downcast_ref::<Self>()
    }

    fn is_laid_out_like(&self, other: &Self) -> bool {
        self.text == other.text && self.scale == other.scale
    }
}

impl ElementExt for VerticalEditor {
    fn changed(&self, other: &Rc<dyn ElementExt>) -> bool {
        Self::of(other).is_none_or(|other| {
            !self.is_laid_out_like(other)
                || self.marks != other.marks
                || self.inner.changed(&other.inner)
        })
    }

    fn diff(&self, other: &Rc<dyn ElementExt>) -> DiffModifies {
        let Some(other) = Self::of(other) else {
            return DiffModifies::all();
        };
        if !self.is_laid_out_like(other) {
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
        let scale_factor = context.scale_factor as f32;
        let layout = self
            .resources
            .text_layout(&self.text, self.scale * scale_factor);
        if let Some(geometry) = layout.vertical() {
            *self.holder.borrow_mut() = Some(VerticalLaidOut {
                id: self.text.id(),
                text: self.text.text().to_owned(),
                geometry: geometry.clone(),
                scale_factor,
            });
        }
        *self.laid_out.borrow_mut() = Some(layout);
        Some((*context.area_size, Rc::new(())))
    }

    fn should_hook_measurement(&self) -> bool {
        true
    }

    fn render(&self, context: RenderContext) {
        let Some(layout) = self.laid_out.borrow().clone() else {
            return;
        };
        let Some(geometry) = layout.vertical() else {
            return;
        };
        let area = context.layout_node.visible_area();
        let origin = Point::new(area.min_x(), area.min_y());
        if let Some(selection) = self.marks.selection {
            let boxes = geometry.selection_boxes(selection);
            paint_boxes(context.canvas, origin, &boxes, HIGHLIGHT);
        }
        layout.draw(context.canvas, (origin.x, origin.y));
        let thickness = MARK_THICKNESS * context.scale_factor as f32;
        let color = self.text.color();
        if let Some(composing) = self.marks.composing {
            let boxes: Vec<_> = geometry
                .cell_boxes(composing)
                .into_iter()
                .map(|(x, top, bottom)| (x, top, x + thickness, bottom))
                .collect();
            let color = SkColor::from_rgb(color.red(), color.green(), color.blue());
            paint_boxes(context.canvas, origin, &boxes, color);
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
