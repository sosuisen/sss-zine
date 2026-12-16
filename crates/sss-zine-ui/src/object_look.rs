use std::{any::Any, borrow::Cow, rc::Rc};

use freya::{
    engine::prelude::{BlendMode as SkBlendMode, Paint, SaveLayerRec, SkPoint, SkRect},
    prelude::*,
    torin::prelude::{Area, Position, PostMeasure, Size, Size2D},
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
use sss_zine_core::{BlendMode, Object, Opacity, Rotation, SheetSize};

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
    at: (f32, f32),
    frame: (f32, f32),
    paper: (f32, f32),
}

#[derive(Clone, Copy, Debug)]
struct Extent {
    left: f32,
    top: f32,
    right: f32,
    bottom: f32,
}

impl Extent {
    fn size(self) -> Size2D {
        Size2D::new(self.right - self.left, self.bottom - self.top)
    }
}

impl Turn {
    fn center(self) -> (f32, f32) {
        (self.at.0 + self.frame.0 / 2., self.at.1 + self.frame.1 / 2.)
    }

    fn sin_cos(self) -> (f32, f32) {
        self.degrees.to_radians().sin_cos()
    }

    fn grows_left(self) -> bool {
        self.sin_cos().0 > 0.
    }

    fn grows_up(self) -> bool {
        self.sin_cos().1 < 0.
    }

    fn extent(self, height: f32) -> Extent {
        let (sin, cos) = self.sin_cos();
        let (half_width, half_height) = (self.frame.0 / 2., self.frame.1 / 2.);
        let corners = [-half_width, half_width]
            .into_iter()
            .flat_map(|x| [-half_height, height - half_height].map(|y| (x, y)))
            .map(|(x, y)| (x * cos - y * sin, x * sin + y * cos));
        corners.fold(
            Extent {
                left: f32::MAX,
                top: f32::MAX,
                right: f32::MIN,
                bottom: f32::MIN,
            },
            |extent, (x, y)| Extent {
                left: extent.left.min(x),
                top: extent.top.min(y),
                right: extent.right.max(x),
                bottom: extent.bottom.max(y),
            },
        )
    }

    fn position(self) -> Position {
        let extent = self.extent(self.frame.1);
        let (x, y) = self.center();
        let position = Position::new_absolute();
        let position = if self.grows_left() {
            position.right(self.paper.0 - x - extent.right)
        } else {
            position.left(x + extent.left)
        };
        if self.grows_up() {
            position.bottom(self.paper.1 - y - extent.bottom)
        } else {
            position.top(y + extent.top)
        }
    }

    fn center_in(self, area: Area) -> (f32, f32) {
        let extent = self.extent(self.frame.1);
        let x = if self.grows_left() {
            area.max_x() - extent.right
        } else {
            area.min_x() - extent.left
        };
        let y = if self.grows_up() {
            area.max_y() - extent.bottom
        } else {
            area.min_y() - extent.top
        };
        (x, y)
    }
}

impl Look {
    pub(crate) fn of(object: &Object, sheet: SheetSize, scale: f32) -> Self {
        let rotation = object.rotation();
        Self {
            opacity: object.opacity(),
            blend: object.blend(),
            is_bounded: object.as_text().is_none(),
            turn: (rotation != Rotation::ZERO).then(|| Turn {
                degrees: rotation.degrees() as f32,
                at: (object.x() as f32 * scale, object.y() as f32 * scale),
                frame: (
                    object.width() as f32 * scale,
                    object.height() as f32 * scale,
                ),
                paper: (sheet.width() as f32 * scale, sheet.height() as f32 * scale),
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
            diff.insert(DiffModifies::STYLE | DiffModifies::LAYOUT);
        }
        diff
    }

    fn layout(&'_ self) -> Cow<'_, LayoutData> {
        let Some(turn) = self.look.turn else {
            return self.inner.layout();
        };
        let mut layout = self.inner.layout().into_owned();
        layout.layout.position = turn.position();
        if self.look.is_bounded {
            let size = turn.extent(turn.frame.1).size();
            layout.layout.width = Size::px(size.width);
            layout.layout.height = Size::px(size.height);
        } else {
            layout.layout.width = Size::Inner;
            layout.layout.height = Size::Inner;
        }
        Cow::Owned(layout)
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
        let Some(turn) = self.look.turn else {
            return self.inner.measure(context);
        };
        let frame = Size2D::new(turn.frame.0, turn.frame.1);
        let (size, data) = self.inner.measure(LayoutContext {
            area_size: &frame,
            ..context
        })?;
        let height = if self.look.is_bounded {
            turn.frame.1
        } else {
            size.height.max(turn.frame.1)
        };
        Some((turn.extent(height).size(), data))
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
        let Some(turn) = self.look.turn else {
            self.render_looked(context);
            return;
        };
        let (x, y) = turn.center_in(context.layout_node.visible_area());
        let area = Area::new(
            (x - turn.frame.0 / 2., y - turn.frame.1 / 2.).into(),
            turn.frame.into(),
        );
        let mut frame_node = context.layout_node.clone();
        frame_node.area = area;
        frame_node.inner_area = area.cast_unit();
        let context = RenderContext {
            layout_node: &frame_node,
            ..context
        };
        let canvas = context.canvas;
        let count = canvas.save();
        canvas.rotate(turn.degrees, Some(SkPoint::new(x, y)));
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
