//! The dispatcher of sss-zine.
//!
//! This crate hands the events of the screen to the model (`sss-zine-core`).
//! It hands the effects that the model returns to the file access (`sss-zine-infra`), and
//! the answers back to the model.
//! It keeps no state.

use std::collections::VecDeque;

use sss_zine_core::{Event, Model, SelectedEvent, SelectedObject, SelectedText, TextSelectedEvent};
use sss_zine_infra::Infra;

/// The way of every event to the model, and of every effect to the file access.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Dispatcher {
    infra: Infra,
}

impl Dispatcher {
    /// Returns the dispatcher that hands the effects to `infra`.
    pub fn new(infra: Infra) -> Self {
        Self { infra }
    }

    /// Hands an event to the model, and the effects that the model returns to the file access.
    ///
    /// An answer of the file access goes back to the model as an event.
    /// This goes on until the model returns no effect.
    ///
    /// # Panics
    ///
    /// Panics when an event breaks its contract.
    pub fn dispatch(&self, model: &mut Model, event: Event) {
        let mut events = VecDeque::from([event]);
        while let Some(event) = events.pop_front() {
            let effects = model.handle(event);
            events.extend(
                effects
                    .into_iter()
                    .filter_map(|effect| self.infra.run(effect)),
            );
        }
    }

    /// Hands an event to the selected object.
    ///
    /// # Panics
    ///
    /// Panics when the selected object is not on the sheet.
    /// The model does not let this happen.
    pub fn dispatch_selected(&self, mut selected: SelectedObject<'_>, event: SelectedEvent) {
        selected.handle(event);
    }

    /// Hands an event to the selected text.
    ///
    /// # Panics
    ///
    /// Panics when the selected text is not on the sheet.
    /// The model does not let this happen.
    pub fn dispatch_selected_text(&self, mut text: SelectedText<'_>, event: TextSelectedEvent) {
        text.handle(event);
    }
}
