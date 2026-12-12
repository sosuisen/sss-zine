use std::path::PathBuf;

use crate::{
    ImageObject, ObjectId, SheetSize,
    image_object::{DecodedImage, decode},
    settings,
};

/// A base sheet.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Sheet {
    size: SheetSize,
    images: Vec<ImageObject>,
}

impl Sheet {
    /// Returns the size of the sheet.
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
    SheetSizeChosen(SheetSize),
    /// The artist dropped files on the window.
    ///
    /// One PNG or JPEG file is added to the sheet as an image, and the image is selected.
    /// Several files, and a file that is not PNG or JPEG, do nothing.
    FilesDropped {
        /// The dropped files.
        paths: Vec<PathBuf>,
        /// The drop point in pixels of the sheet. [`None`] when the sheet is not shown.
        ///
        /// The center of the image comes to this point. A point outside the sheet, and
        /// `None`, put the image at the center of the sheet.
        at: Option<(f32, f32)>,
    },
    /// The artist clicked an object in the object panel.
    ///
    /// The object is selected. A click on the selected object does nothing.
    ObjectClicked(ObjectId),
    /// The area where the screen shows the sheet got a size.
    ///
    /// The scale of the sheet follows the size.
    ViewResized {
        /// The width of the area in logical pixels.
        width: f32,
        /// The height of the area in logical pixels.
        height: f32,
    },
}

/// The state of the app.
#[derive(Debug)]
pub struct Model {
    settings_dir: PathBuf,
    last_sheet_size: SheetSize,
    sheet: Option<Sheet>,
    selection: Selection,
    view_size: Option<(f32, f32)>,
    next_object_id: u64,
}

const SHEET_MARGIN: f32 = 16.;

impl Model {
    /// Starts the model without a sheet.
    ///
    /// Reads the size of the last sheet from `settings_dir`.
    pub fn new(settings_dir: impl Into<PathBuf>) -> Self {
        let settings_dir = settings_dir.into();
        let last_sheet_size = settings::load_last_sheet_size(&settings_dir);
        Self {
            settings_dir,
            last_sheet_size,
            sheet: None,
            selection: Selection::NoSelection,
            view_size: None,
            next_object_id: 0,
        }
    }

    /// Returns the size of the sheet made at the last launch, or the default size.
    pub fn last_sheet_size(&self) -> SheetSize {
        self.last_sheet_size
    }

    /// Returns the sheet, if it is made.
    pub fn sheet(&self) -> Option<&Sheet> {
        self.sheet.as_ref()
    }

    /// Returns what is selected on the sheet.
    pub fn selection(&self) -> Selection {
        self.selection
    }

    /// Returns the size of the area where the screen shows the sheet, in logical pixels.
    ///
    /// It is [`None`] until the screen tells the size.
    pub fn view_size(&self) -> Option<(f32, f32)> {
        self.view_size
    }

    /// Returns the scale at which the sheet is shown.
    ///
    /// The whole sheet fits the view, with a margin of 16 pixels on each side.
    /// The scale is 1 at most, and 0 when the view has no room.
    /// It is [`None`] until the sheet is made and the screen tells the size of the view.
    pub fn scale(&self) -> Option<f32> {
        let size = self.sheet.as_ref()?.size;
        let (width, height) = self.view_size?;
        Some(size.fit_scale(width - 2. * SHEET_MARGIN, height - 2. * SHEET_MARGIN))
    }

    /// Turns a point on the screen into a point on the sheet, in pixels of the sheet.
    ///
    /// `view` and `sheet_origin` are in logical pixels.
    /// `sheet_origin` is the top left corner of the sheet on the screen.
    /// Returns [`None`] when the scale is unknown or 0: the sheet is not shown then.
    pub fn sheet_point(&self, view: (f32, f32), sheet_origin: (f32, f32)) -> Option<(f32, f32)> {
        let scale = self.scale().filter(|scale| *scale > 0.)?;
        Some((
            (view.0 - sheet_origin.0) / scale,
            (view.1 - sheet_origin.1) / scale,
        ))
    }

