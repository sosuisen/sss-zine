use std::{cell::RefCell, rc::Rc};

use freya::prelude::*;
use sss_zine_dispatcher::Store;

use crate::{
    icon_button::{Icon, icon},
    is_dialog_escape, location_of,
    object_options::ObjectOptions,
};

const CLOSE: &str = "閉じる";
const CLOSE_ICON_SIZE: f32 = 16.;
const LAYER: i16 = 1000;
const REACH: f32 = 40.;
const TITLE_BAR_HEIGHT: f32 = 32.;
const SCROLLBAR_WIDTH: f32 = 20.;

#[derive(Clone, Copy, PartialEq)]
pub(crate) struct DialogPlace {
    position: State<Option<(f32, f32)>>,
    grab: State<Option<(f32, f32)>>,
    body_height: State<f32>,
    width: f32,
    first: (f32, f32),
}

impl DialogPlace {
    pub(crate) fn use_place(
        position: State<Option<(f32, f32)>>,
        width: f32,
        first: (f32, f32),
    ) -> Self {
        Self {
            position,
            grab: use_state(|| None),
            body_height: use_state(|| f32::MAX),
            width,
            first,
        }
    }

    fn inside_window(self, (left, top): (f32, f32), (width, height): (f32, f32)) -> (f32, f32) {
        (
            left.clamp(0., (width - self.width).max(0.)),
            top.clamp(0., (height - REACH).max(0.)),
        )
    }

    fn shown(self, (width, height): (f32, f32)) -> (f32, f32) {
        let place = self.position.read().unwrap_or(self.first);
        self.inside_window(place, (width, height))
    }
}

fn window_size() -> (f32, f32) {
    let size = *Platform::get().current_window().root_size.peek();
    (size.width, size.height)
}

#[derive(Clone, Default)]
pub(crate) struct FieldFocuses(Rc<RefCell<Vec<AccessibilityId>>>);

impl PartialEq for FieldFocuses {
    fn eq(&self, other: &Self) -> bool {
        Rc::ptr_eq(&self.0, &other.0)
    }
}

impl FieldFocuses {
    pub(crate) fn add(&self, focus: AccessibilityId) {
        let mut focuses = self.0.borrow_mut();
        if !focuses.contains(&focus) {
            focuses.push(focus);
        }
    }

    fn all(&self) -> Vec<AccessibilityId> {
        self.0.borrow().clone()
    }
}

pub(crate) struct Closing {
    pub(crate) options: ObjectOptions,
    pub(crate) store: State<Store>,
    pub(crate) is_covered: bool,
    pub(crate) fields: FieldFocuses,
}

pub(crate) fn floating_dialog(
    title: &'static str,
    place: DialogPlace,
    closing: Closing,
    body: impl IntoElement,
) -> Rect {
    let DialogPlace {
        mut position,
        mut grab,
        mut body_height,
        ..
    } = place;
    let window = *Platform::get().current_window().root_size.read();
    let (left, top) = place.shown((window.width, window.height));
    let room = (window.height - top - TITLE_BAR_HEIGHT).max(0.);
    let height = *body_height.read();
    let gutter = if height > room { SCROLLBAR_WIDTH } else { 0. };
    let Closing {
        options,
        store,
        is_covered,
        fields,
    } = closing;
    rect()
        .a11y_role(AccessibilityRole::Dialog)
        .a11y_alt(title)
        .position(Position::new_global().top(top).left(left))
        .layer(Layer::Relative(LAYER))
        .width(Size::px(place.width))
        .overflow(Overflow::Clip)
        .corner_radius(8.)
        .background((255, 255, 255))
        .color((0, 0, 0))
        .border(
            Border::new()
                .fill((150, 150, 150))
                .width(1.)
                .alignment(BorderAlignment::Inner),
        )
        .on_global_pointer_move(move |event: Event<PointerEventData>| {
            if let Some(offset) = *grab.peek() {
                let at = location_of(&event);
                position.set(Some(
                    place.inside_window((at.0 - offset.0, at.1 - offset.1), window_size()),
                ));
            }
        })
        .on_global_pointer_up(move |_| grab.set_if_modified(None))
        .on_global_key_down(move |event: Event<KeyboardEventData>| {
            if is_dialog_escape(&event, store, is_covered, &fields.all()) {
                options.close();
            }
        })
        .child(title_bar(title, (left, top), grab, options))
        .child(
            ScrollView::new()
                .width(Size::fill())
                .height(Size::px(height.min(room)))
                .child(
                    rect()
                        .width(Size::fill())
                        .padding((0., gutter, 0., 0.))
                        .on_sized(move |event: Event<SizedEventData>| {
                            body_height.set_if_modified(event.area.height());
                        })
                        .child(body),
                ),
        )
}

fn title_bar(
    title: &'static str,
    (left, top): (f32, f32),
    mut grab: State<Option<(f32, f32)>>,
    options: ObjectOptions,
) -> Rect {
    rect()
        .width(Size::fill())
        .height(Size::px(TITLE_BAR_HEIGHT))
        .horizontal()
        .content(Content::Flex)
        .cross_align(Alignment::Center)
        .spacing(8.)
        .padding((4., 4., 4., 8.))
        .background((70, 70, 70))
        .color((255, 255, 255))
        .cursor(CursorIcon::Move)
        .on_pointer_down(move |event: Event<PointerEventData>| {
            if event.is_primary() {
                let at = location_of(&event);
                grab.set(Some((at.0 - left, at.1 - top)));
            }
        })
        .child(label().width(Size::flex(1.)).max_lines(1).text(title))
        .child(CloseButton { options })
}

#[derive(PartialEq)]
struct CloseButton {
    options: ObjectOptions,
}

impl Component for CloseButton {
    fn render(&self) -> impl IntoElement {
        let mut is_hovered = use_state(|| false);
        let options = self.options;
        let background = if *is_hovered.read() {
            (110, 110, 110)
        } else {
            (70, 70, 70)
        };
        let button = rect()
            .a11y_role(AccessibilityRole::Button)
            .padding(4.)
            .corner_radius(4.)
            .background(background)
            .cursor(CursorIcon::Pointer)
            .on_pointer_over(move |_| is_hovered.set_if_modified(true))
            .on_pointer_out(move |_| is_hovered.set_if_modified(false))
            .on_pointer_down(|event: Event<PointerEventData>| event.stop_propagation())
            .on_press(move |event: Event<PressEventData>| {
                event.stop_propagation();
                options.close();
            })
            .child(
                icon(Icon::Close, CLOSE_ICON_SIZE)
                    .a11y_alt(CLOSE)
                    .a11y_builder(|node| node.set_value(CLOSE)),
            );
        TooltipContainer::new(Tooltip::new_text(CLOSE)).child(button)
    }
}
