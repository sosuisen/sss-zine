use color_picker::Hoverable;
use freya::{i18n::t, prelude::*};
use sss_zine_core::{Event as ModelEvent, Model, ScrollAxis, ScrollBar};
use sss_zine_dispatcher::{Dispatcher, Store};

use crate::{FileDialogs, location_of, send};

const BAR_WIDTH: f32 = 12.;
const THUMB_WIDTH: f32 = 8.;
pub(crate) const BAR_LAYER: i16 = 800;

#[derive(Clone, Copy, PartialEq)]
pub(crate) struct ThumbDrag {
    axis: ScrollAxis,
    from: f32,
    bar: ScrollBar,
    track: f32,
}

#[derive(Clone, Copy)]
pub(crate) struct Scrolling {
    pub(crate) store: State<Store>,
    pub(crate) dispatcher: State<Dispatcher>,
    pub(crate) dialogs: State<FileDialogs>,
    pub(crate) thumb_drag: State<Option<ThumbDrag>>,
}

impl Scrolling {
    fn on_thumb_down(
        mut self,
        axis: ScrollAxis,
        bar: ScrollBar,
        track: f32,
        event: &Event<PointerEventData>,
    ) {
        if !event.is_primary() {
            return;
        }
        event.stop_propagation();
        self.thumb_drag.set(Some(ThumbDrag {
            axis,
            from: along(axis, location_of(event)),
            bar,
            track,
        }));
    }

    fn on_track_down(
        self,
        axis: ScrollAxis,
        bar: ScrollBar,
        thumb_start: f32,
        event: &Event<PointerEventData>,
    ) {
        if !event.is_primary() {
            return;
        }
        let location = event.element_location();
        let at = along(axis, (location.x as f32, location.y as f32));
        let page = if at < thumb_start {
            -bar.view_length
        } else {
            bar.view_length
        };
        self.scroll(axis, page);
    }

    fn scroll(self, axis: ScrollAxis, distance: f32) {
        let (dx, dy) = match axis {
            ScrollAxis::Horizontal => (distance, 0.),
            ScrollAxis::Vertical => (0., distance),
        };
        send(
            self.store,
            self.dispatcher,
            self.dialogs,
            ModelEvent::Scrolled { dx, dy },
        );
    }

    pub(crate) fn on_pointer_move(self, event: &Event<PointerEventData>) -> bool {
        let Some(drag) = *self.thumb_drag.peek() else {
            return false;
        };
        let Some(now) = self.store.peek().model().scroll_bar(drag.axis) else {
            return true;
        };
        let moved = along(drag.axis, location_of(event)) - drag.from;
        let target = drag.bar.offset + drag.bar.view_move(drag.track, moved);
        self.scroll(drag.axis, target - now.offset);
        true
    }

    pub(crate) fn on_pointer_up(mut self) {
        self.thumb_drag.set_if_modified(None);
    }
}

fn along(axis: ScrollAxis, point: (f32, f32)) -> f32 {
    match axis {
        ScrollAxis::Horizontal => point.0,
        ScrollAxis::Vertical => point.1,
    }
}

pub(crate) fn scroll_bars(model: &Model, scrolling: Scrolling) -> Vec<Element> {
    let Some((width, height)) = model.view_size() else {
        return Vec::new();
    };
    let horizontal = model.scroll_bar(ScrollAxis::Horizontal);
    let vertical = model.scroll_bar(ScrollAxis::Vertical);
    let corner = if horizontal.is_some() && vertical.is_some() {
        BAR_WIDTH
    } else {
        0.
    };
    [
        horizontal.map(|bar| {
            bar_view(
                scrolling,
                ScrollAxis::Horizontal,
                bar,
                width - corner,
                (0., height - BAR_WIDTH),
            )
        }),
        vertical.map(|bar| {
            bar_view(
                scrolling,
                ScrollAxis::Vertical,
                bar,
                height - corner,
                (width - BAR_WIDTH, 0.),
            )
        }),
    ]
    .into_iter()
    .flatten()
    .collect()
}

fn bar_view(
    scrolling: Scrolling,
    axis: ScrollAxis,
    bar: ScrollBar,
    track: f32,
    (left, top): (f32, f32),
) -> Element {
    let (start, length) = bar.thumb(track);
    let inset = (BAR_WIDTH - THUMB_WIDTH) / 2.;
    let (name, thumb_name, size, thumb_at, thumb_size) = match axis {
        ScrollAxis::Horizontal => (
            t!("horizontal-scroll-bar"),
            t!("horizontal-scroll-thumb"),
            (track, BAR_WIDTH),
            (start, inset),
            (length, THUMB_WIDTH),
        ),
        ScrollAxis::Vertical => (
            t!("vertical-scroll-bar"),
            t!("vertical-scroll-thumb"),
            (BAR_WIDTH, track),
            (inset, start),
            (THUMB_WIDTH, length),
        ),
    };
    rect()
        .layer(BAR_LAYER)
        .position(Position::new_absolute().left(left).top(top))
        .width(Size::px(size.0))
        .height(Size::px(size.1))
        .background((0, 0, 0, 60))
        .corner_radius(BAR_WIDTH / 2.)
        .a11y_role(AccessibilityRole::ScrollBar)
        .a11y_alt(name)
        .on_pointer_down(move |event: Event<PointerEventData>| {
            scrolling.on_track_down(axis, bar, start, &event);
        })
        .child(Hoverable::new(
            rect()
                .position(Position::new_absolute().left(thumb_at.0).top(thumb_at.1))
                .width(Size::px(thumb_size.0))
                .height(Size::px(thumb_size.1))
                .background((70, 70, 70))
                .border(
                    Border::new()
                        .fill((255, 255, 255, 200))
                        .width(1.)
                        .alignment(BorderAlignment::Inner),
                )
                .corner_radius(THUMB_WIDTH / 2.)
                .a11y_alt(thumb_name)
                .on_pointer_down(move |event: Event<PointerEventData>| {
                    scrolling.on_thumb_down(axis, bar, track, &event);
                }),
        ))
        .into_element()
}
