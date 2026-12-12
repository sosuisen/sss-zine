//! The screen of sss-zine.
//!
//! This crate turns what the artist does into events for the model (`sss-zine-core`) and
//! draws the state of the model.

use std::{cell::RefCell, collections::HashMap, path::PathBuf, rc::Rc, sync::Arc};

use freya::{elements::image::ImageHandle, engine::prelude::AlphaType, prelude::*};
use sss_zine_core::{
    Event as ModelEvent, ImageObject, Model, ObjectId, SHEET_SIZE_PRESETS, SelectedEvent,
    SheetSize, SheetSizePreset, sheet_point,
};

const NO_PRESET: &str = "ユーザー指定値";

const DIALOG_WIDTH: f32 = 360.;

/// Returns the root of the screen.
///
/// Shows the sheet size dialog until the sheet is made, and the sheet after that.
/// `settings_dir` is the folder that keeps the size of the last sheet.
pub fn root(settings_dir: PathBuf) -> impl IntoElement {
    let model = use_state(move || Model::new(settings_dir));

    let has_sheet = model.read().sheet().is_some();
    if has_sheet {
        SheetView { model }.into_element()
    } else {
        SheetSizeDialog { model }.into_element()
    }
}

#[derive(PartialEq)]
struct SheetSizeDialog {
    model: State<Model>,
}

impl Component for SheetSizeDialog {
    fn render(&self) -> impl IntoElement {
        let mut model = self.model;
        let last = model.peek().last_sheet_size();
        let width = use_state(move || last.width().to_string());
        let height = use_state(move || last.height().to_string());

        let size = SheetSize::parse(&width.read(), &height.read());

        let on_create = move |_| {
            let size = SheetSize::parse(&width.read(), &height.read())
                .expect("contract: the create button is disabled while the fields are wrong");
            model.write().handle(ModelEvent::CreateSheet(size));
        };

        let mut dialog = rect()
            .width(Size::px(DIALOG_WIDTH))
            .padding(24.)
            .spacing(12.)
            .cross_align(Alignment::Center)
            .corner_radius(8.)
            .background((255, 255, 255))
            .color((0, 0, 0))
            .child(label().font_size(20.).text("台紙サイズ"))
            .child(preset_menu(size.ok(), width, height))
            .child(side_field("横", width))
            .child(side_field("縦", height));
        if size.is_err() {
            dialog = dialog.child(
                label()
                    .color((200, 0, 0))
                    .text_align(TextAlign::Center)
                    .text(invalid_size_text()),
            );
        }
        dialog = dialog.child(
            Button::new()
                .enabled(size.is_ok())
                .on_press(on_create)
                .child("作成"),
        );

        rect()
            .expanded()
            .center()
            .background((90, 90, 90))
            .child(dialog)
    }
}

fn invalid_size_text() -> String {
    format!(
        "横と縦は、1pxから{}pxまでの整数で入力してください。",
        SheetSize::MAX_SIDE
    )
}

fn preset_menu(
    size: Option<SheetSize>,
    mut width: State<String>,
    mut height: State<String>,
) -> impl IntoElement {
    let selected = size.and_then(SheetSizePreset::matching);
    let selected_text = selected.map_or(NO_PRESET.to_string(), preset_text);

    Select::new()
        .selected_item(label().text(selected_text))
        .children(SHEET_SIZE_PRESETS.iter().map(|preset| {
            MenuItem::new()
                .selected(selected == Some(preset))
                .on_press(move |_| {
                    width.set(preset.size().width().to_string());
                    height.set(preset.size().height().to_string());
                })
                .child(preset_text(preset))
                .into_element()
        }))
}

fn preset_text(preset: &SheetSizePreset) -> String {
    let size = preset.size();
    format!("{} - {}x{}", preset.name(), size.width(), size.height())
}

fn side_field(name: &'static str, mut value: State<String>) -> impl IntoElement {
    let on_validate = |validator: InputValidator| {
        let is_digits = SheetSize::side_input(&validator.text()).is_some();
        validator.set_valid(is_digits);
    };
    let setter = WritableSetter::new(value, move |text: String| {
        let digits = SheetSize::side_input(&text)
            .expect("contract: the field refuses text that is not digits");
        value.set(digits);
    });

    rect()
        .horizontal()
        .cross_align(Alignment::Center)
        .spacing(8.)
        .child(label().text(name))
        .child(
            Input::new(setter)
                .on_validate(on_validate)
                .width(Size::px(120.)),
        )
        .child(label().text("px"))
}

