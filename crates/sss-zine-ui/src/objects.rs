use std::{cell::RefCell, collections::HashMap, mem, rc::Rc, sync::Arc};

use freya::{
    elements::image::{Image, ImageHandle},
    engine::prelude::AlphaType,
    i18n::t,
    prelude::*,
};
use sss_zine_core::{ObjectGeometry, ResizeHandle};
use sss_zine_document::{
    BackgroundImage, DrawingObject, ImageObject, Object, ObjectId, Rotation, Sheet,
    TextAlign as CoreAlign, TextObject, TextShadow as CoreShadow, WritingMode,
};
use sss_zine_render::Resources;

use crate::{object_look::ObjectPicture, rgb::color_of};

pub(crate) fn sheet_paper(sheet: &Sheet, scale: f32) -> Rect {
    let size = sheet.size();
    rect()
        .width(Size::px(size.width() as f32 * scale))
        .height(Size::px(size.height() as f32 * scale))
        .background(color_of(sheet.background()))
        .overflow(Overflow::Clip)
}

pub(crate) fn text_view(
    object: &TextObject,
    scale: f32,
    layer: i16,
    focus: AccessibilityId,
) -> Rect {
    let frame = match object.writing_mode() {
        WritingMode::HorizontalTb => rect()
            .key(object.id())
            .layer(layer)
            .position(
                Position::new_absolute()
                    .left(object.x() as f32 * scale)
                    .top(object.y() as f32 * scale),
            )
            .width(Size::px(object.width() as f32 * scale))
            .a11y_role(AccessibilityRole::Paragraph),
        WritingMode::VerticalRl => vertical_frame(object, scale, layer),
    };
    frame
        .a11y_alt(t!("text-object"))
        .a11y_id(focus)
        .a11y_focusable(false)
}

#[cfg(feature = "testing")]
pub(crate) fn text_paragraph(object: &TextObject, scale: f32, layer: i16) -> Paragraph {
    text_frame(object, object.font_family(), scale, layer).span(object.text().to_owned())
}

pub(crate) fn vertical_frame(object: &TextObject, scale: f32, layer: i16) -> Rect {
    rect()
        .key(object.id())
        .layer(layer)
        .position(
            Position::new_absolute()
                .left(object.x() as f32 * scale)
                .top(object.y() as f32 * scale),
        )
        .width(Size::px(object.width() as f32 * scale))
        .height(Size::px(object.height() as f32 * scale))
}

pub(crate) fn text_frame(
    object: &TextObject,
    font_family: Option<&str>,
    scale: f32,
    layer: i16,
) -> Paragraph {
    paragraph()
        .key(object.id())
        .layer(layer)
        .position(
            Position::new_absolute()
                .left(object.x() as f32 * scale)
                .top(object.y() as f32 * scale),
        )
        .width(Size::px(object.width() as f32 * scale))
        .color(color_of(object.color()))
        .font_size(object.font_size() as f32 * scale)
        .font_weight(if object.is_bold() {
            FontWeight::BOLD
        } else {
            FontWeight::NORMAL
        })
        .font_slant(if object.is_italic() {
            FontSlant::Italic
        } else {
            FontSlant::Upright
        })
        .text_align(match object.align() {
            CoreAlign::Left => TextAlign::Left,
            CoreAlign::Center => TextAlign::Center,
            CoreAlign::Right => TextAlign::Right,
            CoreAlign::Justify => TextAlign::Justify,
        })
        .letter_spacing(
            object.font_size() as f32 * scale * object.letter_spacing().get() as f32 / 100.,
        )
        .line_height(
            object
                .line_height()
                .get()
                .map(|percent| percent as f32 / 100.),
        )
        .map(font_family, |el, family| el.font_family(family.to_owned()))
        .maybe(object.shadow().is_on(), |el| {
            el.text_shadow(shadow_of(
                object.shadow(),
                object.font_size() as f32 * scale,
            ))
        })
}

