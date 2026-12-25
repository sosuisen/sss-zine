use color_picker::{ColorFocuses, OpenColorPanels};
use freya::{i18n::t, prelude::*};
use number_slider::SliderHost;
use sss_zine_core::{
    Arrow, DrawingSelectedEvent, Event as ModelEvent, ImageSelectedEvent, Model, ObjectGeometry,
    ResizeHandle, SelectedEvent, Selection, TextSelectedEvent, Zoom,
};
use sss_zine_dispatcher::{Dispatcher, Store};
use sss_zine_document::{DrawingObject, Object, ObjectId, Sheet, SheetSize};

use crate::{
    Clock, FileDialogs, FontFamilies, NewSheet, OpenMenus, RotateCursor,
    background_image_dialog::BackgroundImageDialog,
    confirm_leave_dialog::ConfirmLeaveDialog,
    drawing_menu::use_shape_menu_state,
    drawing_options::{DrawingOptionsDialog, DrawingOptionsPlace, DrawingTarget},
    dropdown::FocusHandOff,
    edit_items::EnabledEditItems,
    edit_steps::EditSteps,
    eyedropper::Eyedropper,
    format_dialog::{
        FormatDialog, FormatFocuses, FormatPlace, SelectedFormat, SelectedText, TextTools,
    },
    location_of,
    menu_row::MenuRow,
    missing_fonts_dialog::MissingFontsDialog,
    modal_dialogs::ModalDialogs,
    object_look::{Look, with_look, with_picture},
    object_options::ObjectOptions,
    object_panel::{
        PanelDrag, PanelState, end_panel_drag, move_panel_drag, object_panel, use_list_fit,
    },
    objects::{
        ImageHandles, ROTATE_HANDLE_CURSOR, TextFocuses, background_image_view, object_frame,
        object_layer, resize_cursor, resize_handle, rotate_handle, selection_frame, selection_line,
        sheet_paper, shown_handles, text_view,
    },
    random_number,
    scroll_bars::{BAR_LAYER, Scrolling, scroll_bars},
    send, send_to_drawing,
    sheet_settings::SheetSettingsDialog,
    step_end::StepEnd,
    text_editor::{TextEditing, selected_text_view, use_text_editing},
    theme::BACKDROP,
    toolbar::toolbar,
    undo_keys::undo_key,
};

#[derive(PartialEq)]
pub(crate) struct SheetView {
    pub(crate) store: State<Store>,
    pub(crate) dispatcher: State<Dispatcher>,
    pub(crate) dialogs: State<FileDialogs>,
    pub(crate) families: State<FontFamilies>,
    pub(crate) clock: State<Clock>,
    pub(crate) format: FormatPlace,
    pub(crate) drawing_place: DrawingOptionsPlace,
    pub(crate) options: ObjectOptions,
    pub(crate) has_menu_row: bool,
    pub(crate) edit_steps: EditSteps,
    pub(crate) modals: ModalDialogs,
    pub(crate) eyedropper: Eyedropper,
    pub(crate) new_sheet: NewSheet,
}

impl Component for SheetView {
    fn render_key(&self) -> DiffKey {
        DiffKey::U64(self.new_sheet.sheet)
    }

    fn render(&self) -> impl IntoElement {
        let (store, dispatcher, dialogs) = (self.store, self.dispatcher, self.dialogs);
        let sheet_origin = use_state(|| None::<(f32, f32)>);
        let handles = use_hook(ImageHandles::new);
        let drag = use_state(|| None::<Drag>);
        let panel_drag = use_state(|| None::<PanelDrag>);
        let panel = use_panel_state(panel_drag, self.clock, self.modals, self.options);
        let text_focuses = use_hook(TextFocuses::default);
        let text_tools = use_text_tools(self.families, self.format, self.options);
        let open_menu = use_state(|| None);
        let is_modal = self.modals.is_shown();
        let moves = use_view_moves(is_modal, (store, dispatcher, dialogs));
        let is_dialog_shown = is_modal || open_menu.read().is_some() || panel.shape_menu.is_open();
        let editing = use_text_editing(store, dispatcher);
        use_selected_text_focus(
            (store, editing),
            &text_focuses,
            (text_tools, panel),
            is_dialog_shown,
        );
        let selected = store.read().model().selected_object().map(Object::id);
        self.options.use_open_at_each_selection(selected);

        let store_ref = store.read();
        let model = store_ref.model();
        let sheet = model
            .sheet()
            .expect("contract: the sheet screen is shown after the sheet is made");
        let display_scale = Platform::get().current_window().scale_factor;
        handles.show(sheet, resized_drawing(model, *drag.read()));
        let view = SheetViewState {
            store,
            dispatcher,
            dialogs,
            sheet_origin,
            moves,
            is_file_over: panel.is_file_over,
            drag,
            rotate_cursor: use_state(RotateCursor::provided),
            panel_drag,
            display_scale,
            editing,
            eyedropper: self.eyedropper.provide(),
            menus: use_consume::<OpenMenus>(),
            sliders: use_consume::<SliderHost>(),
            color_panels: OpenColorPanels::provide(),
            options: self.options,
            modals: self.modals,
            edit_steps: self.edit_steps,
        };
        self.edit_steps
            .items
            .use_follow(move || view.enabled_edit_items());

        rect()
            .expanded()
            .content(Content::flex())
            .background(BACKDROP)
            .map(dragged_cursor(*drag.read(), &store.read()), Rect::cursor)
            .on_file_drop(move |event: Event<FileEventData>| view.on_file_drop(&event))
            .on_capture_global_pointer_move(move |event: Event<PointerEventData>| {
                move_panel_drag(panel_drag, &event);
            })
            .on_global_pointer_move(move |event: Event<PointerEventData>| {
                view.on_pointer_move(&event);
            })
            .on_global_pointer_up(move |event: Event<PointerEventData>| view.on_pointer_up(&event))
            .map(Some(view), with_global_keys_and_hover)
            .maybe_child(self.has_menu_row.then_some(MenuRow {
                store,
                dispatcher,
                dialogs,
                new_sheet: self.new_sheet,
                edit_steps: self.edit_steps,
                open: open_menu,
            }))
            .child(work_area(
                toolbar(model, (store, dispatcher, dialogs), self.new_sheet, panel),
                sheet_area(view, model, sheet, &handles, &text_focuses),
                object_panel(model, &handles, panel, store, dispatcher, dialogs),
                self.options,
            ))
            .children(self.dialogs_over(model))
            .children(option_dialogs(
                model,
                (store, dispatcher, dialogs),
                (text_tools, self.drawing_place),
                is_modal,
            ))
            .maybe_child(self.eyedropper.pick_layer(view.shown_sheet(model)))
    }
}

