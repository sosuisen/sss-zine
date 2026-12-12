//! The screen of sss-zine.
//!
//! This crate turns what the artist does into events for the model (`sss-zine-core`) and
//! draws the state of the model.
//! Every event goes to the model through the dispatcher (`sss-zine-dispatcher`).

mod os_dialog;
mod save_dialog;

use std::{cell::RefCell, collections::HashMap, rc::Rc, sync::Arc};

use freya::{elements::image::ImageHandle, engine::prelude::AlphaType, prelude::*};
use sss_zine_core::{
    DropSide, Event as ModelEvent, ImageObject, Model, Object, ObjectId, SHEET_SIZE_PRESETS,
    ScreenEffect, SelectedEvent, Selection, Sheet, SheetSize, SheetSizePreset, TextObject,
    TextSelectedEvent,
};
use sss_zine_dispatcher::{Dispatcher, Store};

pub use save_dialog::SaveDialog;

const NO_PRESET: &str = "ユーザー指定値";

const DIALOG_WIDTH: f32 = 360.;

/// Returns the root of the screen.
///
/// Shows the sheet size dialog until the sheet is made, and the sheet after that.
/// `store` keeps the model that the screen starts from. The screen only reads the model.
/// Every event of the screen goes to the model through `dispatcher`.
/// `save_dialog` asks the artist where to save the sheet.
pub fn root(store: Store, dispatcher: Dispatcher, save_dialog: SaveDialog) -> impl IntoElement {
    let dispatcher = use_state(move || dispatcher);
    let store = use_state(move || store);
    let save_dialog = use_state(move || save_dialog);

    let has_sheet = store.read().model().sheet().is_some();
    if has_sheet {
        SheetView {
            store,
            dispatcher,
            save_dialog,
        }
        .into_element()
    } else {
        SheetSizeDialog {
            store,
            dispatcher,
            save_dialog,
        }
        .into_element()
    }
}

fn send(
    mut store: State<Store>,
    dispatcher: State<Dispatcher>,
    save_dialog: State<SaveDialog>,
    event: ModelEvent,
) {
    let effects = dispatcher.peek().dispatch(&mut store.write(), event);
    for effect in effects {
        match effect {
            ScreenEffect::AskSavePath { default_name } => {
                let answer = save_dialog.peek().ask(default_name);
                spawn(async move {
                    let event = match answer.await {
                        Some(path) => ModelEvent::SavePathChosen(path),
                        None => ModelEvent::SaveCancelled,
                    };
                    send(store, dispatcher, save_dialog, event);
                });
            }
        }
    }
}

#[derive(PartialEq)]
struct SheetSizeDialog {
    store: State<Store>,
    dispatcher: State<Dispatcher>,
    save_dialog: State<SaveDialog>,
}

