use freya::prelude::*;
use sss_zine_core::{Event as ModelEvent, RgbColor};
use sss_zine_dispatcher::{Dispatcher, Store};

use crate::{mouse_focus::let_go_after_a_mouse_press, rgb::color_of};

const HISTORY: &str = "色の履歴";
const HISTORY_COLOR: &str = "履歴の色";
const IN_A_ROW: usize = 8;
const SIZE: f32 = 26.;
const GAP: f32 = 5.;
const EDGE: (u8, u8, u8) = (200, 200, 200);
const FOCUSED_EDGE: (u8, u8, u8) = (60, 60, 60);

#[derive(Clone, Copy)]
pub(crate) struct ColorHistory {
    store: State<Store>,
    dispatcher: State<Dispatcher>,
}

impl ColorHistory {
    pub(crate) fn provide(store: State<Store>, dispatcher: State<Dispatcher>) {
        use_provide_context(move || Self { store, dispatcher });
    }

    pub(crate) fn colors(self) -> Vec<RgbColor> {
        self.store.read().model().color_history().to_vec()
    }

    pub(crate) fn add(self, color: RgbColor) {
        let mut store = self.store;
        let effects = self
            .dispatcher
            .peek()
            .dispatch(&mut store.write(), ModelEvent::ColorUsed(color));
        debug_assert!(effects.is_empty());
    }
}

pub(crate) fn history_rows(
    colors: &[RgbColor],
    focuses: &[AccessibilityId],
    on_press: &EventHandler<RgbColor>,
) -> Option<Rect> {
    let swatches: Vec<HistorySwatch> = colors
        .iter()
        .zip(focuses)
        .map(|(&color, &focus)| HistorySwatch {
            color,
            focus,
            on_press: on_press.clone(),
        })
        .collect();
    let rows = swatches.chunks(IN_A_ROW).map(|row| {
        rect()
            .horizontal()
            .spacing(GAP)
            .children(row.iter().cloned().map(IntoElement::into_element))
            .into_element()
    });
    (!swatches.is_empty()).then(|| {
        rect()
            .a11y_role(AccessibilityRole::Group)
            .a11y_alt(HISTORY)
            .spacing(GAP)
            .children(rows)
    })
}

#[derive(PartialEq, Clone)]
struct HistorySwatch {
    color: RgbColor,
    focus: AccessibilityId,
    on_press: EventHandler<RgbColor>,
}

impl Component for HistorySwatch {
    fn render(&self) -> impl IntoElement {
        let color = self.color;
        let on_press = self.on_press.clone();
        let is_shown_focused = use_focus(self.focus)() == Focus::Keyboard;
        let (edge, edge_width) = if is_shown_focused {
            (FOCUSED_EDGE, 2.)
        } else {
            (EDGE, 1.)
        };
        rect()
            .a11y_id(self.focus)
            .a11y_focusable(true)
            .a11y_role(AccessibilityRole::Button)
            .a11y_alt(format!("{HISTORY_COLOR} {}", color.to_hex()))
            .width(Size::px(SIZE))
            .height(Size::px(SIZE))
            .corner_radius(4.)
            .background(color_of(color))
            .border(
                Border::new()
                    .fill(edge)
                    .width(edge_width)
                    .alignment(BorderAlignment::Inner),
            )
            .on_press(move |event: Event<PressEventData>| {
                let_go_after_a_mouse_press(&event);
                on_press.call(color);
            })
    }
}
