use std::time::{Duration, Instant};

use freya::{
    elements::image::{Image, ImageHandle},
    prelude::*,
};
use sss_zine_core::{
    DrawingObject, DropSide, Event as ModelEvent, ImageObject, Model, Object, ObjectId,
    SelectedEvent, Sheet, TextObject, Zoom,
};
use sss_zine_dispatcher::{Dispatcher, Store};

use crate::mouse_focus::let_go_after_a_mouse_press;
use crate::{
    Clock, FileDialogs,
    background::sheet_row,
    drawing_menu::{AddShapeMenu, ShapeMenuState},
    drawing_options::{DrawingTarget, drawing_options},
    drawing_picture::{BitmapLimit, Place},
    icon_button::{Icon, IconButton, icon},
    location_of,
    object_options::ObjectOptions,
    objects::{ImageHandles, SELECTION_COLOR},
    random_number, send,
};

const DRAG_START_DISTANCE: f32 = 4.;

const DELETE_INTERVAL: Duration = Duration::from_millis(500);

#[derive(Clone, Copy, PartialEq)]
pub(crate) struct PanelState {
    pub(crate) drag: State<Option<PanelDrag>>,
    pub(crate) last_delete: State<Option<Instant>>,
    pub(crate) clock: State<Clock>,
    pub(crate) is_settings: State<bool>,
    pub(crate) shape_menu: ShapeMenuState,
    pub(crate) options: ObjectOptions,
}

impl PanelState {
    fn allows_delete(mut self) -> bool {
        let now = self.clock.peek().now();
        let is_too_soon = self
            .last_delete
            .peek()
            .is_some_and(|last| now.duration_since(last) < DELETE_INTERVAL);
        if !is_too_soon {
            self.last_delete.set(Some(now));
        }
        !is_too_soon
    }
}

#[derive(Clone, Copy, PartialEq)]
pub(crate) struct PanelDrag {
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

pub(crate) fn move_panel_drag(
    mut panel_drag: State<Option<PanelDrag>>,
    event: &Event<PointerEventData>,
) {
    let drag = *panel_drag.peek();
    if let Some(drag) = drag {
        panel_drag.set_if_modified(Some(drag.moved_to(location_of(event))));
    }
}

pub(crate) fn end_panel_drag(
    mut panel_drag: State<Option<PanelDrag>>,
    store: State<Store>,
    dispatcher: State<Dispatcher>,
    dialogs: State<FileDialogs>,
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
            dialogs,
            ModelEvent::ObjectReordered { id, to },
        );
    }
}

const OBJECT_PANEL_WIDTH: f32 = 240.;

const THUMBNAIL_HEIGHT: f32 = 80.;

pub(crate) fn object_panel(
    model: &Model,
    handles: &ImageHandles,
    panel: PanelState,
    store: State<Store>,
    dispatcher: State<Dispatcher>,
    dialogs: State<FileDialogs>,
) -> Element {
    let sheet = model
        .sheet()
        .expect("contract: the object panel is shown after the sheet is made");
    let selected = model.selected_object().map(Object::id);
    let objects = sheet.objects();
    let drag = *panel.drag.read();
    let mut column = rect()
        .a11y_role(AccessibilityRole::List)
        .a11y_alt("オブジェクトパネル")
        .width(Size::px(OBJECT_PANEL_WIDTH))
        .height(Size::fill())
        .content(Content::Flex)
        .background((45, 45, 45))
        .color((255, 255, 255))
        .child(top_buttons(
            selected.is_some(),
            panel.shape_menu,
            (store, dispatcher, dialogs),
        ));
    if objects.is_empty() {
        column = column.child(
            rect()
                .width(Size::fill())
                .height(Size::flex(1.))
                .padding(8.)
                .child(panel_label().text("オブジェクトはありません")),
        );
    } else {
        column = column.child(
            ScrollView::new()
                .width(Size::fill())
                .height(Size::flex(1.))
                .children(objects.iter().rev().map(|object| {
                    let id = object.id();
                    let delete = DeleteButton {
                        id,
                        panel,
                        store,
                        dispatcher,
                        dialogs,
                    }
                    .into_element();
                    let (name, content) = match object {
                        Object::Image(image) => (
                            image.file_name(),
                            image_item(image, handles.of(image), delete),
                        ),
                        Object::Text(text) => (
                            text.text().to_owned(),
                            text_item(
                                text,
                                OptionsButton {
                                    id,
                                    panel,
                                    store,
                                    dispatcher,
                                    dialogs,
                                }
                                .into_element(),
                                delete,
                            ),
                        ),
                        Object::Drawing(drawing) => (
                            drawing.plugin().to_owned(),
                            drawing_item(
                                drawing,
                                handles.painter_of(
                                    drawing,
                                    Place::Thumbnail,
                                    BitmapLimit::on_screen(),
                                ),
                                delete,
                            ),
                        ),
                    };
                    let side = drop_side(sheet, drag, id);
                    panel_item(
                        id,
                        object.as_drawing().is_some(),
                        selected == Some(id),
                        panel.drag,
                        store,
                        dispatcher,
                        dialogs,
                    )
                    .a11y_alt(name)
                    .child(drop_line(side == Some(DropSide::Above)))
                    .child(content)
                    .child(drop_line(side == Some(DropSide::Below)))
                    .into_element()
                })),
        );
    }
    column
        .maybe_child(drawing_options(
            model,
            DrawingTarget {
                store,
                dispatcher,
                dialogs,
            },
        ))
        .child(
            rect()
                .width(Size::fill())
                .background((60, 60, 60))
                .child(sheet_row(panel.is_settings, sheet, handles))
                .child(zoom_buttons(model.scale(), store, dispatcher, dialogs))
                .child(sheet_status(sheet)),
        )
        .into_element()
}