impl SheetView {
    fn dialogs_over(&self, model: &Model) -> Vec<Element> {
        let (store, dispatcher, dialogs) = (self.store, self.dispatcher, self.dialogs);
        let is_settings = self.modals.is_settings;
        let placement =
            model
                .pending_background_image()
                .is_some()
                .then_some(BackgroundImageDialog {
                    store,
                    dispatcher,
                    dialogs,
                });
        let settings = (*is_settings.read()).then_some(SheetSettingsDialog {
            store,
            dispatcher,
            dialogs,
            shown: is_settings,
        });
        let question = model
            .confirming_leave()
            .is_some()
            .then_some(ConfirmLeaveDialog {
                store,
                dispatcher,
                dialogs,
            });
        let fonts = (!model.missing_fonts().is_empty()).then_some(MissingFontsDialog {
            store,
            dispatcher,
            dialogs,
        });
        [
            placement.map(IntoElement::into_element),
            settings.map(IntoElement::into_element),
            question.map(IntoElement::into_element),
            fonts.map(IntoElement::into_element),
        ]
        .into_iter()
        .flatten()
        .collect()
    }
}

pub(crate) fn use_panel_state(
    drag: State<Option<PanelDrag>>,
    clock: State<Clock>,
    modals: ModalDialogs,
    options: ObjectOptions,
) -> PanelState {
    PanelState {
        drag,
        last_delete: use_state(|| None),
        clock,
        modals,
        is_file_over: use_state(|| false),
        shape_menu: use_shape_menu_state(modals.chosen_shape),
        options,
        list_fit: use_list_fit(),
        opacity_focus: use_a11y(),
        angle_focus: use_a11y(),
        width_focus: use_a11y(),
        height_focus: use_a11y(),
        keep_ratio_focus: use_a11y(),
        blend_focus: use_a11y(),
    }
}

fn option_dialogs(
    model: &Model,
    (store, dispatcher, dialogs): (State<Store>, State<Dispatcher>, State<FileDialogs>),
    (text_tools, drawing_place): (TextTools, DrawingOptionsPlace),
    is_modal: bool,
) -> Vec<Element> {
    let format = format_dialog(model, (store, dispatcher), text_tools, is_modal);
    let drawing = drawing_dialog(
        model,
        (store, dispatcher, dialogs),
        (text_tools.options, drawing_place),
        is_modal,
    );
    format
        .map(IntoElement::into_element)
        .into_iter()
        .chain(drawing.map(IntoElement::into_element))
        .collect()
}

fn drawing_dialog(
    model: &Model,
    (store, dispatcher, dialogs): (State<Store>, State<Dispatcher>, State<FileDialogs>),
    (options, place): (ObjectOptions, DrawingOptionsPlace),
    is_modal: bool,
) -> Option<DrawingOptionsDialog> {
    model.selected_object().and_then(Object::as_drawing)?;
    options.is_open().then_some(DrawingOptionsDialog {
        target: DrawingTarget {
            store,
            dispatcher,
            dialogs,
        },
        options,
        place,
        is_modal,
    })
}

fn format_dialog(
    model: &Model,
    (store, dispatcher): (State<Store>, State<Dispatcher>),
    text_tools: TextTools,
    is_modal: bool,
) -> Option<FormatDialog> {
    let text = model.selected_object().and_then(Object::as_text)?;
    let options = text_tools.options;
    options.is_open().then(|| FormatDialog {
        text: SelectedText::of(text),
        families: text_tools.families,
        selected: (!is_modal).then(|| SelectedFormat::of(text)),
        store,
        dispatcher,
        options,
        position: text_tools.format_position,
        focuses: text_tools.format_focuses,
        fields: [
            text_tools.font_size_focus,
            text_tools.font_family_focus,
            text_tools.text_color_focus,
        ],
    })
}

fn use_text_tools(
    families: State<FontFamilies>,
    format: FormatPlace,
    options: ObjectOptions,
) -> TextTools {
    TextTools {
        format_focuses: FormatFocuses::new(),
        color_focuses: ColorFocuses::provide(),
        options,
        format_position: format.position,
        font_size_focus: use_a11y(),
        font_family_focus: use_a11y(),
        text_color_focus: use_a11y(),
        families,
    }
}

