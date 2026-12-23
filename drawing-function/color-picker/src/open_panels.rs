use freya::prelude::*;

/// The color panels of a window, to tell whether one of them is open.
///
/// The panels find it in the context. Without one, the panels tell nobody.
#[derive(Clone, Copy, PartialEq)]
pub struct OpenColorPanels(State<Vec<State<bool>>>);

impl OpenColorPanels {
    /// Puts a new list of panels into the context of the component and of its children.
    #[must_use]
    pub fn provide() -> Self {
        let panels = use_state(Vec::new);
        use_provide_context(move || Self(panels))
    }

    /// Returns whether a panel is open.
    ///
    /// A component or an effect that calls it runs again when the answer changes.
    pub fn is_any_open(self) -> bool {
        self.0.read().iter().any(|is_open| *is_open.read())
    }

    pub(crate) fn use_for_panel(is_open: State<bool>) {
        let shared = use_try_consume::<Self>();
        use_hook(move || {
            if let Some(Self(mut panels)) = shared {
                panels.write().push(is_open);
            }
        });
        use_drop(move || {
            if let Some(Self(mut panels)) = shared {
                panels.write().retain(|panel| *panel != is_open);
            }
        });
    }
}