const SCALE_LABEL_WIDTH: f32 = 40.;

fn zoom_buttons(
    scale: Option<f32>,
    store: State<Store>,
    dispatcher: State<Dispatcher>,
    dialogs: State<FileDialogs>,
) -> Rect {
    let zoom_by = move |zoom: Zoom| {
        move |_| {
            send(
                store,
                dispatcher,
                dialogs,
                ModelEvent::Zoomed { zoom, anchor: None },
            );
        }
    };
    let button = |text: &'static str, zoom: Zoom| {
        Button::new()
            .compact()
            .on_press(move |event: Event<PressEventData>| {
                let_go_after_a_mouse_press(&event);
                zoom_by(zoom)(event);
            })
            .child(text)
    };
    rect()
        .horizontal()
        .width(Size::fill())
        .cross_align(Alignment::Center)
        .padding((0., 8., 8., 8.))
        .spacing(8.)
        .maybe_child(scale.map(|scale| {
            label()
                .width(Size::px(SCALE_LABEL_WIDTH))
                .text_align(TextAlign::End)
                .max_lines(1)
                .text(format!("{}%", (scale * 100.).round()))
        }))
        .child(button("－", Zoom::Out))
        .child(button("＋", Zoom::In))
        .child(button("100%", Zoom::Actual))
        .child(IconButton::new(
            Icon::Fit,
            "ウィンドウに合わせる",
            zoom_by(Zoom::Fit),
        ))
}

fn sheet_status(sheet: &Sheet) -> Rect {
    let size = sheet.size();
    rect()
        .horizontal()
        .width(Size::fill())
        .padding((0., 8., 8., 8.))
        .spacing(16.)
        .child(
            label()
                .max_lines(1)
                .text(format!("{}px × {}px", size.width(), size.height())),
        )
}

fn top_buttons(
    is_selected: bool,
    shape_menu: ShapeMenuState,
    (mut store, dispatcher, dialogs): (State<Store>, State<Dispatcher>, State<FileDialogs>),
) -> Rect {
    rect()
        .horizontal()
        .width(Size::fill())
        .padding(8.)
        .spacing(8.)
        .child(IconButton::new(
            Icon::AddText,
            "テキストを追加",
            move |_| {
                send(store, dispatcher, dialogs, ModelEvent::AddTextPressed);
            },
        ))
        .child(AddShapeMenu {
            store,
            dispatcher,
            dialogs,
            state: shape_menu,
        })
        .child(
            IconButton::new(Icon::Deselect, "選択解除", move |_| {
                if let Some(mut selected) = dispatcher.peek().selected(&mut store.write()) {
                    selected.dispatch(SelectedEvent::DeselectPressed);
                }
            })
            .enabled(is_selected),
        )
}

