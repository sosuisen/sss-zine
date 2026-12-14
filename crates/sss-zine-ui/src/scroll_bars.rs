use freya::prelude::*;
use sss_zine_core::{Model, ScrollAxis, ScrollBar};

const BAR_WIDTH: f32 = 12.;
const THUMB_WIDTH: f32 = 8.;
const BAR_LAYER: i16 = 800;

pub(crate) fn scroll_bars(model: &Model) -> Vec<Element> {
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
                ScrollAxis::Horizontal,
                bar,
                width - corner,
                (0., height - BAR_WIDTH),
            )
        }),
        vertical.map(|bar| {
            bar_view(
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

fn bar_view(axis: ScrollAxis, bar: ScrollBar, track: f32, (left, top): (f32, f32)) -> Element {
    let (start, length) = bar.thumb(track);
    let inset = (BAR_WIDTH - THUMB_WIDTH) / 2.;
    let (name, size, thumb_at, thumb_size) = match axis {
        ScrollAxis::Horizontal => (
            "横のスクロールバー",
            (track, BAR_WIDTH),
            (start, inset),
            (length, THUMB_WIDTH),
        ),
        ScrollAxis::Vertical => (
            "縦のスクロールバー",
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
        .child(
            rect()
                .position(Position::new_absolute().left(thumb_at.0).top(thumb_at.1))
                .width(Size::px(thumb_size.0))
                .height(Size::px(thumb_size.1))
                .background((190, 190, 190))
                .corner_radius(THUMB_WIDTH / 2.),
        )
        .into_element()
}
