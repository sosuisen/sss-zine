//! The model: the state of the app and the events that change it.

use std::path::PathBuf;

use crate::{ImageObject, ObjectId, SheetSize, image_object::pixel_size, settings};

/// A base sheet.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Sheet {
    size: SheetSize,
    images: Vec<ImageObject>,
}

impl Sheet {
    /// The size of the sheet.
    pub fn size(&self) -> SheetSize {
        self.size
    }

    /// Returns the images on the sheet, from the bottom to the top.
    pub fn images(&self) -> &[ImageObject] {
        &self.images
    }

    fn contains(&self, point: (f32, f32)) -> bool {
        let x_range = 0. ..=self.size.width() as f32;
        let y_range = 0. ..=self.size.height() as f32;
        x_range.contains(&point.0) && y_range.contains(&point.1)
    }

    fn center(&self) -> (f32, f32) {
        (
            self.size.width() as f32 / 2.,
            self.size.height() as f32 / 2.,
        )
    }
}

/// What is selected on the sheet (ADR 003).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Selection {
    /// No object is selected.
    NoSelection,
    /// An image is selected.
    ImageSelected(ObjectId),
}

/// What the screen tells the model.
#[derive(Debug, Clone, PartialEq)]
pub enum Event {
    /// The artist chose the size in the dialog at launch.
    ///
    /// Contract: no sheet exists yet.
    CreateSheet(SheetSize),
    /// The artist dropped files on the window.
    ///
    /// One PNG or JPEG file is added to the sheet as an image, and the image is selected.
    /// Several files, and a file that is not PNG or JPEG, do nothing.
    ///
    /// Contract: a sheet exists.
    DropFiles {
        /// The dropped files.
        paths: Vec<PathBuf>,
        /// The drop point in pixels of the sheet. [`None`] when the sheet is not shown.
        ///
        /// The center of the image comes to this point. A point outside the sheet, and
        /// `None`, put the image at the center of the sheet.
        at: Option<(f32, f32)>,
    },
}

/// The state of the app.
#[derive(Debug)]
pub struct Model {
    settings_dir: PathBuf,
    last_sheet_size: SheetSize,
    sheet: Option<Sheet>,
    selection: Selection,
    next_object_id: u64,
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
            selection: Selection::NoSelection,
            next_object_id: 0,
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

    /// Returns what is selected on the sheet.
    pub fn selection(&self) -> Selection {
        self.selection
    }

    /// Handles an event from the screen.
    ///
    /// # Panics
    ///
    /// Panics when the event breaks its contract. That is a bug of the screen (ADR 003).
    pub fn handle(&mut self, event: Event) {
        match event {
            Event::CreateSheet(size) => self.create_sheet(size),
            Event::DropFiles { paths, at } => self.drop_files(paths, at),
        }
    }

    fn create_sheet(&mut self, size: SheetSize) {
        assert!(
            self.sheet.is_none(),
            "contract: CreateSheet must not arrive when a sheet exists"
        );
        self.sheet = Some(Sheet {
            size,
            images: Vec::new(),
        });
        // Why the error is dropped: the saved size only saves typing at the next launch.
        let _ = settings::save_last_sheet_size(&self.settings_dir, size);
    }

    fn drop_files(&mut self, paths: Vec<PathBuf>, at: Option<(f32, f32)>) {
        let sheet = self
            .sheet
            .as_mut()
            .expect("contract: DropFiles must not arrive before the sheet is made");
        // Only one file at a time is accepted (ADR 003).
        let Ok([path]) = <[PathBuf; 1]>::try_from(paths) else {
            return;
        };
        // Only PNG and JPEG are accepted (ADR 003).
        let Some((width, height)) = pixel_size(&path) else {
            return;
        };

        let center = at
            .filter(|point| sheet.contains(*point))
            .unwrap_or_else(|| sheet.center());
        let id = ObjectId(self.next_object_id);
        self.next_object_id += 1;
        sheet.images.push(ImageObject {
            id,
            path,
            width,
            height,
            x: (center.0 - width as f32 / 2.).round() as i32,
            y: (center.1 - height as f32 / 2.).round() as i32,
        });
        self.selection = Selection::ImageSelected(id);
    }
}
