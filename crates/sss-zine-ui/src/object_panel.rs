use std::time::{Duration, Instant};

use color_picker::{HoverLook, Hoverable, let_go_after_a_mouse_press, lighter, pointed_button};
use freya::{
    elements::image::{Image, ImageHandle},
    i18n::t,
    prelude::*,
};
use sss_zine_core::{DropSide, Event as ModelEvent, Model, SelectedEvent, SheetOrder, Zoom};
use sss_zine_dispatcher::{Dispatcher, Store};
use sss_zine_document::{BlendMode, ImageObject, Object, ObjectId, Opacity, Sheet, TextObject};

use crate::{
    Clock, FileDialogs,
    background::sheet_row,
    blend_menu::{BlendMenu, blend_name},
    drawing_menu::{ShapeMenuState, drawing_name},
    icon_button::{BUTTON_SIZE, Icon, IconButton, icon},
    location_of,
    look_field::{LookField, LookValue},
    modal_dialogs::ModalDialogs,
    object_options::ObjectOptions,
    objects::{ImageHandles, SELECTION_COLOR},
    random_number, send,
    theme::colors,
};

const DRAG_START_DISTANCE: f32 = 4.;

const DELETE_INTERVAL: Duration = Duration::from_millis(500);

#[derive(Clone, Copy, PartialEq)]
pub(crate) struct PanelState {
    pub(crate) drag: State<Option<PanelDrag>>,
    pub(crate) last_delete: State<Option<Instant>>,
    pub(crate) clock: State<Clock>,
    pub(crate) modals: ModalDialogs,
    pub(crate) is_file_over: State<bool>,
    pub(crate) shape_menu: ShapeMenuState,
    pub(crate) export_menu: State<bool>,
    pub(crate) options: ObjectOptions,
    pub(crate) list_fit: ListFit,
    pub(crate) opacity_focus: AccessibilityId,
    pub(crate) angle_focus: AccessibilityId,
    pub(crate) width_focus: AccessibilityId,
    pub(crate) height_focus: AccessibilityId,
    pub(crate) keep_ratio_focus: AccessibilityId,
    pub(crate) blend_focus: AccessibilityId,
}

#[derive(Clone, Copy, PartialEq)]
pub(crate) struct ListFit {
    heights: State<ListHeights>,
    overflows: State<bool>,
}

pub(crate) fn use_list_fit() -> ListFit {
    ListFit {
        heights: use_state(ListHeights::default),
        overflows: use_state(|| false),
    }
}

impl ListFit {
    fn measure(mut self, change: impl FnOnce(&mut ListHeights)) {
        let mut heights = *self.heights.peek();
        change(&mut heights);
        self.heights.set_if_modified(heights);
        self.overflows.set_if_modified(heights.overflows());
    }
}

#[derive(Clone, Copy, Default, PartialEq)]
struct ListHeights {
    viewport: f32,
    content: f32,
}