fn work_area(
    toolbar: Rect,
    sheet: impl IntoElement,
    panel: impl IntoElement,
    options: ObjectOptions,
) -> Rect {
    rect()
        .width(Size::fill())
        .height(Size::flex(1.))
        .horizontal()
        .content(Content::Flex)
        .child(
            rect()
                .width(Size::flex(1.))
                .height(Size::fill())
                .overflow(Overflow::Clip)
                .child(
                    rect()
                        .width(Size::fill())
                        .on_sized(move |event: Event<SizedEventData>| {
                            options.measure_corner(event.area.max_x(), event.area.max_y());
                        })
                        .child(toolbar),
                )
                .child(sheet),
        )
        .child(panel)
}

fn use_selected_text_focus(
    (store, editing): (State<Store>, TextEditing),
    text_focuses: &TextFocuses,
    (text_tools, panel): (TextTools, PanelState),
    is_dialog_shown: bool,
) {
    let store_ref = store.read();
    let model = store_ref.model();
    let text_focus = model
        .selected_object()
        .filter(|_| model.shows_text_caret())
        .map(|text| text_focuses.of(text.id()));
    let is_text_focused = text_focus.is_some_and(|text_focus| text_focus.is_focused());
    let hand_off = use_consume::<FocusHandOff>();
    let sliders = use_consume::<SliderHost>();
    let is_tool_focused = text_tools.font_size_focus.is_focused()
        || hand_off.has_focus(text_tools.font_family_focus)
        || text_tools.text_color_focus.is_focused()
        || text_tools.format_focuses.is_any_focused()
        || text_tools.color_focuses.is_any_focused()
        || panel.opacity_focus.is_focused()
        || panel.angle_focus.is_focused()
        || panel.width_focus.is_focused()
        || panel.height_focus.is_focused()
        || panel.keep_ratio_focus.is_focused()
        || hand_off.has_focus(panel.blend_focus)
        || hand_off.holds_focus()
        || hand_off.is_pending()
        || sliders.holds_focus()
        || sliders.is_pending();
    use_side_effect_with_deps(
        &(
            text_focus,
            is_text_focused,
            is_tool_focused,
            is_dialog_shown,
        ),
        move |&(text_focus, _, is_tool_focused, is_dialog_shown)| {
            let Some(text_focus) = text_focus else {
                return;
            };
            if is_dialog_shown || is_tool_focused {
                editing.drop_composing();
            }
            if is_dialog_shown {
                if text_focus.is_focused() {
                    text_focus.request_unfocus();
                }
            } else if !is_tool_focused {
                text_focus.request_focus();
            }
        },
    );
}

#[derive(Clone, Copy, PartialEq)]
enum Drag {
    Pressed {
        offset: (f32, f32),
        at: (f32, f32),
        on_screen: (f32, f32),
        places_caret: bool,
    },
    Move {
        offset: (f32, f32),
    },
    Select,
    Resize {
        handle: ResizeHandle,
        offset: (f32, f32),
        ratio: (f64, f64),
        fixed: (f64, f64),
    },
    Rotate {
        offset: f64,
    },
}

fn resized_handle(drag: Option<Drag>) -> Option<ResizeHandle> {
    match drag? {
        Drag::Resize { handle, .. } => Some(handle),
        Drag::Pressed { .. } | Drag::Move { .. } | Drag::Select | Drag::Rotate { .. } => None,
    }
}

fn dragged_cursor(drag: Option<Drag>, store: &Store) -> Option<CursorIcon> {
    let rotation = store.model().selected_object()?.rotation();
    Some(resize_cursor(resized_handle(drag)?, rotation))
}

fn resized_drawing(model: &Model, drag: Option<Drag>) -> Option<ObjectId> {
    resized_handle(drag)?;
    model
        .selected_object()
        .and_then(Object::as_drawing)
        .map(DrawingObject::id)
}

#[derive(Clone, Copy)]
struct SheetViewState {
    store: State<Store>,
    dispatcher: State<Dispatcher>,
    dialogs: State<FileDialogs>,
    sheet_origin: State<Option<(f32, f32)>>,
    moves: ViewMoves,
    is_file_over: State<bool>,
    drag: State<Option<Drag>>,
    rotate_cursor: State<Option<RotateCursor>>,
    panel_drag: State<Option<PanelDrag>>,
    display_scale: State<f64>,
    editing: TextEditing,
    eyedropper: Eyedropper,
    menus: OpenMenus,
    sliders: SliderHost,
    color_panels: OpenColorPanels,
    edit_steps: EditSteps,
    options: ObjectOptions,
    modals: ModalDialogs,
}

#[derive(Clone, Copy)]
struct ViewMoves {
    view_origin: State<Option<(f32, f32)>>,
    is_shortcut_held: State<bool>,
    is_shift_held: State<bool>,
    is_space_held: State<bool>,
    pan_from: State<Option<(f32, f32)>>,
    is_modal: bool,
    scrolling: Scrolling,
}

fn use_view_moves(
    is_modal: bool,
    (store, dispatcher, dialogs): (State<Store>, State<Dispatcher>, State<FileDialogs>),
) -> ViewMoves {
    ViewMoves {
        view_origin: use_state(|| None),
        is_shortcut_held: use_state(|| false),
        is_shift_held: use_state(|| false),
        is_space_held: use_state(|| false),
        pan_from: use_state(|| None),
        is_modal,
        scrolling: Scrolling {
            store,
            dispatcher,
            dialogs,
            thumb_drag: use_state(|| None),
        },
    }
}