    /// Returns the selected image, or [`None`] when no image is selected.
    pub fn selected_image(&self) -> Option<&ImageObject> {
        match self.selection {
            Selection::NoSelection => None,
            Selection::ImageSelected(id) => self
                .sheet
                .as_ref()?
                .images
                .iter()
                .find(|image| image.id == id),
        }
    }

    /// Returns the selected object, or [`None`] when no object is selected.
    ///
    /// The events that need a selection go through the returned value.
    pub fn selected_mut(&mut self) -> Option<SelectedObject<'_>> {
        match self.selection {
            Selection::NoSelection => None,
            Selection::ImageSelected(id) => Some(SelectedObject { model: self, id }),
        }
    }

    /// Handles an event from the screen.
    ///
    /// # Panics
    ///
    /// Panics when the event breaks its contract.
    pub fn handle(&mut self, event: Event) {
        match event {
            Event::SheetSizeChosen(size) => self.create_sheet(size),
            Event::FilesDropped { paths, at } => self.drop_files(paths, at),
            Event::ObjectClicked(id) => self.click_object(id),
            Event::ViewResized { width, height } => self.view_resized(width, height),
        }
    }

    fn create_sheet(&mut self, size: SheetSize) {
        assert!(
            self.sheet.is_none(),
            "contract: SheetSizeChosen must not arrive when a sheet exists"
        );
        self.sheet = Some(Sheet {
            size,
            images: Vec::new(),
        });
        let _ = settings::save_last_sheet_size(&self.settings_dir, size);
    }

    fn drop_files(&mut self, paths: Vec<PathBuf>, at: Option<(f32, f32)>) {
        let sheet = self
            .sheet
            .as_mut()
            .expect("contract: FilesDropped must not arrive before the sheet is made");
        let Ok([path]) = <[PathBuf; 1]>::try_from(paths) else {
            return;
        };
        let Some(DecodedImage {
            width,
            height,
            pixels,
        }) = decode(&path)
        else {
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
            pixels,
        });
        self.selection = Selection::ImageSelected(id);
    }

    fn view_resized(&mut self, width: f32, height: f32) {
        assert!(
            self.sheet.is_some(),
            "contract: ViewResized must not arrive before the sheet is made"
        );
        self.view_size = Some((width, height));
    }

    fn click_object(&mut self, id: ObjectId) {
        let sheet = self
            .sheet
            .as_ref()
            .expect("contract: ObjectClicked must not arrive before the sheet is made");
        assert!(
            sheet.images.iter().any(|image| image.id == id),
            "contract: ObjectClicked must name an object on the sheet"
        );
        self.selection = Selection::ImageSelected(id);
    }
}

/// What the screen tells the selected object.
///
/// These events can be sent only while an object is selected.
#[derive(Debug, Clone, PartialEq)]
pub enum SelectedEvent {
    /// The artist dragged the object.
    ///
    /// The top left corner of the object moves to the point, in pixels of the sheet.
    /// The point is rounded to whole pixels.
    Dragged {
        /// The new left edge of the object.
        x: f32,
        /// The new top edge of the object.
        y: f32,
    },
}

/// The selected object, open to the events that need a selection.
///
/// [`Model::selected_mut`] hands it out.
#[derive(Debug)]
pub struct SelectedObject<'a> {
    model: &'a mut Model,
    id: ObjectId,
}

impl SelectedObject<'_> {
    /// Handles an event from the screen.
    ///
    /// # Panics
    ///
    /// Panics when the selected object is not on the sheet.
    /// The model does not let this happen.
    pub fn handle(&mut self, event: SelectedEvent) {
        match event {
            SelectedEvent::Dragged { x, y } => {
                let image = self.image_mut();
                image.x = x.round() as i32;
                image.y = y.round() as i32;
            }
        }
    }

    fn image_mut(&mut self) -> &mut ImageObject {
        let id = self.id;
        self.model
            .sheet
            .as_mut()
            .and_then(|sheet| sheet.images.iter_mut().find(|image| image.id == id))
            .expect("contract: the selected image is on the sheet")
    }
}
