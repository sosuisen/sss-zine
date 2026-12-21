use std::{any::Any, borrow::Cow, rc::Rc};

use freya::{
    engine::prelude::{BlendMode as SkBlendMode, Canvas, Paint, SaveLayerRec, SkPoint, SkRect},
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
use sss_zine_core::ObjectGeometry;
use sss_zine_document::{BlendMode, Object, Opacity, Rotation, SheetSize, TextObject, WritingMode};
use sss_zine_render::{Resources, draw_object};

#[cfg(feature = "testing")]
use crate::edited_text::EditedText;

#[derive(Clone, Copy, PartialEq, Debug)]
pub(crate) struct Look {
    opacity: Opacity,
    blend: BlendMode,
    is_bounded: bool,
    turn: Option<Turn>,
    mirror: Option<Mirror>,
}

#[derive(Clone, Copy, PartialEq, Debug)]
struct Mirror {
    horizontal: bool,
    vertical: bool,
    frame: (f32, f32),
}

impl Mirror {
    fn of(object: &Object, scale: f32) -> Option<Self> {
        let (horizontal, vertical) = (
            object.is_flipped_horizontally(),
            object.is_flipped_vertically(),
        );
        (horizontal || vertical).then(|| Self {
            horizontal,
            vertical,
            frame: (
                object.width() as f32 * scale,
                object.height() as f32 * scale,
            ),
        })
    }

    fn apply(self, canvas: &Canvas, center: (f32, f32)) {
        let sign = |is_flipped: bool| if is_flipped { -1. } else { 1. };
        canvas.translate(center);
        canvas.scale((sign(self.horizontal), sign(self.vertical)));
        canvas.translate((-center.0, -center.1));
    }
}

#[derive(Clone, Copy, PartialEq, Debug)]
struct Turn {
    degrees: f32,
    at: (f32, f32),
    frame: (f32, f32),
    paper: (f32, f32),
}

impl Turn {
    fn of(object: &Object, sheet: SheetSize, scale: f32) -> Option<Self> {
        let rotation = object.rotation();
        (rotation != Rotation::ZERO).then(|| Self {
            degrees: rotation.degrees() as f32,
            at: (object.x() as f32 * scale, object.y() as f32 * scale),
            frame: (
                object.width() as f32 * scale,
                object.height() as f32 * scale,
            ),
            paper: (sheet.width() as f32 * scale, sheet.height() as f32 * scale),
        })
    }

    fn scaled(self, factor: f64) -> Self {
        let factor = factor as f32;
        Self {
            frame: (self.frame.0 * factor, self.frame.1 * factor),
            ..self
        }
    }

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

    fn cover(self, height: f32) -> Size2D {
        let (sin, cos) = self.sin_cos();
        let (sin, cos) = (sin.abs(), cos.abs());
        let width = self.frame.0;
        Size2D::new(width * cos + height * sin, width * sin + height * cos)
    }

    fn upright_height(self, cover: Size2D) -> f32 {
        upright_from(self.degrees, self.frame.0, cover)
    }

    fn holds(self, area: Area, point: (f32, f32)) -> bool {
        let (x, y) = self.center_in(area);
        let (sin, cos) = self.sin_cos();
        let (dx, dy) = (point.0 - x, point.1 - y);
        let (along, across) = (dx * cos + dy * sin, dy * cos - dx * sin);
        let (half_width, half_height) = (self.frame.0 / 2., self.frame.1 / 2.);
        (-half_width..half_width).contains(&along)
            && (-half_height..self.upright_height(area.size) - half_height).contains(&across)
    }

    fn half_cover(self) -> (f32, f32) {
        let cover = self.cover(self.frame.1);
        (cover.width / 2., cover.height / 2.)
    }

    fn position(self) -> Position {
        let (half_width, half_height) = self.half_cover();
        let (x, y) = self.center();
        let position = Position::new_absolute();
        let position = if self.grows_left() {
            position.right(self.paper.0 - x - half_width)
        } else {
            position.left(x - half_width)
        };
        if self.grows_up() {
            position.bottom(self.paper.1 - y - half_height)
        } else {
            position.top(y - half_height)
        }
    }

    fn center_in(self, area: Area) -> (f32, f32) {
        let (half_width, half_height) = self.half_cover();
        let x = if self.grows_left() {
            area.max_x() - half_width
        } else {
            area.min_x() + half_width
        };
        let y = if self.grows_up() {
            area.max_y() - half_height
        } else {
            area.min_y() + half_height
        };
        (x, y)
    }
}

impl Look {
    pub(crate) fn of(object: &Object, sheet: SheetSize, scale: f32) -> Self {
        Self {
            opacity: object.opacity(),
            blend: object.blend(),
            is_bounded: object.as_text().is_none(),
            turn: Turn::of(object, sheet, scale),
            mirror: Mirror::of(object, scale),
        }
    }

    pub(crate) fn frame_of(object: &Object, sheet: SheetSize, scale: f32) -> Self {
        Self {
            opacity: Opacity::FULL,
            blend: BlendMode::Normal,
            is_bounded: true,
            turn: Turn::of(object, sheet, scale),
            mirror: None,
        }
    }

    pub(crate) fn strip_of(
        object: &Object,
        sheet: SheetSize,
        scale: f32,
        strip: (f32, f32, f32, f32),
    ) -> Self {
        let (left, top, width, height) = strip;
        let center = object.turned(((left + width / 2.) / scale, (top + height / 2.) / scale));
        Self {
            turn: Turn::of(object, sheet, scale).map(|turn| Turn {
                at: (
                    center.0 * scale - width / 2.,
                    center.1 * scale - height / 2.,
                ),
                frame: (width, height),
                ..turn
            }),
            ..Self::frame_of(object, sheet, scale)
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

#[derive(Clone)]
pub(crate) struct ObjectPicture {
    pub(crate) object: Rc<Object>,
    pub(crate) scale: f32,
    pub(crate) resources: Rc<Resources>,
}

impl PartialEq for ObjectPicture {
    fn eq(&self, other: &Self) -> bool {
        (Rc::ptr_eq(&self.object, &other.object) || self.object == other.object)
            && self.scale == other.scale
            && Rc::ptr_eq(&self.resources, &other.resources)
    }
}

struct Looked {
    inner: Rc<dyn ElementExt>,
    look: Look,
    picture: Option<ObjectPicture>,
}

pub(crate) fn with_look(element: Element, look: Look) -> Element {
    wrap(element, look, None)
}

pub(crate) fn with_picture(element: Element, sheet: SheetSize, picture: ObjectPicture) -> Element {
    let look = Look::of(&picture.object, sheet, picture.scale);
    wrap(element, look, Some(picture))
}

fn wrap(element: Element, look: Look, picture: Option<ObjectPicture>) -> Element {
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
                picture,
            }),
            elements,
        },
        component @ Element::Component { .. } => component,
    }
}

