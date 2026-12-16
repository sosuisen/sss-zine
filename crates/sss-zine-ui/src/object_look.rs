use std::{any::Any, borrow::Cow, rc::Rc};

use freya::{
    engine::prelude::{BlendMode as SkBlendMode, Paint, SaveLayerRec, SkPoint, SkRect},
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
use sss_zine_core::{BlendMode, Object, Opacity, Rotation};

#[derive(Clone, Copy, PartialEq, Debug)]
pub(crate) struct Look {
    opacity: Opacity,
    blend: BlendMode,
    is_bounded: bool,
    turn: Option<Turn>,
}

#[derive(Clone, Copy, PartialEq, Debug)]
struct Turn {
    degrees: f32,
    frame: (f32, f32),
}

impl Look {
    pub(crate) fn of(object: &Object, scale: f32) -> Self {
        let rotation = object.rotation();
        Self {
            opacity: object.opacity(),
            blend: object.blend(),
            is_bounded: object.as_text().is_none(),
            turn: (rotation != Rotation::ZERO).then(|| Turn {
                degrees: rotation.degrees() as f32,
                frame: (
                    object.width() as f32 * scale,
                    object.height() as f32 * scale,
                ),
            }),
        }
    }

    fn is_plain(self) -> bool {
        self.opacity == Opacity::FULL && self.blend == BlendMode::Normal
    }

    fn sk_blend(self) -> SkBlendMode {
        match self.blend {
            BlendMode::Normal => SkBlendMode::SrcOver,
            BlendMode::Multiply => SkBlendMode::Multiply,
            BlendMode::Screen => SkBlendMode::Screen,
        }
    }

    fn alpha(self) -> f32 {
        self.opacity.get() as f32 / Opacity::MAX as f32
    }
}

struct Looked {
    inner: Rc<dyn ElementExt>,
    look: Look,
}

pub(crate) fn with_look(element: Element, look: Look) -> Element {
    match element {
        Element::Element {
            key,
            element,
            elements,
        } => Element::Element {
            key,
            element: Rc::new(Looked {
                inner: element,
                look,
            }),
            elements,
        },
        component @ Element::Component { .. } => component,
    }
}

/// Returns the paragraph of `element`, looking inside the element that draws an object with
/// its opacity.
#[cfg(feature = "testing")]
pub fn paragraph_of(
    element: &dyn ElementExt,
) -> Option<freya::elements::paragraph::ParagraphElement> {
    match (element as &dyn Any).downcast_ref::<Looked>() {
        Some(looked) => Paragraph::try_downcast(looked.inner.as_ref()),
        None => Paragraph::try_downcast(element),
    }
}

impl Looked {
    fn of(other: &Rc<dyn ElementExt>) -> Option<&Self> {
        (other.as_ref() as &dyn Any).downcast_ref::<Self>()
    }
}

impl ElementExt for Looked {
    fn changed(&self, other: &Rc<dyn ElementExt>) -> bool {
        Self::of(other)
            .is_none_or(|other| self.look != other.look || self.inner.changed(&other.inner))
    }

    fn diff(&self, other: &Rc<dyn ElementExt>) -> DiffModifies {
        let Some(other) = Self::of(other) else {
            return DiffModifies::all();
        };
        let mut diff = self.inner.diff(&other.inner);
        if self.look != other.look {
            diff.insert(DiffModifies::STYLE);
        }
        diff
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
        self.inner.measure(context)
    }

    fn should_hook_measurement(&self) -> bool {
        self.inner.should_hook_measurement()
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
        let canvas = context.canvas;
        let count = canvas.save();
        if let Some(turn) = self.look.turn {
            let area = context.layout_node.visible_area();
            let center = SkPoint::new(
                area.min_x() + turn.frame.0 / 2.,
                area.min_y() + turn.frame.1 / 2.,
            );
            canvas.rotate(turn.degrees, Some(center));
        }
        self.render_looked(context);
        canvas.restore_to_count(count);
    }

    fn finish_accessibility(&self, builder: &mut accesskit::Node) {
        self.inner.finish_accessibility(builder);
    }
}

impl Looked {
    fn render_looked(&self, context: RenderContext) {
        let look = self.look;
        if look.is_plain() {
            self.inner.render(context);
            return;
        }
        let canvas = context.canvas;
        let area = context.layout_node.visible_area();
        let frame = SkRect::new(area.min_x(), area.min_y(), area.max_x(), area.max_y());
        let mut paint = Paint::default();
        paint.set_alpha_f(look.alpha());
        paint.set_blend_mode(look.sk_blend());
        let layer = SaveLayerRec::default().paint(&paint);
        let layer = if look.is_bounded {
            layer.bounds(&frame)
        } else {
            layer
        };
        let count = canvas.save_layer(&layer);
        self.inner.render(context);
        canvas.restore_to_count(count);
    }
}
