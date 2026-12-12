use std::{cmp::Ordering, path::PathBuf};

use crate::{
    Effect, FileEffect, ImageObject, Object, ObjectId, ScreenEffect, SheetSize, TextObject,
    image_object::{DecodedImage, decode},
    settings, zine_file,
};

/// A base sheet.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Sheet {
    size: SheetSize,
    objects: Vec<Object>,
}

impl Sheet {
    pub(crate) fn new(size: SheetSize, objects: Vec<Object>) -> Self {
        Self { size, objects }
    }

    /// Returns the size of the sheet.
    pub fn size(&self) -> SheetSize {
        self.size
    }

    /// Returns the objects on the sheet, from the bottom to the top.
    pub fn objects(&self) -> &[Object] {
        &self.objects
    }

    /// Returns the side of `to` where `id` lands when it takes the place of `to`.
    ///
    /// [`Event::ObjectReordered`] moves the object in this way.
    /// It is [`None`] when the two objects are the same, and when one of them is not on
    /// the sheet.
    pub fn drop_side(&self, id: ObjectId, to: ObjectId) -> Option<DropSide> {
        match self.index_of(to)?.cmp(&self.index_of(id)?) {
            Ordering::Greater => Some(DropSide::Above),
            Ordering::Less => Some(DropSide::Below),
            Ordering::Equal => None,
        }
    }

    fn contains(&self, point: (f32, f32)) -> bool {
        let x_range = 0. ..=self.size.width() as f32;
        let y_range = 0. ..=self.size.height() as f32;
        x_range.contains(&point.0) && y_range.contains(&point.1)
    }

    fn index_of(&self, id: ObjectId) -> Option<usize> {
        self.objects.iter().position(|object| object.id() == id)
    }

    fn center(&self) -> (f32, f32) {
        (
            self.size.width() as f32 / 2.,
            self.size.height() as f32 / 2.,
        )
    }
}

/// The side of an object in the stacking order where a moved object lands.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum DropSide {
    /// The moved object lands right above the object.
    Above,
    /// The moved object lands right below the object.
    Below,
}

/// What is selected on the sheet (ADR 003).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Selection {
    /// No object is selected.
    NoSelection,
    /// An image is selected.
    ImageSelected(ObjectId),
    /// A text is selected.
    TextSelected(ObjectId),
}