const SHEET_MARGIN: f32 = 16.;

#[derive(PartialEq)]
struct SheetView {
    model: State<Model>,
}

impl Component for SheetView {
    fn render(&self) -> impl IntoElement {
        let mut model = self.model;
        let mut area = use_state(|| None::<(f32, f32)>);
        let mut sheet_origin = use_state(|| None::<(f32, f32)>);
        let mut is_file_over = use_state(|| false);
        let handles = use_hook(ImageHandles::default);
        let mut grab = use_state(|| None::<(f32, f32)>);

        let model_ref = model.read();
        let sheet = model_ref
            .sheet()
            .expect("contract: the sheet screen is shown after the sheet is made");
        let size = sheet.size();
        let selected_image = model_ref.selected_image();
        let selected = selected_image.map(ImageObject::id);

        let measured = *area.read();
        let scale = measured.map(|area| fit_scale(size, area));

        let display_scale = Platform::get().current_window().scale_factor;

        let pointer_on_sheet = move |event: &Event<PointerEventData>| {
            let scale = (*area.peek()).map(|area| fit_scale(size, area))?;
            let origin = (*sheet_origin.peek())?;
            let location = event.global_location();
            sheet_point((location.x as f32, location.y as f32), origin, scale)
        };
        let on_pointer_down = move |event: Event<PointerEventData>| {
            if !event.is_primary() {
                return;
            }
            let Some(point) = pointer_on_sheet(&event) else {
                return;
            };
            let model_ref = model.peek();
            if let Some(image) = model_ref.selected_image()
                && image.contains(point)
            {
                grab.set(Some((
                    point.0 - image.x() as f32,
                    point.1 - image.y() as f32,
                )));
            }
        };
        let on_pointer_move = move |event: Event<PointerEventData>| {
            if let Some(offset) = *grab.peek()
                && let Some(point) = pointer_on_sheet(&event)
            {
                model
                    .write()
                    .selected_mut()
                    .expect("contract: a drag goes on only while an object is selected")
                    .handle(SelectedEvent::Move {
                        x: point.0 - offset.0,
                        y: point.1 - offset.1,
                    });
            }
        };

        let on_file_drop = move |event: Event<FileEventData>| {
            is_file_over.set(false);
            let scale = (*area.peek()).map_or(0., |area| fit_scale(size, area));
            let at = (*sheet_origin.peek()).and_then(|origin| {
                let display_scale = *display_scale.peek();
                let cursor = (
                    (event.cursor.x / display_scale) as f32,
                    (event.cursor.y / display_scale) as f32,
                );
                sheet_point(cursor, origin, scale)
            });
            model.write().handle(ModelEvent::DropFiles {
                paths: event.file_paths.clone(),
                at,
            });
        };

        let mut bar = rect()
            .width(Size::fill())
            .horizontal()
            .spacing(16.)
            .padding(8.)
            .background((60, 60, 60))
            .color((255, 255, 255))
            .child(label().text(format!("{}px × {}px", size.width(), size.height())));
        let mut sheet_area = rect()
            .expanded()
            .center()
            .overflow(Overflow::Clip)
            .on_sized(move |event: Event<SizedEventData>| {
                area.set_if_modified(Some((event.area.width(), event.area.height())));
            });
        if let Some(scale) = scale {
            bar = bar.child(label().text(format!("{}%", (scale * 100.).round())));
            let mut sheet_rect = rect()
                .a11y_role(AccessibilityRole::Canvas)
                .a11y_alt("台紙")
                .width(Size::px(size.width() as f32 * scale))
                .height(Size::px(size.height() as f32 * scale))
                .background((255, 255, 255))
                .overflow(Overflow::Clip)
                .on_pointer_down(on_pointer_down)
                .on_sized(move |event: Event<SizedEventData>| {
                    sheet_origin.set_if_modified(Some((event.area.min_x(), event.area.min_y())));
                })
                .children(sheet.images().iter().enumerate().map(|(index, image)| {
                    image_view(image, handles.of(image), scale, object_layer(index))
                }))
                .maybe_child(selected_image.map(|image| {
                    selection_frame(image, scale, object_layer(sheet.images().len()))
                }));
            if *is_file_over.read() {
                sheet_rect = sheet_rect.border(
                    Border::new()
                        .fill((0, 120, 255))
                        .width(4.)
                        .alignment(BorderAlignment::Outer),
                );
            }
            sheet_area = sheet_area.child(sheet_rect);
        }

        rect()
            .expanded()
            .horizontal()
            .content(Content::Flex)
            .background((90, 90, 90))
            .on_file_drop(on_file_drop)
            .on_global_pointer_move(on_pointer_move)
            .on_global_pointer_up(move |event: Event<PointerEventData>| {
                if event.is_primary() {
                    grab.set_if_modified(None);
                }
            })
            .on_global_file_hover(move |_| is_file_over.set(true))
            .on_global_file_hover_cancelled(move |_| is_file_over.set(false))
            .child(
                rect()
                    .width(Size::flex(1.))
                    .height(Size::fill())
                    .overflow(Overflow::Clip)
                    .child(bar)
                    .child(sheet_area),
            )
            .child(object_panel(sheet.images(), &handles, selected, model))
    }
}

