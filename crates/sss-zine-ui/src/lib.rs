//! The screen of sss-zine.
//!
//! This crate turns what the artist does into events for the model (`sss-zine-core`) and
//! draws the state of the model.
//! Every event goes to the model through the dispatcher (`sss-zine-dispatcher`).

use std::{cell::RefCell, collections::HashMap, rc::Rc, sync::Arc};

use freya::{elements::image::ImageHandle, engine::prelude::AlphaType, prelude::*};
use sss_zine_core::{
    Event as ModelEvent, ImageObject, Object, ObjectId, SHEET_SIZE_PRESETS, SelectedEvent,
    Selection, SheetSize, SheetSizePreset, TextObject, TextSelectedEvent,
};
use sss_zine_dispatcher::{Dispatcher, Store};

const NO_PRESET: &str = "ユーザー指定値";

const DIALOG_WIDTH: f32 = 360.;

/// Returns the root of the screen.
///
/// Shows the sheet size dialog until the sheet is made, and the sheet after that.
/// `store` keeps the model that the screen starts from. The screen only reads the model.
/// Every event of the screen goes to the model through `dispatcher`.
pub fn root(store: Store, dispatcher: Dispatcher) -> impl IntoElement {
    let dispatcher = use_state(move || dispatcher);
    let store = use_state(move || store);

    let has_sheet = store.read().model().sheet().is_some();
    if has_sheet {
        SheetView { store, dispatcher }.into_element()
    } else {
        SheetSizeDialog { store, dispatcher }.into_element()
    }
}

fn send(mut store: State<Store>, dispatcher: State<Dispatcher>, event: ModelEvent) {
    dispatcher.peek().dispatch(&mut store.write(), event);
}

#[derive(PartialEq)]
struct SheetSizeDialog {
    store: State<Store>,
    dispatcher: State<Dispatcher>,
}

