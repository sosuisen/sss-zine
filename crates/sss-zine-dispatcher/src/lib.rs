//! The dispatcher of sss-zine.
//!
//! This crate hands the events of the screen to the model (`sss-zine-core`).
//! It hands the file effects that the model returns to the file access (`sss-zine-infra`),
//! and the answers back to the model.
//! It gives the screen effects back to the screen.
//! It keeps no state.
//! The state stays in a [`Store`], and only this crate can change what is in it.

use std::{collections::VecDeque, path::PathBuf};

use sss_zine_core::{
    DrawingSelectedEvent, Effect, Event, FileEffect, ImageSelectedEvent, Model, ScreenEffect,
    SelectedEvent, SelectedImage, SelectedObject, SelectedText, TextSelectedEvent,
};
use sss_zine_infra::Infra;

/// The box that keeps the model.
///
/// Everyone can read the model. Only the [`Dispatcher`] can change it.
/// A new store can be made only from the file access, so the screen cannot make one.
#[derive(Debug, Clone)]
pub struct Store {
    model: Model,
}

impl Store {
    /// Returns the store that keeps a new model.
    ///
    /// The model starts from the settings that `infra` reads.
    pub fn new(infra: &Infra) -> Self {
        Self {
            model: Model::new(infra.read_settings().as_deref()),
        }
    }

    /// Returns the model, to read it.
    pub fn model(&self) -> &Model {
        &self.model
    }
}

/// The way of every event to the model, and of every effect to the one that runs it.
#[derive(Debug, Clone)]
pub struct Dispatcher {
    infra: Infra,
    os_language: Option<String>,
    font_families: Option<Vec<String>>,
}

impl Dispatcher {
    /// Returns the dispatcher that hands the effects to `infra`.
    pub fn new(infra: Infra) -> Self {
        Self {
            infra,
            os_language: None,
            font_families: None,
        }
    }

    /// Returns the dispatcher that tells the model the language of the OS at the start, such
    /// as `ja-JP`. Without it, the model starts as if the language of the OS cannot be read.
    #[must_use]
    pub fn with_os_language(self, os_language: Option<String>) -> Self {
        Self {
            os_language,
            ..self
        }
    }

    /// Returns the dispatcher that tells the model the names of the font families of the
    /// machine at the start. Without it, the model tells no font as missing.
    #[must_use]
    pub fn with_font_families(self, font_families: Vec<String>) -> Self {
        Self {
            font_families: Some(font_families),
            ..self
        }
    }

    /// Returns the store of the app that starts: it has the settings and the drawing functions.
    pub fn start(&self) -> Store {
        let mut store = Store::new(&self.infra);
        self.dispatch(
            &mut store,
            Event::Started {
                os_language: self.os_language.clone(),
            },
        );
        if let Some(families) = &self.font_families {
            self.dispatch(&mut store, Event::FontFamiliesFound(families.clone()));
        }
        store
    }

    /// Returns the store of the app that starts like [`Dispatcher::start`], and then opens
    /// `file` the way the open dialog does.
    ///
    /// A file that cannot be opened leaves the store without a sheet, with the failure that
    /// [`Model::open_failure`](sss_zine_core::Model::open_failure) returns.
    /// Without `file`, it is the same as [`Dispatcher::start`].
    pub fn start_with(&self, file: Option<PathBuf>) -> Store {
        let mut store = self.start();
        if let Some(path) = file {
            self.dispatch(&mut store, Event::OpenPathChosen(path));
        }
        store
    }

    /// Hands an event to the model, and returns the screen effects that the model returns.
    ///
    /// The file effects go to the file access.
    /// An answer of the file access goes back to the model as an event.
    /// This goes on until the model returns no file effect.
    /// The caller runs the returned effects, and sends their answers as new events.
    ///
    /// # Panics
    ///
    /// Panics when an event breaks its contract.
    pub fn dispatch(&self, store: &mut Store, event: Event) -> Vec<ScreenEffect> {
        let effects = store.model.handle(event);
        self.run(store, effects)
    }