const OBJECT_PANEL_WIDTH: f32 = 240.;

const THUMBNAIL_HEIGHT: f32 = 80.;

fn object_panel(
    images: &[ImageObject],
    handles: &ImageHandles,
    selected: Option<ObjectId>,
    model: State<Model>,
) -> Element {
    let mut panel = rect()
        .a11y_role(AccessibilityRole::List)
        .a11y_alt("オブジェクトパネル")
        .width(Size::px(OBJECT_PANEL_WIDTH))
        .height(Size::fill())
        .background((45, 45, 45))
        .color((255, 255, 255));
    if images.is_empty() {
        panel = panel.child(
            rect()
                .width(Size::fill())
                .padding(8.)
                .child(label().text("オブジェクトはありません")),
        );
    } else {
        panel = panel.child(
            ScrollView::new()
                .width(Size::fill())
                .height(Size::fill())
                .children(images.iter().rev().map(|image| {
                    let is_selected = selected == Some(image.id());
                    object_item(image, handles.of(image), is_selected, model)
                })),
        );
    }
    panel.into_element()
}

fn object_item(
    object: &ImageObject,
    handle: ImageHandle,
    is_selected: bool,
    mut model: State<Model>,
) -> Element {
    let name = object.file_name();
    let id = object.id();
    let background = if is_selected {
        SELECTION_COLOR
    } else {
        (45, 45, 45)
    };
    rect()
        .key(id)
        .a11y_role(AccessibilityRole::ListItem)
        .a11y_alt(name.clone())
        .a11y_builder(move |node| node.set_selected(is_selected))
        .background(background)
        .on_press(move |_| model.write().handle(ModelEvent::ClickObject(id)))
        .width(Size::fill())
        .padding(8.)
        .spacing(4.)
        .child(
            image(handle)
                .a11y_alt("サムネイル")
                .width(Size::fill())
                .height(Size::px(THUMBNAIL_HEIGHT)),
        )
        .child(
            label()
                .width(Size::fill())
                .max_lines(1)
                .text_overflow(TextOverflow::Ellipsis)
                .text(name),
        )
        .into_element()
}

fn fit_scale(size: SheetSize, area: (f32, f32)) -> f32 {
    size.fit_scale(area.0 - 2. * SHEET_MARGIN, area.1 - 2. * SHEET_MARGIN)
}

fn object_layer(index: usize) -> i16 {
    i16::try_from(index).unwrap_or(i16::MAX)
}

const SELECTION_COLOR: (u8, u8, u8) = (0, 120, 255);

fn selection_frame(object: &ImageObject, scale: f32, layer: i16) -> Element {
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

fn image_view(object: &ImageObject, handle: ImageHandle, scale: f32, layer: i16) -> Element {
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
        .into_element()
}

#[derive(Clone, Default)]
struct ImageHandles(Rc<RefCell<HashMap<ObjectId, ImageHandle>>>);

impl ImageHandles {
    fn of(&self, image: &ImageObject) -> ImageHandle {
        self.0
            .borrow_mut()
            .entry(image.id())
            .or_insert_with(|| image_handle(image))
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
        image.width(),
        image.height(),
        Bytes::from_owner(Pixels(image.pixels().clone())),
        AlphaType::Unpremul,
    )
    .expect("contract: the pixels of an image fill its width and height")
}