/// What the outside tells the model: what the artist did, and the answers to the effects.
#[derive(Debug, Clone, PartialEq)]
pub enum Event {
    /// The artist chose the size in the dialog at launch.
    SheetSizeChosen(SheetSize),
    /// The artist dropped files on the window.
    ///
    /// The model asks for the content of one file with [`FileEffect::ReadFile`].
    /// Several files do nothing.
    FilesDropped {
        /// The dropped files.
        paths: Vec<PathBuf>,
        /// The drop point in pixels of the sheet. [`None`] when the sheet is not shown.
        at: Option<(f32, f32)>,
    },
    /// The file that [`FileEffect::ReadFile`] named was read.
    ///
    /// A PNG or JPEG file is added to the sheet as an image, and the image is selected.
    /// A file that is not PNG or JPEG, and a file that could not be read, do nothing.
    FileRead {
        /// The file.
        path: PathBuf,
        /// The drop point in pixels of the sheet. [`None`] when the sheet is not shown.
        ///
        /// The center of the image comes to this point. A point outside the sheet, and
        /// `None`, put the image at the center of the sheet.
        at: Option<(f32, f32)>,
        /// The content of the file. [`None`] when the file could not be read.
        bytes: Option<Vec<u8>>,
    },
    /// The artist pressed the button that adds a text, in the object panel.
    ///
    /// A text without characters is added at the center of the sheet, on top of the other
    /// objects.
    /// The text is selected.
    AddTextPressed,
    /// The artist clicked an object in the object panel.
    ///
    /// The object is selected. A click on the selected object does nothing.
    ObjectClicked(ObjectId),
    /// The artist dragged an object in the object panel and dropped it on an object.
    ///
    /// The dragged object takes the place of the object under the drop in the stacking
    /// order.
    /// The objects between the two places move by one place.
    /// The selection does not change.
    /// The artist can drop the object on itself. Nothing changes then.
    ObjectReordered {
        /// The object that the artist dragged.
        id: ObjectId,
        /// The object under the drop. The dragged object takes its place.
        to: ObjectId,
    },
    /// The artist pressed the save button.
    ///
    /// The model asks where to save the sheet with [`ScreenEffect::AskSavePath`].
    SavePressed,
    /// The artist chose where to save the sheet, in the dialog of the OS.
    ///
    /// The model makes the content of the file, and asks to write it with
    /// [`FileEffect::WriteSaveFile`].
    /// A path without the extension `.zine` gets it at the end.
    SavePathChosen(PathBuf),
    /// The artist closed the dialog of the OS without a place to save the sheet.
    ///
    /// Nothing changes.
    SaveCancelled,
    /// The file that [`FileEffect::WriteSaveFile`] named was written, or could not be
    /// written.
    ///
    /// The model keeps a failure until the next thing that the artist does.
    /// See [`Model::has_save_failed`].
    SaveFileWritten {
        /// The file.
        path: PathBuf,
        /// Whether the file was written.
        succeeded: bool,
    },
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
#[derive(Debug, Clone)]
pub struct Model {
    last_sheet_size: SheetSize,
    sheet: Option<Sheet>,
    selection: Selection,
    view_size: Option<(f32, f32)>,
    next_object_id: u64,
    composition: String,
    has_save_failed: bool,
}

const SHEET_MARGIN: f32 = 16.;
const DEFAULT_SAVE_NAME: &str = "無題.zine";
const NEW_TEXT_FONT_SIZE: u32 = 32;
const NEW_TEXT_WIDTH: u32 = 400;
const NEW_TEXT_HEIGHT: u32 = 100;

impl Model {
    /// Starts the model without a sheet.
    ///
    /// `settings` is the content of the settings file, or [`None`] when there is no file.
    /// The size of the last sheet comes from it. Settings that cannot be understood give
    /// the default size.
    pub fn new(settings: Option<&str>) -> Self {
        let last_sheet_size = settings
            .and_then(settings::last_sheet_size)
            .unwrap_or_default();
        Self {
            last_sheet_size,
            sheet: None,
            selection: Selection::NoSelection,
            view_size: None,
            next_object_id: 0,
            composition: String::new(),
            has_save_failed: false,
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

    /// Returns the selected object, or [`None`] when no object is selected.
    pub fn selected_object(&self) -> Option<&Object> {
        match self.selection {
            Selection::NoSelection => None,
            Selection::ImageSelected(id) | Selection::TextSelected(id) => self
                .sheet
                .as_ref()?
                .objects
                .iter()
                .find(|object| object.id() == id),
        }
    }

    /// Returns the selected object, or [`None`] when no object is selected.
    ///
    /// The events that need a selection go through the returned value.
    pub fn selected_mut(&mut self) -> Option<SelectedObject<'_>> {
        match self.selection {
            Selection::NoSelection => None,
            Selection::ImageSelected(id) | Selection::TextSelected(id) => {
                Some(SelectedObject { model: self, id })
            }
        }
    }

    /// Returns the selected text, or [`None`] when no text is selected.
    ///
    /// The events that need a selected text go through the returned value.
    pub fn selected_text_mut(&mut self) -> Option<SelectedText<'_>> {
        match self.selection {
            Selection::NoSelection | Selection::ImageSelected(_) => None,
            Selection::TextSelected(id) => Some(SelectedText { model: self, id }),
        }
    }

    /// Returns the characters that the input method is composing for the selected text.
    ///
    /// They are not in the text yet. It is empty while nothing is composed.
    pub fn composition(&self) -> &str {
        &self.composition
    }

    /// Returns whether the last save of the sheet failed.
    ///
    /// It is true from a failed write of the save file until the next thing that the
    /// artist does.
    pub fn has_save_failed(&self) -> bool {
        self.has_save_failed
    }