impl ListHeights {
    fn overflows(self) -> bool {
        self.content > self.viewport
    }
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

const PANEL_FONT_SIZE: f32 = 13.;

const LOOK_LINE_FONT_SIZE: f32 = 10.;

const THUMBNAIL_BOX: f32 = 60.;

const SCROLLBAR_WIDTH: f32 = 20.;

fn item_list(fit: ListFit, items: impl IntoIterator<Item = Element>) -> ScrollView {
    let right_gap = if *fit.overflows.read() {
        SCROLLBAR_WIDTH
    } else {
        0.
    };
    ScrollView::new()
        .width(Size::fill())
        .height(Size::flex(1.))
        .scroll_with_arrows(false)
        .on_sized(move |e: Event<SizedEventData>| {
            fit.measure(|heights| heights.viewport = e.area.height());
        })
        .child(
            rect()
                .width(Size::fill())
                .padding(Gaps::new(0., right_gap, 0., 0.))
                .on_sized(move |e: Event<SizedEventData>| {
                    fit.measure(|heights| heights.content = e.area.height());
                })
                .children(items),
        )
}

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
        .a11y_alt(t!("object-panel"))
        .width(Size::px(OBJECT_PANEL_WIDTH))
        .height(Size::fill())
        .content(Content::Flex)
        .background((45, 45, 45))
        .color((255, 255, 255))
        .font_size(PANEL_FONT_SIZE)
        .child(top_row(
            selected.is_some(),
            (panel.options, has_options(model.selected_object())),
            (store, dispatcher, dialogs),
        ))
        .child(look_row(model.selected_object(), panel, store, dispatcher));
    if objects.is_empty() {
        column = column.child(
            rect()
                .width(Size::fill())
                .height(Size::flex(1.))
                .padding(8.)
                .child(panel_label().text(t!("no-objects"))),
        );
    } else {
        column = column.child(item_list(
            panel.list_fit,
            with_separators(
                panel.drag,
                objects.iter().rev().map(|object| {
                    let id = object.id();
                    let delete = delete_button(id, panel, (store, dispatcher, dialogs));
                    let lines = ((object.opacity(), object.blend()), delete);
                    let size = thumbnail_size(object);
                    let (name, content) = match object {
                        Object::Image(image) => (
                            image.file_name(),
                            image_item(image, (handles.of(image), size), lines),
                        ),
                        Object::Text(text) => (text.text().to_owned(), text_item(text, lines)),
                        Object::Drawing(drawing) => {
                            let name = drawing_name(model, drawing);
                            let painter = handles.thumbnail_painter(drawing);
                            (name.clone(), drawing_item(name, (painter, size), lines))
                        }
                    };
                    let side = drop_side(sheet, drag, id);
                    let item = Hoverable::new(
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
                        .child(
                            rect()
                                .horizontal()
                                .content(Content::Flex)
                                .cross_align(Alignment::Center)
                                .padding((0., 0., 0., ITEM_CONTENT_PADDING.1))
                                .child(eye_button(object, (store, dispatcher, dialogs)))
                                .child(rect().width(Size::flex(1.)).child(content)),
                        )
                        .child(drop_line(side == Some(DropSide::Below))),
                    )
                    .look(item_look(selected == Some(id)))
                    .key(id)
                    .into_element();
                    (id, item)
                }),
            ),
        ));
    }
    column
        .child(
            rect()
                .width(Size::fill())
                .background((60, 60, 60))
                .child(sheet_row(
                    panel,
                    (store, dispatcher, dialogs),
                    sheet,
                    handles,
                ))
                .child(zoom_buttons(model.scale(), store, dispatcher, dialogs)),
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
        pointed_button()
            .compact()
            .height(Size::px(BUTTON_SIZE))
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
        .child(
            IconButton::new(Icon::Fit, t!("fit-to-window"), zoom_by(Zoom::Fit))
                .name_side(AttachedPosition::Left),
        )
}

fn look_row(
    selected: Option<&Object>,
    panel: PanelState,
    store: State<Store>,
    dispatcher: State<Dispatcher>,
) -> Rect {
    rect()
        .horizontal()
        .width(Size::fill())
        .padding((0., 8., 8., 8.))
        .spacing(8.)
        .cross_align(Alignment::Center)
        .child(BlendMenu {
            selected: selected.map(Object::blend),
            focus: panel.blend_focus,
            is_modal: panel.modals.is_shown(),
            store,
            dispatcher,
        })
        .child(LookField::new(
            LookValue::Opacity,
            selected,
            (panel.opacity_focus, panel.modals.is_shown()),
            (store, dispatcher),
        ))
}

fn has_options(selected: Option<&Object>) -> bool {
    selected.is_some_and(|object| object.as_text().is_some() || object.as_drawing().is_some())
}

fn top_row(
    is_selected: bool,
    (options, has_options): (ObjectOptions, bool),
    (mut store, dispatcher, dialogs): (State<Store>, State<Dispatcher>, State<FileDialogs>),
) -> Rect {
    rect()
        .horizontal()
        .width(Size::fill())
        .padding(8.)
        .spacing(8.)
        .cross_align(Alignment::Center)
        .child(panel_label().text(t!("objects")))
        .child(
            IconButton::new(Icon::Options, t!("options"), move |_| options.toggle())
                .enabled(has_options),
        )
        .child(
            IconButton::new(Icon::Duplicate, t!("duplicate"), move |_| {
                send(
                    store,
                    dispatcher,
                    dialogs,
                    ModelEvent::DuplicatePressed {
                        random: random_number(),
                    },
                );
            })
            .enabled(is_selected),
        )
        .child(
            IconButton::new(Icon::Deselect, t!("deselect"), move |_| {
                if let Some(mut selected) = dispatcher.peek().selected(&mut store.write()) {
                    selected.dispatch(SelectedEvent::DeselectPressed);
                }
            })
            .enabled(is_selected)
            .name_side(AttachedPosition::Left),
        )
}

fn item_look(is_selected: bool) -> HoverLook {
    HoverLook::Background(if is_selected {
        lighter(SELECTION_COLOR)
    } else {
        HOVERED_ITEM_COLOR
    })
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
        .on_pointer_move(move |_| drag_over(panel_drag, id))
        .on_press(move |_| {
            let is_dragged = panel_drag.peek().is_some_and(|drag| drag.is_moving);
            if !is_dragged {
                send(store, dispatcher, dialogs, click_event(id, is_drawing));
            }
        })
        .width(Size::fill())
}

fn item_content() -> Rect {
    rect().width(Size::fill()).padding(ITEM_CONTENT_PADDING)
}

const ITEM_CONTENT_PADDING: (f32, f32) = (6., 8.);

const DROP_LINE_WIDTH: f32 = 2.;

const SEPARATOR_WIDTH: f32 = 1.;

fn drag_over(mut panel_drag: State<Option<PanelDrag>>, id: ObjectId) {
    let drag = *panel_drag.peek();
    if let Some(drag) = drag.filter(|drag| drag.is_moving) {
        panel_drag.set_if_modified(Some(PanelDrag {
            over: Some(id),
            ..drag
        }));
    }
}

fn with_separators(
    panel_drag: State<Option<PanelDrag>>,
    items: impl Iterator<Item = (ObjectId, Element)>,
) -> Vec<Element> {
    let mut listed = Vec::new();
    for (index, (id, item)) in items.enumerate() {
        if index > 0 {
            listed.push(separator(id, panel_drag).into_element());
        }
        listed.push(item);
    }
    listed
}

fn separator(below: ObjectId, panel_drag: State<Option<PanelDrag>>) -> Rect {
    rect()
        .key(("separator", below))
        .on_pointer_move(move |_| drag_over(panel_drag, below))
        .a11y_alt(t!("separator"))
        .width(Size::fill())
        .height(Size::px(SEPARATOR_WIDTH))
        .background((70, 70, 70))
}

fn drop_line(is_shown: bool) -> Rect {
    let line = rect().width(Size::fill()).height(Size::px(DROP_LINE_WIDTH));
    if is_shown {
        line.a11y_alt(t!("drop-place")).background((255, 255, 255))
    } else {
        line
    }
}

const ITEM_ICON_SIZE: f32 = 14.;

const HOVERED_ITEM_COLOR: Color = Color::from_rgb(60, 60, 60);

fn item_button(shown: Icon, name: String, on_press: impl Fn() + 'static) -> Element {
    let button = rect()
        .a11y_role(AccessibilityRole::Button)
        .a11y_alt(name.clone())
        .padding((2., 4.))
        .corner_radius(4.)
        .background(colors().surface_tertiary)
        .color((220, 220, 220))
        .on_pointer_down(|event: Event<PointerEventData>| event.stop_propagation())
        .on_press(move |event: Event<PressEventData>| {
            event.stop_propagation();
            on_press();
        })
        .child(icon(shown, ITEM_ICON_SIZE));
    TooltipContainer::new(Tooltip::new_text(name))
        .position(AttachedPosition::Left)
        .child(Hoverable::button(button))
        .into_element()
}

fn delete_button(
    id: ObjectId,
    panel: PanelState,
    (store, dispatcher, dialogs): (State<Store>, State<Dispatcher>, State<FileDialogs>),
) -> Element {
    item_button(Icon::Delete, t!("delete"), move || {
        if panel.allows_delete() {
            send(store, dispatcher, dialogs, ModelEvent::ObjectDeleted(id));
        }
    })
}

fn eye_button(
    object: &Object,
    (store, dispatcher, dialogs): (State<Store>, State<Dispatcher>, State<FileDialogs>),
) -> Element {
    let id = object.id();
    let visible = object.is_visible();
    let (icon, name) = if visible {
        (Icon::Visible, t!("hide"))
    } else {
        (Icon::Hidden, t!("show"))
    };
    item_button(icon, name, move || {
        send(
            store,
            dispatcher,
            dialogs,
            ModelEvent::VisibilityChanged {
                id,
                visible: !visible,
            },
        );
    })
}

fn click_event(id: ObjectId, is_drawing: bool) -> ModelEvent {
    if is_drawing {
        ModelEvent::DrawingClicked {
            id,
            random: random_number(),
        }
    } else {
        ModelEvent::ObjectClicked(id)
    }
}

fn image_item(
    object: &ImageObject,
    (handle, size): (ImageHandle, (f32, f32)),
    lines: ((Opacity, BlendMode), Element),
) -> Rect {
    picture_item(
        thumbnail(handle, size).into_element(),
        item_lines(lines, object.file_name()),
    )
}

fn drawing_item(
    name: String,
    (painter, size): (Option<RenderCallback>, (f32, f32)),
    lines: ((Opacity, BlendMode), Element),
) -> Rect {
    picture_item(
        painter
            .map(|painter| drawing_thumbnail(painter, size).into_element())
            .unwrap_or_else(|| rect().into_element()),
        item_lines(lines, name),
    )
}

fn picture_item(picture: Element, lines: Rect) -> Rect {
    item_content()
        .horizontal()
        .content(Content::Flex)
        .cross_align(Alignment::Center)
        .spacing(8.)
        .child(
            rect()
                .width(Size::px(THUMBNAIL_BOX))
                .height(Size::px(THUMBNAIL_BOX))
                .center()
                .child(picture),
        )
        .child(rect().width(Size::flex(1.)).child(lines))
}

fn thumbnail_size(object: &Object) -> (f32, f32) {
    let (width, height) = (object.width() as f32, object.height() as f32);
    let ratio = (THUMBNAIL_BOX / width).min(THUMBNAIL_BOX / height);
    (width * ratio, height * ratio)
}

fn thumbnail(handle: ImageHandle, (width, height): (f32, f32)) -> Image {
    image(handle)
        .a11y_alt(t!("thumbnail"))
        .aspect_ratio(AspectRatio::None)
        .width(Size::px(width))
        .height(Size::px(height))
}

fn drawing_thumbnail(painter: RenderCallback, (width, height): (f32, f32)) -> Rect {
    rect()
        .a11y_alt(t!("thumbnail"))
        .width(Size::px(width))
        .height(Size::px(height))
        .background(painter)
}

fn text_item(object: &TextObject, lines: ((Opacity, BlendMode), Element)) -> Rect {
    item_content().child(item_lines(lines, object.text().to_owned()))
}

fn item_lines(((opacity, blend), delete): ((Opacity, BlendMode), Element), name: String) -> Rect {
    rect()
        .width(Size::fill())
        .child(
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
                        .font_size(LOOK_LINE_FONT_SIZE)
                        .text(format!("{} {}%", blend_name(blend), opacity.get())),
                )
                .child(delete),
        )
        .child(
            panel_label()
                .width(Size::fill())
                .max_lines(1)
                .text_overflow(TextOverflow::Ellipsis)
                .text(name),
        )
}

const LINE_HEIGHT: f32 = 1.25;

fn panel_label() -> Label {
    label().line_height(LINE_HEIGHT)
}