impl Component for SheetSizeDialog {
    fn render(&self) -> impl IntoElement {
        let store = self.store;
        let dispatcher = self.dispatcher;
        let last = store.peek().model().last_sheet_size();
        let width = use_state(move || last.width().to_string());
        let height = use_state(move || last.height().to_string());

        let size = SheetSize::parse(&width.read(), &height.read());

        let on_create = move |_| {
            let size = SheetSize::parse(&width.read(), &height.read())
                .expect("contract: the create button is disabled while the fields are wrong");
            send(store, dispatcher, ModelEvent::SheetSizeChosen(size));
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

#[derive(PartialEq)]
struct SheetView {
    store: State<Store>,
    dispatcher: State<Dispatcher>,
}

impl Component for SheetView {
    fn render(&self) -> impl IntoElement {
        let mut store = self.store;
        let dispatcher = self.dispatcher;
        let mut sheet_origin = use_state(|| None::<(f32, f32)>);
        let mut is_file_over = use_state(|| false);
        let handles = use_hook(ImageHandles::default);
        let mut grab = use_state(|| None::<(f32, f32)>);
        let text_focuses = use_hook(TextFocuses::default);
        let text_focus = match store.read().model().selection() {
            Selection::TextSelected(id) => Some(text_focuses.of(id)),
            Selection::NoSelection | Selection::ImageSelected(_) => None,
        };
        let is_text_focused = text_focus.is_some_and(|text_focus| text_focus.is_focused());
        use_side_effect_with_deps(&(text_focus, is_text_focused), |(text_focus, _)| {
            if let Some(text_focus) = text_focus {
                text_focus.request_focus();
            }
        });

        let store_ref = store.read();
        let model_ref = store_ref.model();
        let sheet = model_ref
            .sheet()
            .expect("contract: the sheet screen is shown after the sheet is made");
        let size = sheet.size();
        let selected_object = model_ref.selected_object();
        let selected = selected_object.map(Object::id);

        let scale = model_ref.scale();

        let display_scale = Platform::get().current_window().scale_factor;

        let pointer_on_sheet = move |event: &Event<PointerEventData>| {
            let origin = (*sheet_origin.peek())?;
            let location = event.global_location();
            store
                .peek()
                .model()
                .sheet_point((location.x as f32, location.y as f32), origin)
        };
        let on_pointer_down = move |event: Event<PointerEventData>| {
            if !event.is_primary() {
                return;
            }
            let Some(point) = pointer_on_sheet(&event) else {
                return;
            };
            let store_ref = store.peek();
            let model_ref = store_ref.model();
            if let Some(object) = model_ref.selected_object()
                && object.contains(point)
            {
                grab.set(Some((
                    point.0 - object.x() as f32,
                    point.1 - object.y() as f32,
                )));
            }
        };
        let on_pointer_move = move |event: Event<PointerEventData>| {
            if let Some(offset) = *grab.peek()
                && let Some(point) = pointer_on_sheet(&event)
            {
                dispatcher
                    .peek()
                    .selected(&mut store.write())
                    .expect("contract: a drag goes on only while an object is selected")
                    .dispatch(SelectedEvent::Dragged {
                        x: point.0 - offset.0,
                        y: point.1 - offset.1,
                    });
            }
        };

        let on_file_drop = move |event: Event<FileEventData>| {
            is_file_over.set(false);
            let at = (*sheet_origin.peek()).and_then(|origin| {
                let display_scale = *display_scale.peek();
                let cursor = (
                    (event.cursor.x / display_scale) as f32,
                    (event.cursor.y / display_scale) as f32,
                );
                store.peek().model().sheet_point(cursor, origin)
            });
            send(
                store,
                dispatcher,
                ModelEvent::FilesDropped {
                    paths: event.file_paths.clone(),
                    at,
                },
            );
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
                let size = (event.area.width(), event.area.height());
                if store.peek().model().view_size() != Some(size) {
                    send(
                        store,
                        dispatcher,
                        ModelEvent::ViewResized {
                            width: size.0,
                            height: size.1,
                        },
                    );
                }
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
                .children(sheet.objects().iter().enumerate().map(|(index, object)| {
                    let layer = object_layer(index);
                    match object {
                        Object::Image(image) => image_view(image, handles.of(image), scale, layer),
                        Object::Text(text) => {
                            let focus = text_focuses.of(text.id());
                            if selected == Some(text.id()) {
                                let composition = model_ref.composition().to_owned();
                                selected_text_view(
                                    text,
                                    composition,
                                    scale,
                                    layer,
                                    focus,
                                    store,
                                    dispatcher,
                                )
                            } else {
                                text_view(text, scale, layer, focus).into_element()
                            }
                        }
                    }
                }))
                .maybe_child(selected_object.map(|object| {
                    selection_frame(object, scale, object_layer(sheet.objects().len()))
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
            .child(object_panel(
                sheet.objects(),
                &handles,
                selected,
                store,
                dispatcher,
            ))
    }
}

const OBJECT_PANEL_WIDTH: f32 = 240.;

const THUMBNAIL_HEIGHT: f32 = 80.;

fn object_panel(
    objects: &[Object],
    handles: &ImageHandles,
    selected: Option<ObjectId>,
    store: State<Store>,
    dispatcher: State<Dispatcher>,
) -> Element {
    let mut panel = rect()
        .a11y_role(AccessibilityRole::List)
        .a11y_alt("オブジェクトパネル")
        .width(Size::px(OBJECT_PANEL_WIDTH))
        .height(Size::fill())
        .background((45, 45, 45))
        .color((255, 255, 255))
        .child(
            rect().width(Size::fill()).padding(8.).child(
                Button::new()
                    .on_press(move |_| send(store, dispatcher, ModelEvent::AddTextPressed))
                    .child("テキストを追加"),
            ),
        );
    if objects.is_empty() {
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
                .children(objects.iter().rev().map(|object| {
                    let is_selected = selected == Some(object.id());
                    match object {
                        Object::Image(image) => {
                            image_item(image, handles.of(image), is_selected, store, dispatcher)
                        }
                        Object::Text(text) => text_item(text, is_selected, store, dispatcher),
                    }
                })),
        );
    }
    panel.into_element()
}

fn image_item(
    object: &ImageObject,
    handle: ImageHandle,
    is_selected: bool,
    store: State<Store>,
    dispatcher: State<Dispatcher>,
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
        .on_press(move |_| send(store, dispatcher, ModelEvent::ObjectClicked(id)))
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

fn text_item(
    object: &TextObject,
    is_selected: bool,
    store: State<Store>,
    dispatcher: State<Dispatcher>,
) -> Element {
    let text = object.text().to_owned();
    let id = object.id();
    let background = if is_selected {
        SELECTION_COLOR
    } else {
        (45, 45, 45)
    };
    rect()
        .key(id)
        .a11y_role(AccessibilityRole::ListItem)
        .a11y_alt(text.clone())
        .a11y_builder(move |node| node.set_selected(is_selected))
        .background(background)
        .on_press(move |_| send(store, dispatcher, ModelEvent::ObjectClicked(id)))
        .width(Size::fill())
        .padding(8.)
        .child(
            label()
                .width(Size::fill())
                .max_lines(1)
                .text_overflow(TextOverflow::Ellipsis)
                .text(text),
        )
        .into_element()
}

fn text_view(object: &TextObject, scale: f32, layer: i16, focus: AccessibilityId) -> Paragraph {
    paragraph()
        .key(object.id())
        .layer(layer)
        .a11y_id(focus)
        .a11y_focusable(false)
        .a11y_alt("テキストのオブジェクト")
        .position(
            Position::new_absolute()
                .left(object.x() as f32 * scale)
                .top(object.y() as f32 * scale),
        )
        .width(Size::px(object.width() as f32 * scale))
        .color((0, 0, 0))
        .font_size(object.font_size() as f32 * scale)
        .span(object.text().to_owned())
}

fn selected_text_view(
    object: &TextObject,
    composition: String,
    scale: f32,
    layer: i16,
    focus: AccessibilityId,
    mut store: State<Store>,
    dispatcher: State<Dispatcher>,
) -> Element {
    let caret = object.text().encode_utf16().count() + composition.encode_utf16().count();
    let mut send = move |event: TextSelectedEvent| {
        if let Some(mut text) = dispatcher.peek().selected_text(&mut store.write()) {
            text.dispatch(event);
        }
    };
    text_view(object, scale, layer, focus)
        .span(Span::new(composition).text_decoration(TextDecoration::Underline))
        .cursor_index(caret)
        .cursor_color((0, 0, 0))
        .a11y_focusable(true)
        .a11y_role(AccessibilityRole::MultilineTextInput)
        .on_key_down(move |event: Event<KeyboardEventData>| {
            let has_shortcut_key = event
                .modifiers
                .intersects(Modifiers::CONTROL | Modifiers::META);
            match &event.key {
                Key::Character(characters) if !has_shortcut_key => {
                    send(TextSelectedEvent::CharactersTyped(characters.clone()));
                }
                Key::Named(NamedKey::Backspace) => send(TextSelectedEvent::BackspacePressed),
                Key::Named(NamedKey::Enter) => send(TextSelectedEvent::EnterPressed),
                _ => {}
            }
        })
        .on_ime_preedit(move |event: Event<ImePreeditEventData>| {
            send(TextSelectedEvent::CompositionChanged(event.text.clone()));
        })
        .into_element()
}

fn object_layer(index: usize) -> i16 {
    i16::try_from(index).unwrap_or(i16::MAX)
}

const SELECTION_COLOR: (u8, u8, u8) = (0, 120, 255);

fn selection_frame(object: &Object, scale: f32, layer: i16) -> Element {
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
struct TextFocuses(Rc<RefCell<HashMap<ObjectId, AccessibilityId>>>);

impl TextFocuses {
    fn of(&self, text: ObjectId) -> AccessibilityId {
        *self
            .0
            .borrow_mut()
            .entry(text)
            .or_insert_with(AccessibilityId::new_unique)
    }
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