pub(crate) fn shadow_of(shadow: CoreShadow, font_size: f32) -> TextShadow {
    let percent = |value: i32| value as f32 * font_size / 100.;
    TextShadow::new(
        color_of(shadow.color()),
        (percent(shadow.x().get()), percent(shadow.y().get())),
        f64::from(shadow.blur().get() as f32 * font_size / 100. / 2.),
    )
}

pub(crate) fn object_layer(index: usize) -> i16 {
    i16::try_from(index.saturating_add(1)).unwrap_or(i16::MAX)
}

pub(crate) const SELECTION_COLOR: (u8, u8, u8) = (0, 120, 255);

pub(crate) fn selection_frame(object: &Object, scale: f32, layer: i16) -> Rect {
    frame_box(object, scale, layer).a11y_alt(t!("selection-frame"))
}

pub(crate) fn selection_line(object: &Object, scale: f32, layer: i16) -> Rect {
    frame_box(object, scale, layer).border(
        Border::new()
            .fill(SELECTION_COLOR)
            .width(2.)
            .alignment(BorderAlignment::Outer),
    )
}

fn frame_box(object: &Object, scale: f32, layer: i16) -> Rect {
    rect()
        .layer(layer)
        .position(
            Position::new_absolute()
                .left(object.x() as f32 * scale)
                .top(object.y() as f32 * scale),
        )
        .width(Size::px(object.width() as f32 * scale))
        .height(Size::px(object.height() as f32 * scale))
}

const HANDLE_SIZE: f32 = 8.;
const HANDLE_COLOR: (u8, u8, u8) = (255, 255, 255);
const MIN_SIDE_FOR_SIDE_HANDLES: f32 = 24.;

/// Returns the handles shown on the frame of the selected object.
///
/// `width` and `height` are the size of the frame on the sheet. `scale` is the view scale.
/// The handles on the top and bottom sides are hidden when the frame is narrower than 24px
/// on screen. The handles on the left and right sides are hidden when the frame is lower
/// than 24px on screen. The handles on the corners are always shown.
pub fn shown_handles(width: f64, height: f64, scale: f32) -> Vec<ResizeHandle> {
    let is_wide = width as f32 * scale >= MIN_SIDE_FOR_SIDE_HANDLES;
    let is_tall = height as f32 * scale >= MIN_SIDE_FOR_SIDE_HANDLES;
    ResizeHandle::ALL
        .into_iter()
        .filter(|handle| match handle {
            ResizeHandle::Top | ResizeHandle::Bottom => is_wide,
            ResizeHandle::Left | ResizeHandle::Right => is_tall,
            _ => true,
        })
        .collect()
}

pub(crate) fn resize_handle(object: &Object, handle: ResizeHandle, scale: f32, layer: i16) -> Rect {
    let (x, y) = object.turned(object.handle_point(handle));
    rect()
        .a11y_alt(handle_name(handle))
        .layer(layer)
        .position(
            Position::new_absolute()
                .left(x * scale - HANDLE_SIZE / 2.)
                .top(y * scale - HANDLE_SIZE / 2.),
        )
        .width(Size::px(HANDLE_SIZE))
        .height(Size::px(HANDLE_SIZE))
        .cursor(resize_cursor(handle, object.rotation()))
        .background(HANDLE_COLOR)
        .border(
            Border::new()
                .fill(SELECTION_COLOR)
                .width(1.)
                .alignment(BorderAlignment::Inner),
        )
}

const ROTATE_HANDLE_SIZE: f32 = 10.;
const ROTATE_HANDLE_DISTANCE: f32 = 24.;