fn with_global_keys_and_hover(element: Rect, view: SheetViewState) -> Rect {
    let mut is_file_over = view.is_file_over;
    element
        .on_global_key_down(move |event: Event<KeyboardEventData>| view.on_key_down(&event))
        .on_global_key_up(move |event: Event<KeyboardEventData>| view.on_key_up(&event))
        .on_global_file_hover(move |_| is_file_over.set(true))
        .on_global_file_hover_cancelled(move |_| is_file_over.set(false))
}

impl SheetViewState {
    fn send(self, event: ModelEvent) {
        send(self.store, self.dispatcher, self.dialogs, event);
    }

    fn pointer_on_sheet(self, event: &Event<PointerEventData>) -> Option<(f32, f32)> {
        let origin = (*self.sheet_origin.peek())?;
        self.store
            .peek()
            .model()
            .sheet_point(location_of(event), origin)
    }

    fn framed_object(self, model: &Model) -> Option<&Object> {
        model
            .selected_object()
            .filter(|_| !self.eyedropper.is_picking())
    }

    fn shown_sheet(self, model: &Model) -> Option<Area> {
        let view = Area::new(
            (*self.moves.view_origin.read())?.into(),
            model.view_size()?.into(),
        );
        let size = model.sheet()?.size();
        let scale = model.scale()?;
        let sheet = Area::new(
            (*self.sheet_origin.read())?.into(),
            (size.width() as f32 * scale, size.height() as f32 * scale).into(),
        );
        view.intersection(&sheet)
    }

    fn on_pointer_down(self, event: &Event<PointerEventData>) {
        if !event.is_primary() || (self.menus.is_any_open() || self.sliders.is_any_open()) {
            return;
        }
        let Some(point) = self.pointer_on_sheet(event) else {
            return;
        };
        if self.press_selected_text(point) {
            return;
        }
        self.send(ModelEvent::SheetPressed {
            x: point.0,
            y: point.1,
            random: random_number(),
        });
        self.start_press(point, location_of(event), Object::is_visible);
    }

    fn place_caret(self, point: (f32, f32)) {
        if let Some((id, location)) = self.location_in_selected_text(point) {
            self.editing.place_caret(id, location);
        }
    }

    fn location_in_selected_text(self, point: (f32, f32)) -> Option<(ObjectId, (f32, f32))> {
        let store_ref = self.store.peek();
        let model_ref = store_ref.model();
        let object = model_ref
            .selected_object()
            .filter(|object| matches!(object, Object::Text(_)))?;
        Some((
            object.id(),
            text_location(object, point, model_ref.scale()?),
        ))
    }

    fn press_selected_text(self, point: (f32, f32)) -> bool {
        let Some((id, location)) = self.place_in_selected_text(point) else {
            return false;
        };
        self.start_drag(Drag::Select);
        self.editing.press(id, location);
        true
    }

    fn place_in_selected_text(self, point: (f32, f32)) -> Option<(ObjectId, (f32, f32))> {
        let store_ref = self.store.peek();
        let model_ref = store_ref.model();
        let object = model_ref
            .selected_object()
            .filter(|object| object.is_visible())?;
        let id = object.as_text()?.id();
        let scale = model_ref.scale()?;
        let location = text_location(object, point, scale);
        let height = text_area_height(object, self.editing.shown_height(id), scale);
        let is_inside = (0. ..object.width() as f32 * scale).contains(&location.0)
            && (0. ..height).contains(&location.1);
        is_inside.then_some((id, location))
    }

    fn on_backdrop_down(mut self, event: &Event<PointerEventData>) {
        if !event.is_primary()
            || (self.menus.is_any_open() || self.sliders.is_any_open())
            || self.press_selected_frame(event)
        {
            return;
        }
        if self.store.peek().model().selection() == Selection::NoSelection {
            return;
        }
        if let Some(mut selected) = self.dispatcher.peek().selected(&mut self.store.write()) {
            selected.dispatch(SelectedEvent::DeselectPressed);
        }
    }

    fn press_selected_frame(self, event: &Event<PointerEventData>) -> bool {
        let Some(point) = self.pointer_on_sheet(event) else {
            return false;
        };
        let is_inside = self
            .store
            .peek()
            .model()
            .selected_object()
            .is_some_and(|object| object.contains(point));
        if is_inside {
            self.start_press(point, location_of(event), |_| false);
        }
        is_inside
    }

    fn start_press(
        self,
        point: (f32, f32),
        on_screen: (f32, f32),
        places_caret: impl Fn(&Object) -> bool,
    ) {
        let drag = self
            .store
            .peek()
            .model()
            .selected_object()
            .map(|object| Drag::Pressed {
                offset: grab_offset(object, point),
                at: point,
                on_screen,
                places_caret: places_caret(object),
            });
        if let Some(drag) = drag {
            self.start_drag(drag);
        }
    }

    fn start_drag(mut self, drag: Drag) {
        self.drag.set(Some(drag));
        if let Some(mut text) = self
            .dispatcher
            .peek()
            .selected_text(&mut self.store.write())
        {
            text.dispatch(TextSelectedEvent::Pressed);
        }
    }

    fn on_grab_down(self, event: &Event<PointerEventData>) {
        if !event.is_primary() {
            return;
        }
        let Some(point) = self.pointer_on_sheet(event) else {
            return;
        };
        event.stop_propagation();
        self.start_press(point, location_of(event), |_| false);
    }