impl Component for SheetSizeDialog {
    fn render(&self) -> impl IntoElement {
        let store = self.store;
        let dispatcher = self.dispatcher;
        let save_dialog = self.save_dialog;
        let last = store.peek().model().last_sheet_size();
        let width = use_state(move || last.width().to_string());
        let height = use_state(move || last.height().to_string());

        let size = SheetSize::parse(&width.read(), &height.read());

        let on_create = move |_| {
            let size = SheetSize::parse(&width.read(), &height.read())
                .expect("contract: the create button is disabled while the fields are wrong");
            send(
                store,
                dispatcher,
                save_dialog,
                ModelEvent::SheetSizeChosen(size),
            );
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
    save_dialog: State<SaveDialog>,
}

impl Component for SheetView {
    fn render(&self) -> impl IntoElement {
        let store = self.store;
        let dispatcher = self.dispatcher;
        let save_dialog = self.save_dialog;
        let sheet_origin = use_state(|| None::<(f32, f32)>);
        let mut is_file_over = use_state(|| false);
        let handles = use_hook(ImageHandles::default);
        let grab = use_state(|| None::<(f32, f32)>);
        let panel_drag = use_state(|| None::<PanelDrag>);
        let text_focuses = use_hook(TextFocuses::default);
        use_selected_text_focus(store, &text_focuses);

        let store_ref = store.read();
        let model = store_ref.model();
        let sheet = model
            .sheet()
            .expect("contract: the sheet screen is shown after the sheet is made");
        let selected = model.selected_object().map(Object::id);
        let view = SheetViewState {
            store,
            dispatcher,
            save_dialog,
            sheet_origin,
            is_file_over,
            grab,
            panel_drag,
            display_scale: Platform::get().current_window().scale_factor,
        };

        rect()
            .expanded()
            .horizontal()
            .content(Content::Flex)
            .background((90, 90, 90))
            .on_file_drop(move |event: Event<FileEventData>| view.on_file_drop(&event))
            .on_capture_global_pointer_move(move |event: Event<PointerEventData>| {
                move_panel_drag(panel_drag, &event);
            })
            .on_global_pointer_move(move |event: Event<PointerEventData>| {
                view.on_pointer_move(&event);
            })
            .on_global_pointer_up(move |event: Event<PointerEventData>| {
                view.on_pointer_up(&event);
            })
            .on_global_file_hover(move |_| is_file_over.set(true))
            .on_global_file_hover_cancelled(move |_| is_file_over.set(false))
            .child(
                rect()
                    .width(Size::flex(1.))
                    .height(Size::fill())
                    .overflow(Overflow::Clip)
                    .child(toolbar(sheet, model, store, dispatcher, save_dialog))
                    .child(sheet_area(view, model, sheet, &handles, &text_focuses)),
            )
            .child(object_panel(
                sheet,
                &handles,
                selected,
                panel_drag,
                store,
                dispatcher,
                save_dialog,
            ))
    }
}

fn use_selected_text_focus(store: State<Store>, text_focuses: &TextFocuses) {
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
}

#[derive(Clone, Copy)]
struct SheetViewState {
    store: State<Store>,
    dispatcher: State<Dispatcher>,
    save_dialog: State<SaveDialog>,
    sheet_origin: State<Option<(f32, f32)>>,
    is_file_over: State<bool>,
    grab: State<Option<(f32, f32)>>,
    panel_drag: State<Option<PanelDrag>>,
    display_scale: State<f64>,
}

impl SheetViewState {
    fn send(self, event: ModelEvent) {
        send(self.store, self.dispatcher, self.save_dialog, event);
    }

    fn pointer_on_sheet(self, event: &Event<PointerEventData>) -> Option<(f32, f32)> {
        let origin = (*self.sheet_origin.peek())?;
        self.store
            .peek()
            .model()
            .sheet_point(location_of(event), origin)
    }

    fn on_pointer_down(mut self, event: &Event<PointerEventData>) {
        if !event.is_primary() {
            return;
        }
        let Some(point) = self.pointer_on_sheet(event) else {
            return;
        };
        let store_ref = self.store.peek();
        let model_ref = store_ref.model();
        if let Some(object) = model_ref.selected_object()
            && object.contains(point)
        {
            self.grab.set(Some((
                point.0 - object.x() as f32,
                point.1 - object.y() as f32,
            )));
        }
    }

    fn on_pointer_move(mut self, event: &Event<PointerEventData>) {
        if let Some(offset) = *self.grab.peek()
            && let Some(point) = self.pointer_on_sheet(event)
        {
            self.dispatcher
                .peek()
                .selected(&mut self.store.write())
                .expect("contract: a drag goes on only while an object is selected")
                .dispatch(SelectedEvent::Dragged {
                    x: point.0 - offset.0,
                    y: point.1 - offset.1,
                });
        }
    }

    fn on_pointer_up(mut self, event: &Event<PointerEventData>) {
        if event.is_primary() {
            self.grab.set_if_modified(None);
            end_panel_drag(
                self.panel_drag,
                self.store,
                self.dispatcher,
                self.save_dialog,
            );
        }
    }

    fn on_file_drop(mut self, event: &Event<FileEventData>) {
        self.is_file_over.set(false);
        let at = (*self.sheet_origin.peek()).and_then(|origin| {
            let display_scale = *self.display_scale.peek();
            let cursor = (
                (event.cursor.x / display_scale) as f32,
                (event.cursor.y / display_scale) as f32,
            );
            self.store.peek().model().sheet_point(cursor, origin)
        });
        self.send(ModelEvent::FilesDropped {
            paths: event.file_paths.clone(),
            at,
        });
    }

    fn on_area_sized(self, event: &Event<SizedEventData>) {
        let size = (event.area.width(), event.area.height());
        if self.store.peek().model().view_size() != Some(size) {
            self.send(ModelEvent::ViewResized {
                width: size.0,
                height: size.1,
            });
        }
    }

    fn on_sheet_sized(mut self, event: &Event<SizedEventData>) {
        self.sheet_origin
            .set_if_modified(Some((event.area.min_x(), event.area.min_y())));
    }
}

fn toolbar(
    sheet: &Sheet,
    model: &Model,
    store: State<Store>,
    dispatcher: State<Dispatcher>,
    save_dialog: State<SaveDialog>,
) -> Rect {
    let size = sheet.size();
    let mut toolbar = rect()
        .a11y_role(AccessibilityRole::Toolbar)
        .a11y_alt("ツールバー")
        .width(Size::fill())
        .horizontal()
        .cross_align(Alignment::Center)
        .spacing(16.)
        .padding(8.)
        .background((60, 60, 60))
        .color((255, 255, 255))
        .child(
            Button::new()
                .on_press(move |_| {
                    send(store, dispatcher, save_dialog, ModelEvent::SavePressed);
                })
                .child("保存"),
        )
        .child(label().text(format!("{}px × {}px", size.width(), size.height())));
    if let Some(scale) = model.scale() {
        toolbar = toolbar.child(label().text(format!("{}%", (scale * 100.).round())));
    }
    if model.has_save_failed() {
        toolbar = toolbar.child(label().color(SAVE_FAILED_COLOR).text(SAVE_FAILED));
    }
    toolbar
}

fn sheet_area(
    view: SheetViewState,
    model: &Model,
    sheet: &Sheet,
    handles: &ImageHandles,
    text_focuses: &TextFocuses,
) -> Rect {
    rect()
        .expanded()
        .center()
        .overflow(Overflow::Clip)
        .on_sized(move |event: Event<SizedEventData>| view.on_area_sized(&event))
        .maybe_child(
            model
                .scale()
                .map(|scale| sheet_rect(view, model, sheet, handles, text_focuses, scale)),
        )
}

fn sheet_rect(
    view: SheetViewState,
    model: &Model,
    sheet: &Sheet,
    handles: &ImageHandles,
    text_focuses: &TextFocuses,
    scale: f32,
) -> Rect {
    let size = sheet.size();
    let selected_object = model.selected_object();
    let selected = selected_object.map(Object::id);
    let sheet_rect = rect()
        .a11y_role(AccessibilityRole::Canvas)
        .a11y_alt("台紙")
        .width(Size::px(size.width() as f32 * scale))
        .height(Size::px(size.height() as f32 * scale))
        .background((255, 255, 255))
        .overflow(Overflow::Clip)
        .on_pointer_down(move |event: Event<PointerEventData>| view.on_pointer_down(&event))
        .on_sized(move |event: Event<SizedEventData>| view.on_sheet_sized(&event))
        .children(sheet.objects().iter().enumerate().map(|(index, object)| {
            let layer = object_layer(index);
            match object {
                Object::Image(image) => image_view(image, handles.of(image), scale, layer),
                Object::Text(text) => {
                    let focus = text_focuses.of(text.id());
                    if selected == Some(text.id()) {
                        let composition = model.composition().to_owned();
                        selected_text_view(
                            text,
                            composition,
                            scale,
                            layer,
                            focus,
                            view.store,
                            view.dispatcher,
                        )
                    } else {
                        text_view(text, scale, layer, focus).into_element()
                    }
                }
            }
        }))
        .maybe_child(
            selected_object
                .map(|object| selection_frame(object, scale, object_layer(sheet.objects().len()))),
        );
    if *view.is_file_over.read() {
        sheet_rect.border(
            Border::new()
                .fill((0, 120, 255))
                .width(4.)
                .alignment(BorderAlignment::Outer),
        )
    } else {
        sheet_rect
    }
}

fn move_panel_drag(mut panel_drag: State<Option<PanelDrag>>, event: &Event<PointerEventData>) {
    let drag = *panel_drag.peek();
    if let Some(drag) = drag {
        panel_drag.set_if_modified(Some(drag.moved_to(location_of(event))));
    }
}

fn end_panel_drag(
    mut panel_drag: State<Option<PanelDrag>>,
    store: State<Store>,
    dispatcher: State<Dispatcher>,
    save_dialog: State<SaveDialog>,
) {
    let drag = *panel_drag.peek();
    panel_drag.set_if_modified(None);
    if let Some(PanelDrag {
        id, over: Some(to), ..
    }) = drag
    {
        send(
            store,
            dispatcher,
            save_dialog,
            ModelEvent::ObjectReordered { id, to },
        );
    }
}

const SAVE_FAILED: &str = "保存できませんでした";

const SAVE_FAILED_COLOR: (u8, u8, u8) = (255, 140, 140);

const DRAG_START_DISTANCE: f32 = 4.;

#[derive(Clone, Copy, PartialEq)]
struct PanelDrag {
    id: ObjectId,
    from: (f32, f32),
    is_moving: bool,
    over: Option<ObjectId>,
}

impl PanelDrag {
    fn moved_to(self, point: (f32, f32)) -> Self {
        let distance = (point.0 - self.from.0).hypot(point.1 - self.from.1);
        Self {
            is_moving: self.is_moving || distance >= DRAG_START_DISTANCE,
            over: None,
            ..self
        }
    }
}

fn drop_side(sheet: &Sheet, drag: Option<PanelDrag>, item: ObjectId) -> Option<DropSide> {
    let drag = drag.filter(|drag| drag.over == Some(item))?;
    sheet.drop_side(drag.id, item)
}

fn location_of(event: &Event<PointerEventData>) -> (f32, f32) {
    let location = event.global_location();
    (location.x as f32, location.y as f32)
}

const OBJECT_PANEL_WIDTH: f32 = 240.;

const THUMBNAIL_HEIGHT: f32 = 80.;

fn object_panel(
    sheet: &Sheet,
    handles: &ImageHandles,
    selected: Option<ObjectId>,
    panel_drag: State<Option<PanelDrag>>,
    store: State<Store>,
    dispatcher: State<Dispatcher>,
    save_dialog: State<SaveDialog>,
) -> Element {
    let objects = sheet.objects();
    let drag = *panel_drag.read();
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
                    .on_press(move |_| {
                        send(store, dispatcher, save_dialog, ModelEvent::AddTextPressed)
                    })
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
                    let id = object.id();
                    let (name, content) = match object {
                        Object::Image(image) => {
                            (image.file_name(), image_item(image, handles.of(image)))
                        }
                        Object::Text(text) => (text.text().to_owned(), text_item(text)),
                    };
                    let side = drop_side(sheet, drag, id);
                    panel_item(
                        id,
                        selected == Some(id),
                        panel_drag,
                        store,
                        dispatcher,
                        save_dialog,
                    )
                    .a11y_alt(name)
                    .child(drop_line(side == Some(DropSide::Above)))
                    .child(content)
                    .child(drop_line(side == Some(DropSide::Below)))
                    .into_element()
                })),
        );
    }
    panel.into_element()
}

