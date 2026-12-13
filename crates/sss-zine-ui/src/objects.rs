use std::{cell::RefCell, collections::HashMap, mem, rc::Rc, sync::Arc};

use freya::{elements::image::ImageHandle, engine::prelude::AlphaType, prelude::*};
use sss_zine_core::{
    ImageObject, Object, ObjectId, ResizeHandle, Sheet, TextObject, TextSelectedEvent,
};
use sss_zine_dispatcher::{Dispatcher, Store};

use crate::background::color_of;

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
) -> Paragraph {
    text_paragraph(object, scale, layer)
        .a11y_id(focus)
        .a11y_focusable(false)
}

pub(crate) fn text_paragraph(object: &TextObject, scale: f32, layer: i16) -> Paragraph {
    paragraph()
        .key(object.id())
        .layer(layer)
        .a11y_alt("テキストのオブジェクト")
        .position(
            Position::new_absolute()
                .left(object.x() as f32 * scale)
                .top(object.y() as f32 * scale),
        )
        .width(Size::px(object.width() as f32 * scale))
        .color((0, 0, 0))
        .font_size(object.font_size() as f32 * scale)
        .map(object.font_family(), |el, family| {
            el.font_family(family.to_owned())
        })
        .span(object.text().to_owned())
}

pub(crate) fn selected_text_view(
    object: &TextObject,
    mut composition: State<String>,
    scale: f32,
    layer: i16,
    focus: AccessibilityId,
    mut store: State<Store>,
    dispatcher: State<Dispatcher>,
) -> Element {
    let composing = composition.read().clone();
    let caret = object.text().encode_utf16().count() + composing.encode_utf16().count();
    let mut change = move |text: String| {
        if let Some(mut selected) = dispatcher.peek().selected_text(&mut store.write()) {
            selected.dispatch(TextSelectedEvent::TextChanged(text));
        }
    };
    let current = object.text().to_owned();
    text_view(object, scale, layer, focus)
        .span(Span::new(composing).text_decoration(TextDecoration::Underline))
        .cursor_index(caret)
        .cursor_color((0, 0, 0))
        .a11y_focusable(true)
        .a11y_role(AccessibilityRole::MultilineTextInput)
        .on_key_down(move |event: Event<KeyboardEventData>| {
            let has_shortcut_key = event
                .modifiers
                .intersects(Modifiers::CONTROL | Modifiers::META);
            let mut text = current.clone();
            match &event.key {
                Key::Character(characters) if !has_shortcut_key => text.push_str(characters),
                Key::Named(NamedKey::Backspace) => {
                    text.pop();
                }
                Key::Named(NamedKey::Enter) => text.push('\n'),
                _ => return,
            }
            change(text);
        })
        .on_ime_preedit(move |event: Event<ImePreeditEventData>| {
            composition.set(event.text.clone());
        })
        .into_element()
}

pub(crate) fn object_layer(index: usize) -> i16 {
    i16::try_from(index).unwrap_or(i16::MAX)
}

pub(crate) const SELECTION_COLOR: (u8, u8, u8) = (0, 120, 255);

pub(crate) fn selection_frame(object: &Object, scale: f32, layer: i16) -> Element {
    rect()
        .a11y_alt("選択の枠")
        .layer(layer)
        .position(
            Position::new_absolute()
                .left(object.x() as f32 * scale)
                .top(object.y() as f32 * scale),
        )
        .width(Size::px(object.width() as f32 * scale))
        .height(Size::px(object.height() as f32 * scale))
        .border(
            Border::new()
                .fill(SELECTION_COLOR)
                .width(2.)
                .alignment(BorderAlignment::Outer),
        )
        .into_element()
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
pub fn shown_handles(width: u32, height: u32, scale: f32) -> Vec<ResizeHandle> {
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
    let (x, y) = object.handle_point(handle);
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
        .cursor(resize_cursor(handle))
        .background(HANDLE_COLOR)
        .border(
            Border::new()
                .fill(SELECTION_COLOR)
                .width(1.)
                .alignment(BorderAlignment::Inner),
        )
}

pub(crate) fn resize_cursor(handle: ResizeHandle) -> CursorIcon {
    match handle {
        ResizeHandle::TopLeft | ResizeHandle::BottomRight => CursorIcon::NwseResize,
        ResizeHandle::TopRight | ResizeHandle::BottomLeft => CursorIcon::NeswResize,
        ResizeHandle::Top | ResizeHandle::Bottom => CursorIcon::NsResize,
        ResizeHandle::Left | ResizeHandle::Right => CursorIcon::EwResize,
    }
}

fn handle_name(handle: ResizeHandle) -> &'static str {
    match handle {
        ResizeHandle::TopLeft => "左上のハンドル",
        ResizeHandle::Top => "上のハンドル",
        ResizeHandle::TopRight => "右上のハンドル",
        ResizeHandle::Right => "右のハンドル",
        ResizeHandle::BottomRight => "右下のハンドル",
        ResizeHandle::Bottom => "下のハンドル",
        ResizeHandle::BottomLeft => "左下のハンドル",
        ResizeHandle::Left => "左のハンドル",
    }
}

pub(crate) fn image_view(
    object: &ImageObject,
    handle: ImageHandle,
    scale: f32,
    layer: i16,
) -> Element {
    image(handle)
        .key(object.id())
        .layer(layer)
        .a11y_alt("画像")
        .position(
            Position::new_absolute()
                .left(object.x() as f32 * scale)
                .top(object.y() as f32 * scale),
        )
        .width(Size::px(object.width() as f32 * scale))
        .height(Size::px(object.height() as f32 * scale))
        .aspect_ratio(AspectRatio::None)
        .into_element()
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

#[derive(Clone, Default)]
pub(crate) struct ImageHandles(Rc<RefCell<HashMap<ObjectId, ImageHandle>>>);

impl ImageHandles {
    pub(crate) fn show(&self, sheet: &Sheet) {
        let mut handles = self.0.borrow_mut();
        let mut old = mem::take(&mut *handles);
        *handles = sheet
            .objects()
            .iter()
            .filter_map(Object::as_image)
            .map(|image| {
                let handle = old.remove(&image.id());
                (image.id(), handle.unwrap_or_else(|| image_handle(image)))
            })
            .collect();
    }

    pub(crate) fn of(&self, image: &ImageObject) -> ImageHandle {
        self.0
            .borrow()
            .get(&image.id())
            .expect("contract: the handles are made for the sheet before an image is drawn")
            .clone()
    }
}

struct Pixels(Arc<Vec<u8>>);

impl AsRef<[u8]> for Pixels {
    fn as_ref(&self) -> &[u8] {
        &self.0
    }
}

fn image_handle(image: &ImageObject) -> ImageHandle {
    ImageHandle::from_rgba(
        image.pixel_width(),
        image.pixel_height(),
        Bytes::from_owner(Pixels(image.pixels().clone())),
        AlphaType::Unpremul,
    )
    .expect("contract: the pixels of an image fill its pixel width and pixel height")
}