    fn on_pan_down(mut self, event: &Event<PointerEventData>) {
        if !event.is_primary() {
            return;
        }
        event.stop_propagation();
        self.moves.pan_from.set(Some(location_of(event)));
    }

    fn pan_to(mut self, event: &Event<PointerEventData>) -> bool {
        let Some(from) = *self.moves.pan_from.peek() else {
            return false;
        };
        let to = location_of(event);
        self.moves.pan_from.set(Some(to));
        self.send(ModelEvent::Scrolled {
            dx: from.0 - to.0,
            dy: from.1 - to.1,
        });
        true
    }

    fn on_pointer_move(self, event: &Event<PointerEventData>) {
        if self.moves.scrolling.on_pointer_move(event) || self.pan_to(event) {
            return;
        }
        let Some(drag) = *self.drag.peek() else {
            return;
        };
        let Some(point) = self.pointer_on_sheet(event) else {
            return;
        };
        match drag {
            Drag::Pressed { on_screen, .. } if is_click(on_screen, location_of(event)) => {}
            Drag::Pressed { offset, .. } => {
                let mut drag_state = self.drag;
                drag_state.set(Some(Drag::Move { offset }));
                self.move_selected((point.0 - offset.0, point.1 - offset.1));
            }
            Drag::Move { offset } => self.move_selected((point.0 - offset.0, point.1 - offset.1)),
            Drag::Select => self.select_to(point),
            Drag::Resize {
                handle,
                offset,
                ratio,
                fixed,
            } => {
                let to = (point.0 - offset.0, point.1 - offset.1);
                self.resize_selected(handle, to, ratio, fixed);
            }
            Drag::Rotate { offset } => self.turn_selected(point, offset),
        }
    }

    fn turn_selected(mut self, point: (f32, f32), offset: f64) {
        let by_15 = *self.moves.is_shift_held.peek();
        self.dispatcher
            .peek()
            .selected(&mut self.store.write())
            .expect("contract: a turn goes on only while an object is selected")
            .dispatch(SelectedEvent::TurnedToward {
                x: point.0,
                y: point.1,
                offset,
                by_15,
            });
    }

    fn select_to(self, point: (f32, f32)) {
        if let Some((id, location)) = self.location_in_selected_text(point) {
            self.editing.drag_to(id, location);
        }
    }

    fn move_selected(mut self, to: (f32, f32)) {
        self.dispatcher
            .peek()
            .selected(&mut self.store.write())
            .expect("contract: a drag goes on only while an object is selected")
            .dispatch(SelectedEvent::Dragged { x: to.0, y: to.1 });
    }

    fn resize_selected(
        mut self,
        handle: ResizeHandle,
        to: (f32, f32),
        ratio: (f64, f64),
        fixed: (f64, f64),
    ) {
        let keeps_ratio =
            *self.moves.is_shift_held.peek() != self.store.peek().model().keeps_ratio();
        if self.is_drawing_selected() {
            let event = if keeps_ratio {
                DrawingSelectedEvent::Resized {
                    handle,
                    x: to.0,
                    y: to.1,
                    ratio,
                    fixed,
                }
            } else {
                DrawingSelectedEvent::ResizedFreely {
                    handle,
                    x: to.0,
                    y: to.1,
                    fixed,
                }
            };
            send_to_drawing(self.store, self.dispatcher, self.dialogs, event);
            return;
        }
        let dispatcher = self.dispatcher.peek();
        let mut store = self.store.write();
        if let Some(mut image) = dispatcher.selected_image(&mut store) {
            let event = if keeps_ratio {
                ImageSelectedEvent::Resized {
                    handle,
                    x: to.0,
                    y: to.1,
                    ratio,
                    fixed,
                }
            } else {
                ImageSelectedEvent::ResizedFreely {
                    handle,
                    x: to.0,
                    y: to.1,
                    fixed,
                }
            };
            image.dispatch(event);
            return;
        }
        dispatcher
            .selected_text(&mut store)
            .expect("contract: a resize goes on only while an object is selected")
            .dispatch(TextSelectedEvent::Resized {
                handle,
                x: to.0,
                y: to.1,
                fixed,
            });
    }

    fn on_handle_down(self, handle: ResizeHandle, event: &Event<PointerEventData>) {
        if !event.is_primary() {
            return;
        }
        let Some(point) = self.pointer_on_sheet(event) else {
            return;
        };
        let drag = self.store.peek().model().selected_object().map(|object| {
            let at = object.turned(object.handle_point(handle));
            Drag::Resize {
                handle,
                offset: (point.0 - at.0, point.1 - at.1),
                ratio: (object.width(), object.height()),
                fixed: object.fixed_point(handle),
            }
        });
        if let Some(drag) = drag {
            event.stop_propagation();
            self.start_drag(drag);
        }
    }

    fn on_rotate_down(self, event: &Event<PointerEventData>) {
        if !event.is_primary() {
            return;
        }
        let Some(point) = self.pointer_on_sheet(event) else {
            return;
        };
        let drag = self
            .store
            .peek()
            .model()
            .selected_object()
            .and_then(|object| {
                Some(Drag::Rotate {
                    offset: object.direction_of(point)? - object.rotation().degrees(),
                })
            });
        if let Some(drag) = drag {
            event.stop_propagation();
            self.start_drag(drag);
        }
    }