    /// Handles an event, and returns what the outside must do next.
    ///
    /// # Panics
    ///
    /// Panics when the event breaks its contract.
    pub fn handle(&mut self, event: Event) -> Vec<Effect> {
        match event {
            Event::SheetSizeChosen(size) => return self.create_sheet(size),
            Event::FilesDropped { paths, at } => return self.drop_files(paths, at),
            Event::FileRead { path, at, bytes } => self.add_image(path, at, bytes),
            Event::AddTextPressed => self.add_text(),
            Event::ObjectClicked(id) => self.click_object(id),
            Event::ObjectReordered { id, to } => self.reorder_object(id, to),
            Event::SavePressed => return self.ask_save_path(),
            Event::SavePathChosen(path) => return self.save_to(path),
            Event::SaveCancelled => self.cancel_save(),
            Event::SaveFileWritten { succeeded, .. } => self.save_file_written(succeeded),
            Event::ViewResized { width, height } => self.view_resized(width, height),
        }
        Vec::new()
    }

    fn artist_acted(&mut self) {
        self.has_save_failed = false;
    }

    fn cancel_save(&self) {
        assert!(
            self.sheet.is_some(),
            "contract: SaveCancelled must not arrive before the sheet is made"
        );
    }

    fn save_file_written(&mut self, succeeded: bool) {
        assert!(
            self.sheet.is_some(),
            "contract: SaveFileWritten must not arrive before the sheet is made"
        );
        self.has_save_failed = !succeeded;
    }

    fn ask_save_path(&mut self) -> Vec<Effect> {
        assert!(
            self.sheet.is_some(),
            "contract: SavePressed must not arrive before the sheet is made"
        );
        self.artist_acted();
        vec![Effect::Screen(ScreenEffect::AskSavePath {
            default_name: DEFAULT_SAVE_NAME.to_owned(),
        })]
    }

    fn create_sheet(&mut self, size: SheetSize) -> Vec<Effect> {
        assert!(
            self.sheet.is_none(),
            "contract: SheetSizeChosen must not arrive when a sheet exists"
        );
        self.sheet = Some(Sheet {
            size,
            objects: Vec::new(),
        });
        vec![Effect::File(FileEffect::WriteSettings(
            settings::settings_of(size),
        ))]
    }

    fn drop_files(&mut self, paths: Vec<PathBuf>, at: Option<(f32, f32)>) -> Vec<Effect> {
        assert!(
            self.sheet.is_some(),
            "contract: FilesDropped must not arrive before the sheet is made"
        );
        match <[PathBuf; 1]>::try_from(paths) {
            Ok([path]) => {
                self.artist_acted();
                vec![Effect::File(FileEffect::ReadFile { path, at })]
            }
            Err(_) => Vec::new(),
        }
    }

    fn save_to(&mut self, path: PathBuf) -> Vec<Effect> {
        let sheet = self
            .sheet
            .as_ref()
            .expect("contract: SavePathChosen must not arrive before the sheet is made");
        vec![Effect::File(FileEffect::WriteSaveFile {
            path: zine_file::with_zine_extension(path),
            bytes: zine_file::write_zine(sheet),
        })]
    }

    fn add_image(&mut self, path: PathBuf, at: Option<(f32, f32)>, bytes: Option<Vec<u8>>) {
        let sheet = self
            .sheet
            .as_mut()
            .expect("contract: FileRead must not arrive before the sheet is made");
        let Some(DecodedImage {
            width,
            height,
            pixels,
        }) = bytes.as_deref().and_then(decode)
        else {
            return;
        };

        let center = at
            .filter(|point| sheet.contains(*point))
            .unwrap_or_else(|| sheet.center());
        let id = ObjectId(self.next_object_id);
        self.next_object_id += 1;
        sheet.objects.push(Object::Image(ImageObject {
            id,
            path,
            width,
            height,
            x: (center.0 - width as f32 / 2.).round() as i32,
            y: (center.1 - height as f32 / 2.).round() as i32,
            pixels,
        }));
        self.select(Selection::ImageSelected(id));
    }

