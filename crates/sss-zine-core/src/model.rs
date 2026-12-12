//! The model: the state of the app and the events that change it.

use std::path::PathBuf;

use crate::{SheetSize, settings};

/// A base sheet.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Sheet {
    size: SheetSize,
}

impl Sheet {
    /// The size of the sheet.
    pub fn size(&self) -> SheetSize {
        self.size
    }
}

/// What the screen tells the model.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Event {
    /// The artist chose the size in the dialog at launch.
    ///
    /// Contract: no sheet exists yet.
    CreateSheet(SheetSize),
}

/// The state of the app.
#[derive(Debug)]
pub struct Model {
    settings_dir: PathBuf,
    last_sheet_size: SheetSize,
    sheet: Option<Sheet>,
}

impl Model {
    /// Starts the model without a sheet. Reads the size of the last sheet from
    /// `settings_dir`.
    pub fn new(settings_dir: impl Into<PathBuf>) -> Self {
        let settings_dir = settings_dir.into();
        let last_sheet_size = settings::load_last_sheet_size(&settings_dir);
        Self {
            settings_dir,
            last_sheet_size,
            sheet: None,
        }
    }

    /// The size of the sheet made at the last launch, or the default size.
    pub fn last_sheet_size(&self) -> SheetSize {
        self.last_sheet_size
    }

    /// The sheet, if it is made.
    pub fn sheet(&self) -> Option<&Sheet> {
        self.sheet.as_ref()
    }

    /// Handles an event from the screen.
    ///
    /// # Panics
    ///
    /// Panics when the event breaks its contract. That is a bug of the screen (ADR 003).
    pub fn handle(&mut self, event: Event) {
        match event {
            Event::CreateSheet(size) => self.create_sheet(size),
        }
    }

    fn create_sheet(&mut self, size: SheetSize) {
        assert!(
            self.sheet.is_none(),
            "contract: CreateSheet must not arrive when a sheet exists"
        );
        self.sheet = Some(Sheet { size });
        self.last_sheet_size = size;
        // Why the error is dropped: the saved size only saves typing at the next launch.
        let _ = settings::save_last_sheet_size(&self.settings_dir, size);
    }
}
