use freya::{i18n::t, prelude::*};

use crate::{
    icon_button::{Icon, icon},
    location_of,
    object_options::ObjectOptions,
    theme::colors,
};

const CLOSE_ICON_SIZE: f32 = 12.;
pub(crate) const LAYER: i16 = 1000;
const REACH: f32 = 40.;
const TITLE_BAR_HEIGHT: f32 = 22.;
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

pub(crate) fn floating_dialog(
    title: String,
    place: DialogPlace,
    options: ObjectOptions,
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
    rect()
        .a11y_role(AccessibilityRole::Dialog)
        .a11y_alt(title.clone())
        .position(Position::new_global().top(top).left(left))
        .layer(Layer::Relative(LAYER))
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
            if let Some(offset) = *grab.peek() {
                let at = location_of(&event);
                position.set(Some(
                    place.inside_window((at.0 - offset.0, at.1 - offset.1), window_size()),
                ));
            }
        })
        .on_global_pointer_up(move |_| grab.set_if_modified(None))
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
    title: String,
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
        .padding((2., 2., 2., 8.))
        .font_size(crate::size_field::SMALL_FONT_SIZE)
        .background(colors().surface_tertiary)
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
        let close = t!("close");
        let colors = colors();
        let background = if *is_hovered.read() {
            colors.surface_secondary
        } else {
            colors.surface_tertiary
        };
        let button = rect()
            .a11y_role(AccessibilityRole::Button)
            .padding(3.)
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
                    .a11y_alt(close.clone())
                    .a11y_builder({
                        let close = close.clone();
                        move |node| node.set_value(close)
                    }),
            );
        TooltipContainer::new(Tooltip::new_text(close)).child(button)
    }
}
