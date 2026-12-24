use freya::prelude::*;

use crate::{
    hover::{HoverLook, Hoverable, lighter},
    mouse_focus::let_go_after_a_mouse_press,
};

const ICON: &[u8] = include_bytes!("../assets/icons/pipette.svg");
const ICON_SIZE: f32 = 16.;

struct Session {
    user: usize,
    on_take: EventHandler<Color>,
}

/// The state of the eyedropper that the panels share: which panel takes a color, and the
/// color under the pointer.
///
/// The panels find it in the context. The owner draws the place where the colors are taken,
/// and tells the eyedropper the color under the pointer and the color that is taken.
#[derive(Clone, Copy, PartialEq)]
pub struct Eyedropper {
    session: State<Option<Session>>,
    hovered: State<Option<Color>>,
}

impl Eyedropper {
    /// Returns a new eyedropper that takes no color.
    pub fn use_new() -> Self {
        Self {
            session: use_state(|| None),
            hovered: use_state(|| None),
        }
    }

    /// Puts the eyedropper into the context of the component and of its children.
    #[must_use]
    pub fn provide(self) -> Self {
        use_provide_context(move || self)
    }

    /// Returns whether a panel is taking a color.
    pub fn is_picking(self) -> bool {
        self.session.read().is_some()
    }

    /// Shows `color` in the swatch of the panel that takes a color. `None` shows its own color.
    pub fn hover(self, color: Option<Color>) {
        let mut hovered = self.hovered;
        hovered.set_if_modified(color);
    }

    /// Gives `color` to the panel that takes a color, and stops taking.
    pub fn take(mut self, color: Color) {
        let session = self.session.write().take();
        self.hovered.set_if_modified(None);
        if let Some(session) = session {
            session.on_take.call(color);
        }
    }
}

#[derive(Clone, Copy)]
pub(crate) struct PanelEyedropper {
    shared: Option<Eyedropper>,
    user: usize,
}

impl PanelEyedropper {
    pub(crate) fn use_for_panel() -> Self {
        Self {
            shared: use_try_consume::<Eyedropper>(),
            user: use_id::<Eyedropper>(),
        }
    }

    fn uses(self, session: &Option<Session>) -> bool {
        session
            .as_ref()
            .is_some_and(|session| session.user == self.user)
    }

    fn state(self) -> Option<bool> {
        self.shared.map(|shared| self.uses(&shared.session.read()))
    }

    fn is_on(self) -> bool {
        self.state() == Some(true)
    }

    pub(crate) fn shown(self, value: Color) -> Color {
        self.shared
            .filter(|_| self.is_on())
            .and_then(|shared| *shared.hovered.read())
            .unwrap_or(value)
    }

    pub(crate) fn toggle(self, on_take: EventHandler<Color>) {
        if let Some(mut shared) = self.shared {
            let is_on = self.uses(&shared.session.peek());
            shared.session.set((!is_on).then_some(Session {
                user: self.user,
                on_take,
            }));
            shared.hovered.set_if_modified(None);
        }
    }

    pub(crate) fn stop(self) {
        let user = self
            .shared
            .filter(|shared| self.uses(&shared.session.peek()));
        if let Some(mut shared) = user {
            shared.session.set(None);
            shared.hovered.set_if_modified(None);
        }
    }
}

pub(crate) fn eyedropper_button(
    dropper: PanelEyedropper,
    (focus, name): (AccessibilityId, String),
    on_press: impl Fn() + 'static,
) -> TooltipContainer {
    let state = dropper.state();
    let is_enabled = state.is_some();
    let is_on = state == Some(true);
    let colors = get_theme_or_default().read().colors.clone();
    let (background, color) = match state {
        None => (colors.surface_tertiary, colors.text_placeholder),
        Some(true) => (colors.active, colors.text_inverse),
        Some(false) => (colors.surface_tertiary, colors.text_primary),
    };
    let look = if is_on {
        HoverLook::Background(lighter(background))
    } else {
        HoverLook::Button
    };
    TooltipContainer::new(Tooltip::new_text(name.clone())).child(
        Hoverable::button(
            rect()
                .a11y_id(focus)
                .a11y_role(AccessibilityRole::Button)
                .a11y_alt(name)
                .a11y_enabled(is_enabled)
                .a11y_focusable(is_enabled)
                .a11y_builder(move |node| node.set_toggled(is_on.into()))
                .padding(4.)
                .corner_radius(4.)
                .background(background)
                .border(
                    Border::new()
                        .fill(if focus.is_focused() {
                            colors.border_focus
                        } else {
                            colors.border
                        })
                        .width(1.)
                        .alignment(BorderAlignment::Inner),
                )
                .maybe(is_enabled, |el| {
                    el.on_press(move |event: Event<PressEventData>| {
                        let_go_after_a_mouse_press(&event);
                        on_press();
                    })
                })
                .child(
                    SvgViewer::new(ICON)
                        .width(Size::px(ICON_SIZE))
                        .height(Size::px(ICON_SIZE))
                        .color(color),
                ),
        )
        .look(look)
        .enabled(is_enabled),
    )
}
