use std::path::PathBuf;

use crate::{BackgroundColor, FontSize, ObjectId, ResizeHandle, SheetSize};

/// What the outside tells the model: what the artist did, and the answers to the effects.
#[derive(Debug, Clone, PartialEq)]
pub enum Event {
    /// The artist chose the size in the dialog at launch.
    SheetSizeChosen(SheetSize),
    /// The artist chose the background color of the sheet.
    ///
    /// The sheet gets the color, and the model remembers it for the next new sheet. The model
    /// returns the effect that writes the settings. Choosing the color that the sheet has
    /// already is not an operation of the artist, so it keeps the failure messages.
    BackgroundColorChosen(BackgroundColor),
    /// The artist changed the size of the sheet that is made.
    ///
    /// The objects keep their places from the top-left corner of the sheet and their sizes,
    /// even when they stick out of the smaller sheet. The selection stays. The model remembers
    /// the size for the next new sheet and returns the effect that writes the settings.
    /// Changing to the size that the sheet has already is not an operation of the artist, so
    /// it keeps the failure messages.
    SheetSizeChanged(SheetSize),
    /// The artist dropped files on the window.
    ///
    /// The model asks for the content of one file with
    /// [`FileEffect::ReadFile`](crate::FileEffect::ReadFile).
    /// Several files do nothing.
    FilesDropped {
        /// The dropped files.
        paths: Vec<PathBuf>,
        /// The drop point in pixels of the sheet. [`None`] when the sheet is not shown.
        at: Option<(f32, f32)>,
    },
    /// The file that [`FileEffect::ReadFile`](crate::FileEffect::ReadFile) named was read.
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
    /// The artist pressed the delete button of an object in the object panel.
    ///
    /// The object leaves the sheet. The other objects keep their stacking order.
    ObjectDeleted(ObjectId),
    /// The artist pressed the save button.
    ///
    /// The model asks where to save the sheet with
    /// [`ScreenEffect::AskSavePath`](crate::ScreenEffect::AskSavePath).
    SavePressed,
    /// The artist chose where to save the sheet, in the dialog of the OS.
    ///
    /// The model makes the content of the file, and asks to write it with
    /// [`FileEffect::WriteSaveFile`](crate::FileEffect::WriteSaveFile).
    /// A path without the extension `.zine` gets it at the end.
    SavePathChosen(PathBuf),
    /// The artist closed the dialog of the OS without a place to save the sheet.
    ///
    /// Nothing changes.
    SaveCancelled,
    /// The file that [`FileEffect::WriteSaveFile`](crate::FileEffect::WriteSaveFile) named
    /// was written, or could not be written.
    ///
    /// The model keeps a failure until the next thing that the artist does.
    /// See [`Model::has_save_failed`](crate::Model::has_save_failed).
    SaveFileWritten {
        /// The file.
        path: PathBuf,
        /// Whether the file was written.
        succeeded: bool,
    },
    /// The artist pressed the open button.
    ///
    /// The model asks which file to open with
    /// [`ScreenEffect::AskOpenPath`](crate::ScreenEffect::AskOpenPath).
    /// This event can arrive before the sheet is made.
    OpenPressed,
    /// The artist chose the save file to open, in the dialog of the OS.
    ///
    /// The model asks for the content of the file with
    /// [`FileEffect::ReadSaveFile`](crate::FileEffect::ReadSaveFile).
    /// This event can arrive before the sheet is made.
    OpenPathChosen(PathBuf),
    /// The artist closed the dialog of the OS without a file to open.
    ///
    /// Nothing changes.
    /// This event can arrive before the sheet is made.
    OpenCancelled,
    /// The file that [`FileEffect::ReadSaveFile`](crate::FileEffect::ReadSaveFile) named was
    /// read, or could not be read.
    ///
    /// The sheet of the file takes the place of the sheet, and no object is selected.
    /// The objects get new identities.
    /// A file that cannot be opened changes nothing but
    /// [`Model::open_failure`](crate::Model::open_failure).
    /// This event can arrive before the sheet is made.
    SaveFileRead {
        /// The file.
        path: PathBuf,
        /// The content of the file. [`None`] when the file could not be read, and when
        /// the file is larger than the limit.
        bytes: Option<Vec<u8>>,
    },
    /// The artist pressed the export button.
    ///
    /// The model asks where to write the PNG file with
    /// [`ScreenEffect::AskExportPath`](crate::ScreenEffect::AskExportPath).
    ExportPressed,
    /// The artist chose where to write the PNG file, in the dialog of the OS.
    ///
    /// The model asks to draw the sheet with
    /// [`ScreenEffect::DrawSheetPng`](crate::ScreenEffect::DrawSheetPng).
    /// A path without the extension `.png` gets it at the end.
    ExportPathChosen(PathBuf),
    /// The artist closed the dialog of the OS without a place to write the PNG file.
    ///
    /// Nothing changes.
    ExportCancelled,
    /// The sheet that [`ScreenEffect::DrawSheetPng`](crate::ScreenEffect::DrawSheetPng) named
    /// was drawn, or could not be drawn.
    ///
    /// The model asks to write the image with
    /// [`FileEffect::WritePngFile`](crate::FileEffect::WritePngFile).
    /// The model keeps a failure until the next thing that the artist does.
    /// See [`Model::has_export_failed`](crate::Model::has_export_failed).
    SheetPngDrawn {
        /// The file that the image is for.
        path: PathBuf,
        /// The PNG image. [`None`] when the sheet could not be drawn.
        bytes: Option<Vec<u8>>,
    },
    /// The file that [`FileEffect::WritePngFile`](crate::FileEffect::WritePngFile) named was
    /// written, or could not be written.
    ///
    /// The model keeps a failure until the next thing that the artist does.
    /// See [`Model::has_export_failed`](crate::Model::has_export_failed).
    PngFileWritten {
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
    /// The artist pressed the deselect button of the object panel.
    ///
    /// Nothing is selected afterwards, and the text being composed is dropped.
    DeselectPressed,
}

/// What the screen tells the selected image.
///
/// These events can be sent only while an image is selected.
#[derive(Debug, Clone, PartialEq)]
pub enum ImageSelectedEvent {
    /// The artist dragged a handle of the image.
    ///
    /// A handle on a side moves the side to the point, in pixels of the sheet.
    /// A handle on a corner keeps `ratio`. It follows the point across or down, the one
    /// that makes the image larger.
    /// The opposite side or corner stays where it is.
    /// The point is rounded to whole pixels, and so are the new width and height.
    /// A side stops at 10 pixels. A corner stops when the shorter side reaches 10 pixels.
    /// If the image was smaller when the drag started, a corner stops at the size in `ratio`.
    Resized {
        /// The handle that the artist dragged.
        handle: ResizeHandle,
        /// The new place of the left or the right side. A handle on the middle of the top
        /// or the bottom side does not use it.
        x: f32,
        /// The new place of the top or the bottom side. A handle on the middle of the left
        /// or the right side does not use it.
        y: f32,
        /// The width and the height whose ratio a handle on a corner keeps.
        ///
        /// The screen sends the size of the image when the drag started.
        /// Neither of them may be 0.
        ratio: (u32, u32),
    },
}

/// What the screen tells the selected text.
///
/// These events can be sent only while a text is selected.
#[derive(Debug, Clone, PartialEq)]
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
    /// The artist dragged a handle of the text.
    ///
    /// The side or the corner under the handle moves to the point, in pixels of the sheet.
    /// The opposite side or corner stays where it is.
    /// The point is rounded to whole pixels.
    /// The width and the height stop at 10 pixels.
    Resized {
        /// The handle that the artist dragged.
        handle: ResizeHandle,
        /// The new place of the left or the right side. A handle on the middle of the top
        /// or the bottom side does not use it.
        x: f32,
        /// The new place of the top or the bottom side. A handle on the middle of the left
        /// or the right side does not use it.
        y: f32,
    },
    /// The artist gave a font size in the font size field.
    ///
    /// The text object gets the font size.
    FontSizeChanged(FontSize),
    /// The artist chose a font in the font menu.
    ///
    /// The text object gets the font family. [`None`] gives it the default font.
    /// The model remembers the font for the next new text object, even when the text object
    /// has it already. Choosing the font the text object has already is not an operation of
    /// the artist, so it keeps the failure messages.
    FontFamilyChanged(Option<String>),
}
