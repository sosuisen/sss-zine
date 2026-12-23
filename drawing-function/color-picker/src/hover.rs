use freya::prelude::*;

const LIGHTER: f32 = 0.2;

/// How an element looks while the pointer is over it.
#[derive(Clone, Copy, PartialEq)]
pub enum HoverLook {
    /// The background of a hovered button of the theme.
    Button,
    /// The given background.
    Background(Color),
    /// The given color of the text.
    Text(Color),
    /// A line in the text color of the theme, just outside the element.
    Edge,
}

impl HoverLook {
    fn on(self, element: Rect) -> Rect {
        let colors = get_theme_or_default().read().colors.clone();
        match self {
            Self::Button => element.background(colors.surface_secondary),
            Self::Background(background) => element.background(background),
            Self::Text(color) => element.color(color),
            Self::Edge => element.border(
                Border::new()
                    .fill(colors.text_primary)
                    .width(1.)
                    .alignment(BorderAlignment::Outer),
            ),
        }
    }
}

/// Returns `color` made lighter, for an element that keeps its own color while it is hovered.
#[must_use]
pub fn lighter(color: impl Into<Color>) -> Color {
    Color::lerp(color.into(), Color::WHITE, LIGHTER)
}

/// An element that changes its look while the pointer is over it.
#[derive(Clone)]
pub struct Hoverable {
    element: Rect,
    look: HoverLook,
    enabled: bool,
    key: DiffKey,
}

impl Hoverable {
    /// Returns `element` with the look of a hovered button while the pointer is over it.
    ///
    /// It takes the place of the pointer over and pointer out handlers of `element`.
    #[must_use]
    pub const fn new(element: Rect) -> Self {
        Self {
            element,
            look: HoverLook::Button,
            enabled: true,
            key: DiffKey::None,
        }
    }

    /// Returns the element with `look` while the pointer is over it.
    #[must_use]
    pub const fn look(mut self, look: HoverLook) -> Self {
        self.look = look;
        self
    }

    /// Returns the element that changes its look only when `enabled` is true.
    #[must_use]
    pub const fn enabled(mut self, enabled: bool) -> Self {
        self.enabled = enabled;
        self
    }
}

impl PartialEq for Hoverable {
    fn eq(&self, _other: &Self) -> bool {
        false
    }
}

impl KeyExt for Hoverable {
    fn key_mut(&mut self) -> &mut DiffKey {
        &mut self.key
    }
}

impl Component for Hoverable {
    fn render(&self) -> impl IntoElement {
        let mut is_hovered = use_state(|| false);
        let look = self.look;
        self.element
            .clone()
            .maybe(self.enabled && is_hovered(), |el| look.on(el))
            .on_pointer_over(move |_| is_hovered.set_if_modified(true))
            .on_pointer_out(move |_| is_hovered.set_if_modified(false))
    }

    fn render_key(&self) -> DiffKey {
        self.key.clone().or(self.default_key())
    }
}