    /// Hands an event to the selected drawing, and returns the screen effects that the model
    /// returns.
    ///
    /// The effects go on like those of [`Dispatcher::dispatch`].
    /// Without a selected drawing, nothing happens.
    ///
    /// # Panics
    ///
    /// Panics when the event breaks its contract.
    pub fn dispatch_to_drawing(
        &self,
        store: &mut Store,
        event: DrawingSelectedEvent,
    ) -> Vec<ScreenEffect> {
        let Some(mut drawing) = store.model.selected_drawing_mut() else {
            return Vec::new();
        };
        let effects = drawing.handle(event);
        self.run(store, effects)
    }

    fn run(&self, store: &mut Store, effects: Vec<Effect>) -> Vec<ScreenEffect> {
        let mut events = VecDeque::new();
        let mut screen_effects = Vec::new();
        let mut take = |effects: Vec<Effect>, events: &mut VecDeque<Event>| {
            for effect in effects {
                match effect {
                    Effect::File(effect) => events.extend(self.infra.run(effect)),
                    Effect::Screen(effect) => screen_effects.push(effect),
                }
            }
        };
        take(effects, &mut events);
        while let Some(event) = events.pop_front() {
            take(store.model.handle(event), &mut events);
        }
        screen_effects
    }

    /// Returns the way to the selected object, or [`None`] when no object is selected.
    ///
    /// The events that need a selection go through the returned value.
    pub fn selected<'a>(&self, store: &'a mut Store) -> Option<SelectedDispatcher<'a>> {
        store.model.selected_mut().map(SelectedDispatcher)
    }

    /// Returns the way to the selected image, or [`None`] when no image is selected.
    ///
    /// The events that need a selected image go through the returned value.
    pub fn selected_image<'a>(&self, store: &'a mut Store) -> Option<SelectedImageDispatcher<'a>> {
        store
            .model
            .selected_image_mut()
            .map(SelectedImageDispatcher)
    }

    /// Returns the way to the selected text, or [`None`] when no text is selected.
    ///
    /// The events that need a selected text go through the returned value.
    pub fn selected_text<'a>(&'a self, store: &'a mut Store) -> Option<SelectedTextDispatcher<'a>> {
        store
            .model
            .selected_text_mut()
            .map(|text| SelectedTextDispatcher {
                text,
                infra: &self.infra,
            })
    }
}

/// The way of the events to the selected object.
///
/// [`Dispatcher::selected`] hands it out.
#[derive(Debug)]
pub struct SelectedDispatcher<'a>(SelectedObject<'a>);

impl SelectedDispatcher<'_> {
    /// Hands an event to the selected object.
    ///
    /// # Panics
    ///
    /// Panics when the selected object is not on the sheet.
    /// The model does not let this happen.
    pub fn dispatch(&mut self, event: SelectedEvent) {
        self.0.handle(event);
    }
}

/// The way of the events to the selected image.
///
/// [`Dispatcher::selected_image`] hands it out.
#[derive(Debug)]
pub struct SelectedImageDispatcher<'a>(SelectedImage<'a>);

impl SelectedImageDispatcher<'_> {
    /// Hands an event to the selected image.
    ///
    /// # Panics
    ///
    /// Panics when the event breaks its contract.
    pub fn dispatch(&mut self, event: ImageSelectedEvent) {
        self.0.handle(event);
    }
}

/// The way of the events to the selected text.
///
/// [`Dispatcher::selected_text`] hands it out.
#[derive(Debug)]
pub struct SelectedTextDispatcher<'a> {
    text: SelectedText<'a>,
    infra: &'a Infra,
}

impl SelectedTextDispatcher<'_> {
    /// Hands an event to the selected text.
    ///
    /// The selected text returns only the effect that writes the settings, and the file access
    /// runs it. An answer to it, if any, is dropped.
    ///
    /// # Panics
    ///
    /// Panics when the selected text is not on the sheet, or when the selected text returns
    /// another effect. The model does not let these happen.
    pub fn dispatch(&mut self, event: TextSelectedEvent) {
        for effect in self.text.handle(event) {
            match effect {
                Effect::File(effect @ FileEffect::WriteSettings(_)) => {
                    self.infra.run(effect);
                }
                effect => unreachable!(
                    "contract: the selected text returns only WriteSettings, but returned {effect:?}"
                ),
            }
        }
    }
}