fn panel_item(
    id: ObjectId,
    is_drawing: bool,
    is_selected: bool,
    mut panel_drag: State<Option<PanelDrag>>,
    store: State<Store>,
    dispatcher: State<Dispatcher>,
    dialogs: State<FileDialogs>,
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
                let event = if is_drawing {
                    ModelEvent::DrawingClicked {
                        id,
                        random: random_number(),
                    }
                } else {
                    ModelEvent::ObjectClicked(id)
                };
                send(store, dispatcher, dialogs, event);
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

const DELETE: &str = "削除";

const DELETE_ICON_SIZE: f32 = 14.;

#[derive(PartialEq)]
struct DeleteButton {
    id: ObjectId,
    panel: PanelState,
    store: State<Store>,
    dispatcher: State<Dispatcher>,
    dialogs: State<FileDialogs>,
}

impl Component for DeleteButton {
    fn render(&self) -> impl IntoElement {
        let mut is_hovered = use_state(|| false);
        let Self {
            id,
            panel,
            store,
            dispatcher,
            dialogs,
        } = *self;
        let background = if *is_hovered.read() {
            (95, 95, 95)
        } else {
            (70, 70, 70)
        };
        let button = rect()
            .a11y_role(AccessibilityRole::Button)
            .a11y_alt(DELETE)
            .padding((2., 4.))
            .corner_radius(4.)
            .background(background)
            .color((220, 220, 220))
            .cursor(CursorIcon::Pointer)
            .on_pointer_over(move |_| is_hovered.set_if_modified(true))
            .on_pointer_out(move |_| is_hovered.set_if_modified(false))
            .on_pointer_down(|event: Event<PointerEventData>| event.stop_propagation())
            .on_press(move |event: Event<PressEventData>| {
                event.stop_propagation();
                if panel.allows_delete() {
                    send(store, dispatcher, dialogs, ModelEvent::ObjectDeleted(id));
                }
            })
            .child(icon(Icon::Delete, DELETE_ICON_SIZE));
        TooltipContainer::new(Tooltip::new_text(DELETE))
            .position(AttachedPosition::Left)
            .child(button)
    }
}

const OPTIONS: &str = "オプション";

#[derive(PartialEq)]
struct OptionsButton {
    id: ObjectId,
    panel: PanelState,
    store: State<Store>,
    dispatcher: State<Dispatcher>,
    dialogs: State<FileDialogs>,
}

impl Component for OptionsButton {
    fn render(&self) -> impl IntoElement {
        let mut is_hovered = use_state(|| false);
        let Self {
            id,
            panel,
            store,
            dispatcher,
            dialogs,
        } = *self;
        let background = if *is_hovered.read() {
            (95, 95, 95)
        } else {
            (70, 70, 70)
        };
        let button = rect()
            .a11y_role(AccessibilityRole::Button)
            .a11y_alt(OPTIONS)
            .padding((2., 4.))
            .corner_radius(4.)
            .background(background)
            .color((220, 220, 220))
            .cursor(CursorIcon::Pointer)
            .on_pointer_over(move |_| is_hovered.set_if_modified(true))
            .on_pointer_out(move |_| is_hovered.set_if_modified(false))
            .on_pointer_down(|event: Event<PointerEventData>| event.stop_propagation())
            .on_press(move |event: Event<PressEventData>| {
                event.stop_propagation();
                let selected = store.peek().model().selected_object().map(Object::id);
                if selected != Some(id) {
                    send(store, dispatcher, dialogs, ModelEvent::ObjectClicked(id));
                }
                panel.options.open();
            })
            .child(icon(Icon::Options, DELETE_ICON_SIZE));
        TooltipContainer::new(Tooltip::new_text(OPTIONS))
            .position(AttachedPosition::Left)
            .child(button)
    }
}

fn image_item(object: &ImageObject, handle: ImageHandle, delete: Element) -> Rect {
    item_content()
        .spacing(4.)
        .child(thumbnail(handle))
        .child(item_title(object.file_name(), vec![delete]))
}

fn drawing_item(object: &DrawingObject, painter: Option<RenderCallback>, delete: Element) -> Rect {
    item_content()
        .spacing(4.)
        .maybe_child(painter.map(drawing_thumbnail))
        .child(item_title(object.plugin().to_owned(), vec![delete]))
}

fn thumbnail(handle: ImageHandle) -> Image {
    image(handle)
        .a11y_alt("サムネイル")
        .width(Size::fill())
        .height(Size::px(THUMBNAIL_HEIGHT))
}

fn drawing_thumbnail(painter: RenderCallback) -> Rect {
    rect()
        .a11y_alt("サムネイル")
        .width(Size::fill())
        .height(Size::px(THUMBNAIL_HEIGHT))
        .background(painter)
}

fn text_item(object: &TextObject, options: Element, delete: Element) -> Rect {
    item_content().child(item_title(object.text().to_owned(), vec![options, delete]))
}

fn item_title(text: String, buttons: Vec<Element>) -> Rect {
    rect()
        .horizontal()
        .content(Content::Flex)
        .cross_align(Alignment::Center)
        .spacing(8.)
        .width(Size::fill())
        .child(
            panel_label()
                .width(Size::flex(1.))
                .max_lines(1)
                .text_overflow(TextOverflow::Ellipsis)
                .text(text),
        )
        .children(buttons)
}

const LINE_HEIGHT: f32 = 1.25;

fn panel_label() -> Label {
    label().line_height(LINE_HEIGHT)
}
