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
use sss_zine_render::{Caret, Resources, TextLayout};

type Edges = (f32, f32, f32, f32);

const HIGHLIGHT: SkColor = SkColor::from_argb(128, 87, 108, 188);
const MARK_THICKNESS: f32 = 2.;
const THIN_LINE_THICKNESS: f32 = 1.;

#[derive(Clone, Copy, PartialEq, Default, Debug)]
pub(crate) struct Marks {
    pub(crate) caret: Option<Caret>,
    pub(crate) selection: Option<(usize, usize)>,
    pub(crate) composing: Option<(usize, usize)>,
    pub(crate) focused_clause: Option<(usize, usize)>,
}

pub(crate) struct LaidOut {
    pub(crate) id: ObjectId,
    pub(crate) text: String,
    pub(crate) layout: Rc<TextLayout>,
    pub(crate) scale: f32,
    pub(crate) scale_factor: f32,
}

pub(crate) type LayoutHolder = Rc<RefCell<Option<LaidOut>>>;

pub(crate) struct EditedText {
    inner: Rc<dyn ElementExt>,
    text: TextObject,
    scale: f32,
    resources: Rc<Resources>,
    marks: Marks,
    holder: LayoutHolder,
    laid_out: RefCell<Option<Rc<TextLayout>>>,
}

pub(crate) fn with_edited_text(
    frame: Rect,
    (object, text): (&TextObject, String),
    (marks, holder): (Marks, LayoutHolder),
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
            element: Rc::new(EditedText {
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

fn thick((left, top, right, bottom): Edges, thickness: f32) -> Edges {
    if left == right {
        (left, top, left + thickness, bottom)
    } else {
        (left, top, right, top + thickness)
    }
}

fn paint_boxes(canvas: &skia_safe::Canvas, origin: Point, boxes: &[Edges], color: SkColor) {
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

impl EditedText {
    #[cfg(feature = "testing")]
    pub(crate) fn shown(&self) -> (&TextObject, f32, Marks, &Rc<Resources>) {
        (&self.text, self.scale, self.marks, &self.resources)
    }

    fn of(other: &Rc<dyn ElementExt>) -> Option<&Self> {
        (other.as_ref() as &dyn Any).downcast_ref::<Self>()
    }

    fn is_laid_out_like(&self, other: &Self) -> bool {
        self.text == other.text && self.scale == other.scale
    }
}

impl ElementExt for EditedText {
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
        *self.holder.borrow_mut() = Some(LaidOut {
            id: self.text.id(),
            text: self.text.text().to_owned(),
            layout: layout.clone(),
            scale: self.scale,
            scale_factor,
        });
        let size = Size2D::new(context.area_size.width, layout.height());
        *self.laid_out.borrow_mut() = Some(layout);
        Some((size, Rc::new(())))
    }

    fn should_hook_measurement(&self) -> bool {
        true
    }

    fn render(&self, context: RenderContext) {
        let Some(layout) = self.laid_out.borrow().clone() else {
            return;
        };
        let geometry = layout.geometry();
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
            let thin = THIN_LINE_THICKNESS * context.scale_factor as f32;
            let focused = self
                .marks
                .focused_clause
                .map(|clause| geometry.underlines(clause))
                .unwrap_or_default();
            let boxes: Vec<_> = geometry
                .underlines(composing)
                .into_iter()
                .map(|line| {
                    let is_focused = focused.contains(&line);
                    thick(line, if is_focused { thickness } else { thin })
                })
                .collect();
            let color = SkColor::from_rgb(color.red(), color.green(), color.blue());
            paint_boxes(context.canvas, origin, &boxes, color);
        }
        let is_selecting = self
            .marks
            .selection
            .is_some_and(|(start, end)| start != end);
        let caret = self.marks.caret.filter(|_| !is_selecting);
        if let Some(bar) = caret.and_then(|caret| geometry.caret_bar(caret)) {
            let bar = if geometry.is_vertical() {
                let top = bar.1 - thickness / 2.;
                (bar.0, top, bar.2, top)
            } else {
                bar
            };
            paint_boxes(
                context.canvas,
                origin,
                &[thick(bar, thickness)],
                SkColor::BLACK,
            );
        }
    }
}