pub(crate) fn rotate_handle(object: &Object, scale: f32, layer: i16) -> Rect {
    let (x, y) = object.turned(object.handle_point(ResizeHandle::Top));
    let (sin, cos) = (object.rotation().degrees() as f32).to_radians().sin_cos();
    let center = (
        x * scale + ROTATE_HANDLE_DISTANCE * sin,
        y * scale - ROTATE_HANDLE_DISTANCE * cos,
    );
    rect()
        .a11y_alt(t!("rotate-handle"))
        .layer(layer)
        .position(
            Position::new_absolute()
                .left(center.0 - ROTATE_HANDLE_SIZE / 2.)
                .top(center.1 - ROTATE_HANDLE_SIZE / 2.),
        )
        .width(Size::px(ROTATE_HANDLE_SIZE))
        .height(Size::px(ROTATE_HANDLE_SIZE))
        .corner_radius(ROTATE_HANDLE_SIZE / 2.)
        .cursor(CursorIcon::Grab)
        .background(HANDLE_COLOR)
        .border(
            Border::new()
                .fill(SELECTION_COLOR)
                .width(1.)
                .alignment(BorderAlignment::Inner),
        )
}

pub(crate) fn resize_cursor(handle: ResizeHandle, rotation: Rotation) -> CursorIcon {
    let pulled = pulled_degrees(handle) + rotation.degrees();
    match (pulled / 45.).round().rem_euclid(4.) as u8 {
        0 => CursorIcon::EwResize,
        1 => CursorIcon::NwseResize,
        2 => CursorIcon::NsResize,
        _ => CursorIcon::NeswResize,
    }
}

fn pulled_degrees(handle: ResizeHandle) -> f64 {
    match handle {
        ResizeHandle::Right => 0.,
        ResizeHandle::BottomRight => 45.,
        ResizeHandle::Bottom => 90.,
        ResizeHandle::BottomLeft => 135.,
        ResizeHandle::Left => 180.,
        ResizeHandle::TopLeft => 225.,
        ResizeHandle::Top => 270.,
        ResizeHandle::TopRight => 315.,
    }
}

fn handle_name(handle: ResizeHandle) -> String {
    match handle {
        ResizeHandle::TopLeft => t!("handle-top-left"),
        ResizeHandle::Top => t!("handle-top"),
        ResizeHandle::TopRight => t!("handle-top-right"),
        ResizeHandle::Right => t!("handle-right"),
        ResizeHandle::BottomRight => t!("handle-bottom-right"),
        ResizeHandle::Bottom => t!("handle-bottom"),
        ResizeHandle::BottomLeft => t!("handle-bottom-left"),
        ResizeHandle::Left => t!("handle-left"),
    }
}

pub(crate) fn object_frame(object: &Object, scale: f32, layer: i16) -> Rect {
    frame_box(object, scale, layer).key(object.id())
}

#[derive(Clone, Default)]
pub(crate) struct TextFocuses(Rc<RefCell<HashMap<ObjectId, AccessibilityId>>>);

impl TextFocuses {
    pub(crate) fn of(&self, text: ObjectId) -> AccessibilityId {
        *self
            .0
            .borrow_mut()
            .entry(text)
            .or_insert_with(AccessibilityId::new_unique)
    }
}

pub(crate) fn background_image_view(
    sheet: &Sheet,
    handles: &ImageHandles,
    scale: f32,
) -> Option<Image> {
    let image = sheet.background_image()?;
    let frame = image.frame(sheet.size());
    Some(
        self::image(handles.of_background(image))
            .layer(0)
            .position(
                Position::new_absolute()
                    .left(frame.x as f32 * scale)
                    .top(frame.y as f32 * scale),
            )
            .width(Size::px(frame.width as f32 * scale))
            .height(Size::px(frame.height as f32 * scale))
            .aspect_ratio(AspectRatio::None),
    )
}

type BackgroundHandle = Option<(Arc<Vec<u8>>, ImageHandle)>;

#[derive(Clone)]
pub(crate) struct ImageHandles {
    objects: Rc<RefCell<HashMap<ObjectId, ImageHandle>>>,
    background: Rc<RefCell<BackgroundHandle>>,
    shown: Rc<RefCell<HashMap<ObjectId, Rc<Object>>>>,
    resources: Rc<Resources>,
}

impl ImageHandles {
    pub(crate) fn new() -> Self {
        Self {
            objects: Rc::default(),
            background: Rc::default(),
            shown: Rc::default(),
            resources: Rc::new(Resources::with_system_fonts()),
        }
    }