fn panel_item(
    id: ObjectId,
    is_selected: bool,
    mut panel_drag: State<Option<PanelDrag>>,
    store: State<Store>,
    dispatcher: State<Dispatcher>,
    save_dialog: State<SaveDialog>,
) -> Rect {
    let background = if is_selected {
        SELECTION_COLOR
    } else {
        (45, 45, 45)
    };
    rect()
        .key(id)
        .a11y_role(AccessibilityRole::ListItem)
        .a11y_builder(move |node| node.set_selected(is_selected))
        .background(background)
        .on_pointer_down(move |event: Event<PointerEventData>| {
            if event.is_primary() {
                panel_drag.set(Some(PanelDrag {
                    id,
                    from: location_of(&event),
                    is_moving: false,
                    over: None,
                }));
            }
        })
        .on_pointer_move(move |_| {
            let drag = *panel_drag.peek();
            if let Some(drag) = drag.filter(|drag| drag.is_moving) {
                panel_drag.set_if_modified(Some(PanelDrag {
                    over: Some(id),
                    ..drag
                }));
            }
        })
        .on_press(move |_| {
            let is_dragged = panel_drag.peek().is_some_and(|drag| drag.is_moving);
            if !is_dragged {
                send(
                    store,
                    dispatcher,
                    save_dialog,
                    ModelEvent::ObjectClicked(id),
                );
            }
        })
        .width(Size::fill())
}

fn item_content() -> Rect {
    rect().width(Size::fill()).padding(ITEM_CONTENT_PADDING)
}

const ITEM_CONTENT_PADDING: (f32, f32) = (6., 8.);

const DROP_LINE_WIDTH: f32 = 2.;

fn drop_line(is_shown: bool) -> Rect {
    let line = rect().width(Size::fill()).height(Size::px(DROP_LINE_WIDTH));
    if is_shown {
        line.a11y_alt("ドロップの位置").background((255, 255, 255))
    } else {
        line
    }
}

fn image_item(object: &ImageObject, handle: ImageHandle) -> Rect {
    item_content()
        .spacing(4.)
        .child(
            image(handle)
                .a11y_alt("サムネイル")
                .width(Size::fill())
                .height(Size::px(THUMBNAIL_HEIGHT)),
        )
        .child(item_label(object.file_name()))
}

fn text_item(object: &TextObject) -> Rect {
    item_content().child(item_label(object.text().to_owned()))
}

fn item_label(text: String) -> Label {
    label()
        .width(Size::fill())
        .max_lines(1)
        .text_overflow(TextOverflow::Ellipsis)
        .text(text)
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