pub(crate) fn upright_height(rotation: Rotation, width: f32, cover: Size2D) -> f32 {
    if rotation == Rotation::ZERO {
        return cover.height;
    }
    upright_from(rotation.degrees() as f32, width, cover)
}

fn upright_from(degrees: f32, width: f32, cover: Size2D) -> f32 {
    let (sin, cos) = degrees.to_radians().sin_cos();
    (cover.width + cover.height) / (sin.abs() + cos.abs()) - width
}

/// A text object as an element of the screen shows it, for the tests.
#[cfg(feature = "testing")]
pub struct ShownText {
    /// The text object that is drawn. While it is edited, its text holds the characters that
    /// are being composed, too.
    pub text: TextObject,
    /// The number of logical pixels of the screen for one pixel of the sheet.
    pub scale: f32,
    /// The place of the caret, when the text is edited.
    pub caret: Option<usize>,
    /// The two ends of the chosen characters.
    pub selection: Option<(usize, usize)>,
    /// The two ends of the characters that are being composed.
    pub composing: Option<(usize, usize)>,
    resources: Rc<Resources>,
}

#[cfg(feature = "testing")]
impl ShownText {
    /// Returns the layout that draws the text at a display scale of 1.
    pub fn layout(&self) -> Rc<sss_zine_render::TextLayout> {
        self.resources.text_layout(&self.text, self.scale)
    }
}

/// Returns the text object that `element` shows, looking inside the element that draws an
/// object with its opacity.
///
/// Returns [`None`] when `element` does not show a text object.
#[cfg(feature = "testing")]
pub fn shown_text_of(element: &dyn ElementExt) -> Option<ShownText> {
    let looked = (element as &dyn Any).downcast_ref::<Looked>()?;
    if let Some((text, picture)) = looked.text() {
        return Some(ShownText {
            text: text.clone(),
            scale: picture.scale,
            caret: None,
            selection: None,
            composing: None,
            resources: picture.resources.clone(),
        });
    }
    let edited = (looked.inner.as_ref() as &dyn Any).downcast_ref::<EditedText>()?;
    let (text, scale, marks, resources) = edited.shown();
    Some(ShownText {
        text: text.clone(),
        scale,
        caret: marks.caret.map(|caret| caret.index),
        selection: marks.selection,
        composing: marks.composing,
        resources: resources.clone(),
    })
}

impl Looked {
    fn of(other: &Rc<dyn ElementExt>) -> Option<&Self> {
        (other.as_ref() as &dyn Any).downcast_ref::<Self>()
    }