    fn on_pointer_up(mut self, event: &Event<PointerEventData>) {
        if event.is_primary() {
            self.moves.scrolling.on_pointer_up();
            self.options.release();
            self.moves.pan_from.set_if_modified(None);
            match *self.drag.peek() {
                Some(Drag::Select) => self.editing.release(),
                Some(Drag::Pressed {
                    at,
                    places_caret: true,
                    ..
                }) => self.place_caret(at),
                _ => {}
            }
            if let Some(Drag::Resize { ratio, .. }) = *self.drag.peek()
                && self.is_drawing_selected()
            {
                send_to_drawing(
                    self.store,
                    self.dispatcher,
                    self.dialogs,
                    DrawingSelectedEvent::ResizeEnded { from: ratio },
                );
            }
            if matches!(
                *self.drag.peek(),
                Some(Drag::Move { .. } | Drag::Resize { .. } | Drag::Rotate { .. })
            ) {
                StepEnd::new(self.store, self.dispatcher).send();
            }
            self.drag.set_if_modified(None);
            end_panel_drag(self.panel_drag, self.store, self.dispatcher, self.dialogs);
        }
    }

    fn on_file_drop(mut self, event: &Event<FileEventData>) {
        self.is_file_over.set(false);
        if self.moves.is_modal {
            return;
        }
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

    fn on_key_down(mut self, event: &KeyboardEventData) {
        let is_held =
            event.modifiers.contains(Modifiers::ctrl_or_meta()) || is_shortcut_key(&event.key);
        self.moves.is_shortcut_held.set_if_modified(is_held);
        self.moves.is_shift_held.set_if_modified(
            event.modifiers.contains(Modifiers::SHIFT) || event.key == Key::Named(NamedKey::Shift),
        );
        if event.code == Code::Space {
            self.moves
                .is_space_held
                .set_if_modified(!self.is_shown_text_selected());
        }
        if self.moves.is_modal {
            return;
        }
        if is_delete_key(event) && !self.is_busy() {
            self.send(ModelEvent::DeletePressed);
        }
        if let Some((arrow, with_shift)) = pressed_arrow(event)
            && !self.is_busy()
        {
            self.send(ModelEvent::ArrowPressed { arrow, with_shift });
        }
        if let Some(command) = undo_key(event)
            && !self.menus.is_any_open()
        {
            self.edit_steps.press(command);
        }
        if !is_held {
            return;
        }
        if let Some(zoom) = zoom_of(&event.key) {
            self.send(ModelEvent::Zoomed { zoom, anchor: None });
        }
    }

    fn enabled_edit_items(self) -> Option<EnabledEditItems> {
        if self.modals.is_shown()
            || self.is_dragging()
            || self.menus.is_list_open()
            || self.sliders.holds_focus()
            || self.sliders.is_pending()
            || self.color_panels.is_any_open()
            || self.editing.is_composing()
        {
            return None;
        }
        let store = self.store.read();
        Some(EnabledEditItems {
            undo: store.model().can_undo(),
            redo: store.model().can_redo(),
        })
    }

    fn is_dragging(self) -> bool {
        self.drag.read().is_some()
            || self.panel_drag.read().is_some()
            || self.moves.pan_from.read().is_some()
            || self.moves.scrolling.thumb_drag.read().is_some()
            || self.options.grabbed().is_some()
    }

    fn is_busy(self) -> bool {
        self.is_dragging()
            || (self.menus.is_any_open() || self.sliders.is_any_open())
            || self.color_panels.is_any_open()
    }

    fn is_drawing_selected(self) -> bool {
        matches!(
            self.store.peek().model().selection(),
            Selection::DrawingSelected(_)
        )
    }

    fn is_shown_text_selected(self) -> bool {
        self.store
            .peek()
            .model()
            .selected_object()
            .is_some_and(|object| object.is_visible() && object.as_text().is_some())
    }

    fn on_key_up(mut self, event: &KeyboardEventData) {
        if event.code == Code::Space {
            self.moves.is_space_held.set_if_modified(false);
        }
        if arrow_of(&event.key).is_some() && !self.moves.is_modal && !self.is_busy() {
            self.send(ModelEvent::StepEnded);
        }
        let is_held =
            event.modifiers.contains(Modifiers::ctrl_or_meta()) && !is_shortcut_key(&event.key);
        self.moves.is_shortcut_held.set_if_modified(is_held);
        self.moves.is_shift_held.set_if_modified(
            event.modifiers.contains(Modifiers::SHIFT) && event.key != Key::Named(NamedKey::Shift),
        );
    }

    fn on_wheel(self, event: &WheelEventData) {
        if self.moves.is_modal {
            return;
        }
        if !*self.moves.is_shortcut_held.peek() {
            self.scroll_by_wheel(event);
            return;
        }
        let Some(origin) = *self.moves.view_origin.peek() else {
            return;
        };
        let zoom = if event.delta_y > 0. {
            Zoom::In
        } else if event.delta_y < 0. {
            Zoom::Out
        } else {
            return;
        };
        let at = event.global_location;
        self.send(ModelEvent::Zoomed {
            zoom,
            anchor: Some((at.x as f32 - origin.0, at.y as f32 - origin.1)),
        });
    }

    fn scroll_by_wheel(self, event: &WheelEventData) {
        let (dx, dy) = if *self.moves.is_shift_held.peek() && event.delta_x == 0. {
            (event.delta_y, event.delta_x)
        } else {
            (event.delta_x, event.delta_y)
        };
        self.send(ModelEvent::Scrolled {
            dx: -dx as f32,
            dy: -dy as f32,
        });
    }

    fn on_area_sized(mut self, event: &Event<SizedEventData>) {
        self.moves
            .view_origin
            .set_if_modified(Some((event.area.min_x(), event.area.min_y())));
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

const PAN_LAYER: i16 = BAR_LAYER - 1;

fn is_shortcut_key(key: &Key) -> bool {
    let modifier = match key {
        Key::Named(NamedKey::Control) => Modifiers::CONTROL,
        Key::Named(NamedKey::Meta) => Modifiers::META,
        _ => return false,
    };
    modifier == Modifiers::ctrl_or_meta()
}

fn is_delete_key(event: &KeyboardEventData) -> bool {
    let is_key = event.key == Key::Named(NamedKey::Delete)
        || (cfg!(target_os = "macos") && event.key == Key::Named(NamedKey::Backspace));
    is_key && event.modifiers.is_empty()
}

fn arrow_of(key: &Key) -> Option<Arrow> {
    match key {
        Key::Named(NamedKey::ArrowLeft) => Some(Arrow::Left),
        Key::Named(NamedKey::ArrowRight) => Some(Arrow::Right),
        Key::Named(NamedKey::ArrowUp) => Some(Arrow::Up),
        Key::Named(NamedKey::ArrowDown) => Some(Arrow::Down),
        _ => None,
    }
}

fn pressed_arrow(event: &KeyboardEventData) -> Option<(Arrow, bool)> {
    let arrow = arrow_of(&event.key)?;
    if event.modifiers.is_empty() {
        Some((arrow, false))
    } else if event.modifiers == Modifiers::SHIFT {
        Some((arrow, true))
    } else {
        None
    }
}

fn zoom_of(key: &Key) -> Option<Zoom> {
    let Key::Character(character) = key else {
        return None;
    };
    match character.as_str() {
        "+" | "=" | ";" => Some(Zoom::In),
        "-" => Some(Zoom::Out),
        "0" => Some(Zoom::Actual),
        "9" => Some(Zoom::Fit),
        _ => None,
    }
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
        .overflow(Overflow::Clip)
        .on_sized(move |event: Event<SizedEventData>| view.on_area_sized(&event))
        .on_wheel(move |event: Event<WheelEventData>| view.on_wheel(&event))
        .child(
            rect()
                .position(Position::new_absolute())
                .expanded()
                .on_pointer_down(move |event: Event<PointerEventData>| {
                    view.on_backdrop_down(&event);
                }),
        )
        .maybe_child(
            model
                .scale()
                .zip(model.sheet_position())
                .map(|(scale, (left, top))| {
                    let size = sheet.size();
                    rect()
                        .position(Position::new_absolute().left(left).top(top))
                        .width(Size::px(size.width() as f32 * scale))
                        .height(Size::px(size.height() as f32 * scale))
                        .child(sheet_rect(view, model, sheet, handles, text_focuses, scale))
                        .children(grab_strips(
                            view,
                            model,
                            size,
                            scale,
                            object_layer(sheet.objects().len() + 1),
                        ))
                        .children(selection_marks(view, model, sheet, scale))
                }),
        )
        .maybe_child(
            (*view.moves.is_space_held.read() || view.moves.pan_from.read().is_some()).then(|| {
                rect()
                    .layer(PAN_LAYER)
                    .position(Position::new_absolute())
                    .expanded()
                    .cursor(if view.moves.pan_from.read().is_some() {
                        CursorIcon::Grabbing
                    } else {
                        CursorIcon::Grab
                    })
                    .a11y_alt(t!("pan-hand"))
                    .on_pointer_down(move |event: Event<PointerEventData>| view.on_pan_down(&event))
            }),
        )
        .maybe_child(
            matches!(*view.drag.read(), Some(Drag::Rotate { .. })).then(|| {
                rect()
                    .layer(PAN_LAYER)
                    .position(Position::new_absolute())
                    .expanded()
                    .cursor(ROTATE_HANDLE_CURSOR)
            }),
        )
        .maybe(!view.eyedropper.is_picking(), |el| {
            el.children(scroll_bars(model, view.moves.scrolling))
        })
}

fn sheet_rect(
    view: SheetViewState,
    model: &Model,
    sheet: &Sheet,
    handles: &ImageHandles,
    text_focuses: &TextFocuses,
    scale: f32,
) -> Rect {
    let selected_object = model.selected_object();
    let selected = selected_object.map(Object::id);
    let sheet_rect = sheet_paper(sheet, scale)
        .a11y_role(AccessibilityRole::Canvas)
        .a11y_alt(t!("sheet"))
        .on_pointer_down(move |event: Event<PointerEventData>| view.on_pointer_down(&event))
        .on_sized(move |event: Event<SizedEventData>| view.on_sheet_sized(&event))
        .maybe_child(
            background_image_view(sheet, handles, scale)
                .map(|view| view.a11y_alt(t!("background-image"))),
        )
        .children(
            sheet
                .objects()
                .iter()
                .enumerate()
                .filter(|(_, object)| object.is_visible())
                .map(|(index, object)| {
                    let layer = object_layer(index);
                    let frame = match object {
                        Object::Image(_) => object_frame(object, scale, layer)
                            .a11y_role(AccessibilityRole::Image)
                            .a11y_alt(t!("image")),
                        Object::Text(text) if selected == Some(text.id()) => {
                            let view = selected_text_view(
                                text,
                                object.rotation(),
                                (&view.editing, handles.resources()),
                                (scale, layer),
                                text_focuses.of(text.id()),
                            );
                            return with_look(view, Look::of(object, sheet.size(), scale));
                        }
                        Object::Text(text) => {
                            text_view(text, scale, layer, text_focuses.of(text.id()))
                        }
                        Object::Drawing(_) => {
                            object_frame(object, scale, layer).a11y_alt(t!("drawing-object"))
                        }
                    };
                    with_picture(
                        frame.into_element(),
                        sheet.size(),
                        handles.picture_of(object, scale),
                    )
                }),
        )
        .maybe_child(view.framed_object(model).map(|object| {
            let frame = selection_frame(object, scale, object_layer(sheet.objects().len()));
            let frame = match object {
                Object::Text(text) if object.is_visible() => {
                    let focus = text_focuses.of(text.id());
                    frame
                        .cursor(CursorIcon::Text)
                        .on_pointer_down(move |_| focus.request_focus())
                }
                _ => frame,
            };
            with_look(
                frame.into_element(),
                Look::frame_of(object, sheet.size(), scale),
            )
        }));
    if *view.is_file_over.read() && !view.moves.is_modal {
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

const GRAB_WIDTH: f32 = 8.;
const CLICK_SLOP: f32 = 4.;
const CLICK_SLOP_ROUNDING: f32 = 0.001;

fn is_click(from: (f32, f32), to: (f32, f32)) -> bool {
    (to.0 - from.0).hypot(to.1 - from.1) <= CLICK_SLOP + CLICK_SLOP_ROUNDING
}

fn grab_offset(object: &Object, point: (f32, f32)) -> (f32, f32) {
    (point.0 - object.x() as f32, point.1 - object.y() as f32)
}

fn text_location(object: &Object, point: (f32, f32), scale: f32) -> (f32, f32) {
    let point = object.frame_point_at(point);
    (
        (point.0 - object.x() as f32) * scale,
        (point.1 - object.y() as f32) * scale,
    )
}

fn text_area_height(object: &Object, shown_height: Option<f32>, scale: f32) -> f32 {
    let frame_height = object.height() as f32 * scale;
    shown_height.map_or(frame_height, |height| height.max(frame_height))
}

fn grab_strips(
    view: SheetViewState,
    model: &Model,
    sheet: SheetSize,
    scale: f32,
    layer: i16,
) -> Vec<Element> {
    let Some(object) = view
        .framed_object(model)
        .filter(|object| object.as_text().is_some())
    else {
        return Vec::new();
    };
    let shown_height = view
        .editing
        .read_shown_height(object.id())
        .filter(|_| object.is_visible());
    let (x, y) = (object.x() as f32 * scale, object.y() as f32 * scale);
    let (width, height) = (
        object.width() as f32 * scale,
        text_area_height(object, shown_height, scale),
    );
    let wide = width + GRAB_WIDTH * 2.;
    [
        (-GRAB_WIDTH, -GRAB_WIDTH, wide, GRAB_WIDTH),
        (-GRAB_WIDTH, height, wide, GRAB_WIDTH),
        (-GRAB_WIDTH, 0., GRAB_WIDTH, height),
        (width, 0., GRAB_WIDTH, height),
    ]
    .into_iter()
    .map(|(left, top, width, height)| {
        let strip = rect()
            .layer(layer)
            .position(Position::new_absolute().left(x + left).top(y + top))
            .width(Size::px(width))
            .height(Size::px(height))
            .cursor(CursorIcon::Move)
            .on_pointer_down(move |event: Event<PointerEventData>| view.on_grab_down(&event))
            .into_element();
        let look = Look::strip_of(object, sheet, scale, (x + left, y + top, width, height));
        with_look(strip, look)
    })
    .collect()
}

fn selection_marks(view: SheetViewState, model: &Model, sheet: &Sheet, scale: f32) -> Vec<Element> {
    let Some(object) = view.framed_object(model) else {
        return Vec::new();
    };
    let bottom = sheet.objects().len() + 1;
    let line = with_look(
        selection_line(object, scale, object_layer(bottom)).into_element(),
        Look::frame_of(object, sheet.size(), scale),
    );
    let rotate = rotate_handle(
        object,
        scale,
        object_layer(bottom + ResizeHandle::ALL.len()),
    )
    .on_pointer_down(move |event: Event<PointerEventData>| view.on_rotate_down(&event))
    .on_pointer_enter(move |_: Event<PointerEventData>| {
        let is_panning = *view.moves.is_space_held.peek() || view.moves.pan_from.peek().is_some();
        if let Some(rotate_cursor) = view.rotate_cursor.peek().as_ref()
            && !is_panning
        {
            rotate_cursor.show();
        }
    })
    .into_element();
    std::iter::once(line)
        .chain(resize_handles(view, object, scale, bottom + 1))
        .chain(std::iter::once(rotate))
        .collect()
}

fn resize_handles(
    view: SheetViewState,
    object: &Object,
    scale: f32,
    bottom: usize,
) -> Vec<Element> {
    shown_handles(object.width(), object.height(), scale)
        .into_iter()
        .enumerate()
        .map(|(index, handle)| {
            resize_handle(object, handle, scale, object_layer(bottom + index))
                .on_pointer_down(move |event: Event<PointerEventData>| {
                    view.on_handle_down(handle, &event);
                })
                .into_element()
        })
        .collect()
}