    pub(crate) fn show(&self, sheet: &Sheet, resized: Option<ObjectId>) {
        self.resources.prepare(sheet);
        self.resources.hold_bitmap_of(resized);
        self.show_background(sheet.background_image());
        self.show_objects(sheet);
        let mut handles = self.objects.borrow_mut();
        let mut old = mem::take(&mut *handles);
        *handles = sheet
            .objects()
            .iter()
            .filter_map(Object::as_image)
            .map(|image| {
                let handle = old.remove(&image.id());
                let handle = handle.unwrap_or_else(|| {
                    image_handle(image.pixel_width(), image.pixel_height(), image.pixels())
                });
                (image.id(), handle)
            })
            .collect();
    }

    pub(crate) fn of(&self, image: &ImageObject) -> ImageHandle {
        self.objects
            .borrow()
            .get(&image.id())
            .expect("contract: the handles are made for the sheet before an image is drawn")
            .clone()
    }

    pub(crate) fn resources(&self) -> &Rc<Resources> {
        &self.resources
    }

    pub(crate) fn picture_of(&self, object: &Object, scale: f32) -> ObjectPicture {
        let object = self
            .shown
            .borrow()
            .get(&object.id())
            .expect("contract: the handles are made for the sheet before an object is drawn")
            .clone();
        ObjectPicture {
            object,
            scale,
            resources: self.resources.clone(),
        }
    }

    pub(crate) fn thumbnail_painter(&self, drawing: &DrawingObject) -> Option<RenderCallback> {
        if !self.resources.has_picture(drawing) {
            return None;
        }
        let object = self.shown.borrow().get(&drawing.id())?.clone();
        let resources = self.resources.clone();
        Some(RenderCallback::new(move |context| {
            let (RenderTarget::Background { canvas, .. }, Some(drawing)) =
                (&context.target, object.as_drawing())
            else {
                return;
            };
            let size = (context.size.width, context.size.height);
            resources.draw_drawing_thumbnail(canvas, drawing, size, context.scale_factor as f32);
        }))
    }
}

impl ImageHandles {
    fn show_objects(&self, sheet: &Sheet) {
        let mut shown = self.shown.borrow_mut();
        let mut old = mem::take(&mut *shown);
        *shown = sheet
            .objects()
            .iter()
            .map(|object| {
                let kept = old.remove(&object.id()).filter(|kept| **kept == *object);
                (object.id(), kept.unwrap_or_else(|| Rc::new(object.clone())))
            })
            .collect();
    }

    fn show_background(&self, image: Option<&BackgroundImage>) {
        let mut background = self.background.borrow_mut();
        let Some(image) = image else {
            *background = None;
            return;
        };
        if background
            .as_ref()
            .is_some_and(|(pixels, _)| Arc::ptr_eq(pixels, image.pixels()))
        {
            return;
        }
        let handle = image_handle(image.pixel_width(), image.pixel_height(), image.pixels());
        *background = Some((image.pixels().clone(), handle));
    }

    fn of_background(&self, image: &BackgroundImage) -> ImageHandle {
        self.background
            .borrow()
            .as_ref()
            .filter(|(pixels, _)| Arc::ptr_eq(pixels, image.pixels()))
            .map(|(_, handle)| handle.clone())
            .expect(
                "contract: the handles are made for the sheet before the background image is drawn",
            )
    }
}

struct Pixels(Arc<Vec<u8>>);

impl AsRef<[u8]> for Pixels {
    fn as_ref(&self) -> &[u8] {
        &self.0
    }
}

fn image_handle(width: u32, height: u32, pixels: &Arc<Vec<u8>>) -> ImageHandle {
    ImageHandle::from_rgba(
        width,
        height,
        Bytes::from_owner(Pixels(pixels.clone())),
        AlphaType::Unpremul,
    )
    .expect("contract: the pixels of an image fill its pixel width and pixel height")
}
