use color_picker::Hoverable;
use freya::{i18n::t, prelude::*};
use sss_zine_core::{DialogPosition, Event as ModelEvent, FloatingDialog};
use sss_zine_dispatcher::{Dispatcher, Store};

use crate::{
    icon_button::{Icon, icon},
    location_of,
    object_options::ObjectOptions,
    theme::colors,
};

const CLOSE_ICON_SIZE: f32 = 12.;
pub(crate) const LAYER: i16 = 1000;
pub(crate) const MENU_LAYER: i16 = LAYER + 500;
const REACH: f32 = 40.;
const TITLE_BAR_HEIGHT: f32 = 22.;
const SCROLLBAR_WIDTH: f32 = 20.;

#[derive(Clone, Copy, PartialEq)]
pub(crate) struct KeptPlace {
    dialog: FloatingDialog,
    position: State<Option<(f32, f32)>>,
    store: State<Store>,
    dispatcher: State<Dispatcher>,
}

impl KeptPlace {
    pub(crate) fn use_new(
        dialog: FloatingDialog,
        store: State<Store>,
        dispatcher: State<Dispatcher>,
    ) -> Self {
        let position = use_state(|| {
            let kept = store.peek().model().dialog_position(dialog)?;
            Some((kept.left(), kept.top()))
        });
        Self {
            dialog,
            position,
            store,
            dispatcher,
        }
    }

    fn keep(self) {
        let Some(position) = self
            .position
            .peek()
            .and_then(|(left, top)| DialogPosition::new(left, top).ok())
        else {
            return;
        };
        if self.store.peek().model().dialog_position(self.dialog) == Some(position) {
            return;
        }
        let mut store = self.store;
        self.dispatcher.peek().dispatch(
            &mut store.write(),
            ModelEvent::DialogMoved {
                dialog: self.dialog,
                position,
            },
        );
    }
}

#[derive(Clone, Copy, PartialEq)]
pub(crate) struct DialogPlace {
    kept: KeptPlace,
    body_height: State<f32>,
    width: f32,
    first: (f32, f32),
}

impl DialogPlace {
    pub(crate) fn use_place(kept: KeptPlace, width: f32, first: (f32, f32)) -> Self {
        Self {
            kept,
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
        let place = self.kept.position.read().unwrap_or(self.first);
        self.inside_window(place, (width, height))
    }
}

fn window_size() -> (f32, f32) {
    let size = *Platform::get().current_window().root_size.peek();
    (size.width, size.height)
}

pub(crate) fn floating_dialog(
    title: String,
    place: DialogPlace,
    options: ObjectOptions,
    body: impl IntoElement,
) -> Rect {
    let DialogPlace {
        kept,
        mut body_height,
        ..
    } = place;
    let mut position = kept.position;
    let window = *Platform::get().current_window().root_size.read();
    let (left, top) = place.shown((window.width, window.height));
    let room = (window.height - top - TITLE_BAR_HEIGHT).max(0.);
    let height = *body_height.read();
    let gutter = if height > room { SCROLLBAR_WIDTH } else { 0. };
    rect()
        .a11y_role(AccessibilityRole::Dialog)
        .a11y_alt(title.clone())
        .position(Position::new_global().top(top).left(left))
        .layer(Layer::Relative(LAYER))
        .cursor(CursorIcon::Default)
        .width(Size::px(place.width))
        .overflow(Overflow::Clip)
        .corner_radius(8.)
        .theme_background()
        .theme_color()
        .border(
            Border::new()
                .fill(colors().border)
                .width(1.)
                .alignment(BorderAlignment::Inner),
        )
        .on_global_pointer_move(move |event: Event<PointerEventData>| {
            if let Some(offset) = options.grabbed() {
                let at = location_of(&event);
                position.set(Some(
                    place.inside_window((at.0 - offset.0, at.1 - offset.1), window_size()),
                ));
            }
        })
        .on_global_pointer_up(move |event: Event<PointerEventData>| {
            if event.is_primary() {
                kept.keep();
            }
        })
        .child(title_bar(title, (left, top), options))
        .child(
            ScrollView::new()
                .scroll_with_arrows(false)
                .width(Size::fill())
                .height(Size::px(height.min(room)))
                .show_scrollbar(height > room)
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

fn title_bar(title: String, (left, top): (f32, f32), options: ObjectOptions) -> Rect {
    rect()
        .width(Size::fill())
        .height(Size::px(TITLE_BAR_HEIGHT))
        .horizontal()
        .content(Content::Flex)
        .cross_align(Alignment::Center)
        .spacing(8.)
        .padding((2., 2., 2., 8.))
        .font_size(crate::size_field::SMALL_FONT_SIZE)
        .background(colors().surface_tertiary)
        .cursor(CursorIcon::Move)
        .on_pointer_down(move |event: Event<PointerEventData>| {
            if event.is_primary() {
                let at = location_of(&event);
                options.grab((at.0 - left, at.1 - top));
            }
        })
        .child(label().width(Size::flex(1.)).max_lines(1).text(title))
        .child(close_button(options))
}

fn close_button(options: ObjectOptions) -> TooltipContainer {
    let close = t!("close");
    let button = rect()
        .a11y_role(AccessibilityRole::Button)
        .padding(3.)
        .corner_radius(4.)
        .background(colors().surface_tertiary)
        .on_pointer_down(|event: Event<PointerEventData>| event.stop_propagation())
        .on_press(move |event: Event<PressEventData>| {
            event.stop_propagation();
            options.close();
        })
        .child(
            icon(Icon::Close, CLOSE_ICON_SIZE)
                .a11y_alt(close.clone())
                .a11y_builder({
                    let close = close.clone();
                    move |node| node.set_value(close)
                }),
        );
    TooltipContainer::new(Tooltip::new_text(close)).child(Hoverable::button(button))
}