    fn text(&self) -> Option<(&TextObject, &ObjectPicture)> {
        let picture = self.picture.as_ref()?;
        Some((picture.object.as_text()?, picture))
    }

    fn horizontal_text(&self) -> Option<(&TextObject, &ObjectPicture)> {
        self.text()
            .filter(|(text, _)| text.writing_mode() == WritingMode::HorizontalTb)
    }

    fn measure_inner(&self, context: LayoutContext) -> Option<(Size2D, Rc<dyn Any>)> {
        let Some((text, picture)) = self.text() else {
            return self.inner.measure(context);
        };
        let scale = picture.scale * context.scale_factor as f32;
        let height = picture.resources.text_layout(text, scale).height();
        Some((Size2D::new(context.area_size.width, height), Rc::new(())))
    }
}

impl ElementExt for Looked {
    fn changed(&self, other: &Rc<dyn ElementExt>) -> bool {
        Self::of(other).is_none_or(|other| {
            self.look != other.look
                || self.picture != other.picture
                || self.inner.changed(&other.inner)
        })
    }

    fn diff(&self, other: &Rc<dyn ElementExt>) -> DiffModifies {
        let Some(other) = Self::of(other) else {
            return DiffModifies::all();
        };
        let mut diff = self.inner.diff(&other.inner);
        if self.look != other.look || self.picture != other.picture {
            diff.insert(DiffModifies::STYLE);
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
            let size = turn.cover(turn.frame.1);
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
            return self.measure_inner(context);
        };
        let turn = turn.scaled(context.scale_factor);
        let frame = Size2D::new(turn.frame.0, turn.frame.1);
        let (size, data) = self.measure_inner(LayoutContext {
            area_size: &frame,
            ..context
        })?;
        let height = if self.look.is_bounded {
            turn.frame.1
        } else {
            size.height.max(turn.frame.1)
        };
        Some((turn.cover(height), data))
    }

    fn is_transparent(&self) -> bool {
        let is_drawn = self
            .picture
            .as_ref()
            .and_then(|picture| picture.object.as_drawing())
            .is_some_and(|drawing| drawing.svg().is_some());
        !is_drawn && self.style().background == Fill::Color(Color::TRANSPARENT)
    }

    fn should_hook_measurement(&self) -> bool {
        self.text().is_some() || self.inner.should_hook_measurement()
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
        let Some(turn) = self.look.turn else {
            return self.inner.is_point_inside(context);
        };
        let turn = turn.scaled(context.scale_factor);
        let cursor = context.cursor.to_f32();
        turn.holds(context.layout_node.visible_area(), (cursor.x, cursor.y))
    }

    fn clip(&self, context: ClipContext) {
        self.inner.clip(context);
    }

    fn render(&self, context: RenderContext) {
        if let Some(picture) = &self.picture {
            self.render_picture(picture, &context);
            return;
        }
        let Some(turn) = self.look.turn else {
            self.render_mirrored(context);
            return;
        };
        let turn = turn.scaled(context.scale_factor);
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
        if let Some(mirror) = self.look.mirror {
            mirror.apply(canvas, (x, y));
        }
        self.render_looked(context);
        canvas.restore_to_count(count);
    }

    fn finish_accessibility(&self, builder: &mut accesskit::Node) {
        if let Some((text, _)) = self.horizontal_text() {
            builder.set_value(text.text());
        }
        self.inner.finish_accessibility(builder);
    }
}

impl Looked {
    fn render_picture(&self, picture: &ObjectPicture, context: &RenderContext) {
        let area = context.layout_node.visible_area();
        let origin = match self.look.turn {
            None => (area.min_x(), area.min_y()),
            Some(turn) => {
                let turn = turn.scaled(context.scale_factor);
                let (x, y) = turn.center_in(area);
                (x - turn.frame.0 / 2., y - turn.frame.1 / 2.)
            }
        };
        let scale = picture.scale * context.scale_factor as f32;
        let object = picture.object.as_ref();
        let canvas = context.canvas;
        let count = canvas.save();
        canvas.translate((
            origin.0 - object.x() as f32 * scale,
            origin.1 - object.y() as f32 * scale,
        ));
        draw_object(canvas, object, scale, &picture.resources);
        canvas.restore_to_count(count);
    }

    fn render_mirrored(&self, context: RenderContext) {
        let Some(mirror) = self.look.mirror else {
            self.render_looked(context);
            return;
        };
        let factor = context.scale_factor as f32;
        let area = context.layout_node.visible_area();
        let center = (
            area.min_x() + mirror.frame.0 * factor / 2.,
            area.min_y() + mirror.frame.1 * factor / 2.,
        );
        let canvas = context.canvas;
        let count = canvas.save();
        mirror.apply(canvas, center);
        self.render_looked(context);
        canvas.restore_to_count(count);
    }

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
