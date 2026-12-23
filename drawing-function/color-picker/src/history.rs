use std::rc::Rc;

use freya::prelude::*;

use crate::{
    hex::to_hex,
    hover::{HoverLook, Hoverable},
    mouse_focus::let_go_after_a_mouse_press,
};

/// The most colors that a color history keeps.
pub const HISTORY_LIMIT: usize = 16;
const IN_A_ROW: usize = 8;
const SIZE: f32 = 26.;
const GAP: f32 = 5.;

/// The colors that the panels have picked, the newest first.
///
/// The panels read it from the context. Provide it above every [`ColorPanel`](crate::ColorPanel).
/// A panel shows the first [`HISTORY_LIMIT`] colors and leaves out the rest.
#[derive(Clone)]
pub struct ColorHistory {
    colors: Rc<dyn Fn() -> Vec<Color>>,
    add: Rc<dyn Fn(Color)>,
}

impl ColorHistory {
    /// Returns the history that `colors` reads and `add` changes.
    ///
    /// `colors` returns the colors, the newest first. A panel calls `add` with the last picked
    /// color when it closes after a pick. `add` must put the color first.
    pub fn new(colors: impl Fn() -> Vec<Color> + 'static, add: impl Fn(Color) + 'static) -> Self {
        Self {
            colors: Rc::new(colors),
            add: Rc::new(add),
        }
    }

    /// Returns a history that only the memory keeps. It is lost when the component goes away.
    ///
    /// A picked color goes first. The same color is not kept twice. The history keeps the
    /// newest [`HISTORY_LIMIT`] colors.
    pub fn use_in_memory() -> Self {
        let kept = use_state(Vec::<Color>::new);
        use_hook(|| {
            Self::new(
                move || kept.read().clone(),
                move |color| {
                    let mut kept = kept;
                    let mut colors = kept.write();
                    colors.retain(|old| *old != color);
                    colors.insert(0, color);
                    colors.truncate(HISTORY_LIMIT);
                },
            )
        })
    }

    /// Puts the history into the context of the component and of its children.
    pub fn provide(self) {
        use_provide_context(move || self);
    }

    pub(crate) fn colors(&self) -> Vec<Color> {
        (self.colors)()
    }

    pub(crate) fn add(&self, color: Color) {
        (self.add)(color);
    }
}

pub(crate) fn history_rows(
    colors: &[Color],
    focuses: &[AccessibilityId],
    on_press: &EventHandler<Color>,
    (history, history_color): (&str, &str),
) -> Option<Rect> {
    let swatches: Vec<HistorySwatch> = colors
        .iter()
        .zip(focuses)
        .map(|(&color, &focus)| HistorySwatch {
            color,
            name: history_color.to_owned(),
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
            .a11y_alt(history.to_owned())
            .spacing(GAP)
            .children(rows)
    })
}

#[derive(PartialEq, Clone)]
struct HistorySwatch {
    color: Color,
    name: String,
    focus: AccessibilityId,
    on_press: EventHandler<Color>,
}

impl Component for HistorySwatch {
    fn render(&self) -> impl IntoElement {
        let color = self.color;
        let on_press = self.on_press.clone();
        let is_shown_focused = use_focus(self.focus)() == Focus::Keyboard;
        let colors = get_theme_or_default().read().colors.clone();
        let (edge, edge_width) = if is_shown_focused {
            (colors.text_primary, 2.)
        } else {
            (colors.border, 1.)
        };
        Hoverable::new(
            rect()
                .a11y_id(self.focus)
                .a11y_focusable(true)
                .a11y_role(AccessibilityRole::Button)
                .a11y_alt(format!("{} {}", self.name, to_hex(color)))
                .width(Size::px(SIZE))
                .height(Size::px(SIZE))
                .corner_radius(4.)
                .background(color)
                .border(
                    Border::new()
                        .fill(edge)
                        .width(edge_width)
                        .alignment(BorderAlignment::Inner),
                )
                .on_press(move |event: Event<PressEventData>| {
                    let_go_after_a_mouse_press(&event);
                    on_press.call(color);
                }),
        )
        .look(HoverLook::Edge)
    }
}