    fn add_text(&mut self) {
        let sheet = self
            .sheet
            .as_mut()
            .expect("contract: AddTextPressed must not arrive before the sheet is made");
        let center = sheet.center();
        let id = ObjectId(self.next_object_id);
        self.next_object_id += 1;
        sheet.objects.push(Object::Text(TextObject {
            id,
            text: String::new(),
            font_size: NEW_TEXT_FONT_SIZE,
            width: NEW_TEXT_WIDTH,
            height: NEW_TEXT_HEIGHT,
            x: (center.0 - NEW_TEXT_WIDTH as f32 / 2.).round() as i32,
            y: (center.1 - NEW_TEXT_HEIGHT as f32 / 2.).round() as i32,
        }));
        self.select(Selection::TextSelected(id));
        self.artist_acted();
    }

    fn select(&mut self, selection: Selection) {
        if self.selection != selection {
            self.composition.clear();
        }
        self.selection = selection;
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
        let object = sheet
            .objects
            .iter()
            .find(|object| object.id() == id)
            .expect("contract: ObjectClicked must name an object on the sheet");
        let selection = match object {
            Object::Image(_) => Selection::ImageSelected(id),
            Object::Text(_) => Selection::TextSelected(id),
        };
        if self.selection != selection {
            self.artist_acted();
        }
        self.select(selection);
    }

    fn reorder_object(&mut self, id: ObjectId, to: ObjectId) {
        let sheet = self
            .sheet
            .as_mut()
            .expect("contract: ObjectReordered must not arrive before the sheet is made");
        let from = sheet
            .index_of(id)
            .expect("contract: ObjectReordered must name an object on the sheet");
        let to = sheet
            .index_of(to)
            .expect("contract: ObjectReordered must name a place on the sheet");
        let object = sheet.objects.remove(from);
        sheet.objects.insert(to, object);
        if from != to {
            self.artist_acted();
        }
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
                self.object_mut()
                    .move_to(x.round() as i32, y.round() as i32);
                self.model.artist_acted();
            }
        }
    }

    fn object_mut(&mut self) -> &mut Object {
        let id = self.id;
        self.model
            .sheet
            .as_mut()
            .and_then(|sheet| sheet.objects.iter_mut().find(|object| object.id() == id))
            .expect("contract: the selected object is on the sheet")
    }
}

/// What the screen tells the selected text.
///
/// These events can be sent only while a text is selected.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum TextSelectedEvent {
    /// The artist typed characters, or the input method committed them.
    ///
    /// The characters are added to the end of the text.
    CharactersTyped(String),
    /// The artist pressed the Backspace key.
    ///
    /// The last character of the text is removed. An empty text does not change.
    BackspacePressed,
    /// The artist pressed the Enter key.
    ///
    /// A line break is added to the end of the text.
    EnterPressed,
    /// The input method changed the characters that it is composing.
    ///
    /// The model keeps them apart from the text. An empty string ends the composition.
    CompositionChanged(String),
}

/// The selected text, open to the events that need a selected text.
///
/// [`Model::selected_text_mut`] hands it out.
#[derive(Debug)]
pub struct SelectedText<'a> {
    model: &'a mut Model,
    id: ObjectId,
}

impl SelectedText<'_> {
    /// Handles an event from the screen.
    ///
    /// # Panics
    ///
    /// Panics when the selected text is not on the sheet.
    /// The model does not let this happen.
    pub fn handle(&mut self, event: TextSelectedEvent) {
        match event {
            TextSelectedEvent::CharactersTyped(characters) => {
                self.text_mut().text.push_str(&characters);
                self.model.artist_acted();
            }
            TextSelectedEvent::BackspacePressed => {
                if self.text_mut().text.pop().is_some() {
                    self.model.artist_acted();
                }
            }
            TextSelectedEvent::EnterPressed => {
                self.text_mut().text.push('\n');
                self.model.artist_acted();
            }
            TextSelectedEvent::CompositionChanged(characters) => {
                self.model.composition = characters;
                self.model.artist_acted();
            }
        }
    }

    fn text_mut(&mut self) -> &mut TextObject {
        let id = self.id;
        self.model
            .sheet
            .as_mut()
            .and_then(|sheet| {
                sheet.objects.iter_mut().find_map(|object| match object {
                    Object::Text(text) if text.id == id => Some(text),
                    _ => None,
                })
            })
            .expect("contract: the selected text is on the sheet")
    }
}
