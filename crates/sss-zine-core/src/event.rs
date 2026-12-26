use std::path::PathBuf;

use drawing_function_api::{UsageInfo, Value};

use crate::{
    BackgroundImageChoice, DialogPosition, DrawFailure, Drawing, DrawingFunction, ExportKind,
    FloatingDialog, Language, Leave, ResizeHandle, UsageFailure, WindowSize, Zoom,
};
use sss_zine_document::{
    BlendMode, FontSize, LetterSpacing, LineHeight, ObjectId, Opacity, RgbColor, Rotation,
    ShadowBlur, ShadowOffset, SheetSize, TextAlign,
};

/// What the outside tells the model: what the artist did, and the answers to the effects.
///
/// After the model returned [`FileEffect::CallUsage`](crate::FileEffect::CallUsage) or
/// [`FileEffect::CallDraw`](crate::FileEffect::CallDraw), no other event arrives before
/// [`Event::UsageReturned`] or [`Event::DrawReturned`].
#[derive(Debug, Clone, PartialEq)]
pub enum Event {
    /// The app started.
    ///
    /// The model asks for the drawing functions with
    /// [`FileEffect::ReadDrawingFunctions`](crate::FileEffect::ReadDrawingFunctions).
    /// It is sent once at the start, before the sheet is made.
    ///
    /// `os_language` is the language of the OS, such as `ja-JP`, or [`None`] when it cannot be
    /// read.
    Started {
        /// The language of the OS.
        os_language: Option<String>,
    },
    /// The folder that
    /// [`FileEffect::ReadDrawingFunctions`](crate::FileEffect::ReadDrawingFunctions) named was
    /// read.
    ///
    /// The model keeps the plugins until the app ends. It calls only these plugins.
    /// See [`Model::drawing_functions`](crate::Model::drawing_functions).
    DrawingFunctionsRead(Vec<DrawingFunction>),
    /// The names of the font families that the machine has were found.
    ///
    /// The model keeps them until the app ends. A save file that is opened after this has
    /// its fonts checked against them; see [`Model::missing_fonts`](crate::Model::missing_fonts).
    /// Without this event, no font is told as missing.
    FontFamiliesFound(Vec<String>),
    /// The artist closed the notice of the fonts that the machine does not have.
    ///
    /// The model forgets the names; see [`Model::missing_fonts`](crate::Model::missing_fonts).
    /// The text objects keep the names of their fonts.
    MissingFontsClosed,
    /// The artist chose the size and the background color in the dialog at launch.
    ///
    /// The model remembers both for the next new sheet, and returns the effect that writes the
    /// settings. [`Event::UndoPressed`] cannot go back before the new sheet.
    /// This event must not arrive when a sheet exists.
    SheetSizeChosen {
        /// The size of the new sheet.
        size: SheetSize,
        /// The background color of the new sheet.
        background: RgbColor,
    },
    /// The artist chose the size of a new sheet, in the dialog that the file menu shows over the
    /// sheet.
    ///
    /// The new sheet takes the place of the sheet. It has no objects, no background image and no
    /// open save file, and it has unsaved changes. The selection, the image that waits for its
    /// placement and the save file that is being written are dropped. A question for a background
    /// image stays, and its answer goes to the new sheet. The model remembers the size
    /// and the background color for the next new sheet and returns the effect that writes the
    /// settings. [`Event::UndoPressed`] cannot go back to the sheet before.
    /// This event must not arrive before the sheet is made.
    NewSheetSizeChosen {
        /// The size of the new sheet.
        size: SheetSize,
        /// The background color of the new sheet.
        background: RgbColor,
    },
    /// The artist chose the background color of the sheet.
    ///
    /// The sheet gets the color, and the model remembers it for the next new sheet. The model
    /// returns the effect that writes the settings. Choosing the color that the sheet has
    /// already is not an operation of the artist, so it keeps the failure messages.
    BackgroundColorChosen(RgbColor),
    /// The artist pressed the button that selects the background image, in the settings of
    /// the sheet.
    ///
    /// The model asks which image to use with
    /// [`ScreenEffect::AskBackgroundImagePath`](crate::ScreenEffect::AskBackgroundImagePath).
    /// The screen sends it only while the model is not asking for an image and no image waits
    /// for the choice of its placement.
    BackgroundImagePressed,
    /// The artist chose the image for the background, in the dialog of the OS.
    ///
    /// The model asks for the content of the file with
    /// [`FileEffect::ReadBackgroundImage`](crate::FileEffect::ReadBackgroundImage).
    BackgroundImagePathChosen(PathBuf),
    /// The artist dropped files on the row of the sheet, in the object panel.
    ///
    /// The model asks for the head of one file with
    /// [`FileEffect::ReadBackgroundImageHead`](crate::FileEffect::ReadBackgroundImageHead), and
    /// waits for it. See
    /// [`Model::is_asking_background_image`](crate::Model::is_asking_background_image).
    /// Several files do nothing.
    /// The screen sends it only while the model is not asking for an image and no image waits
    /// for the choice of its placement.
    BackgroundImageDropped(Vec<PathBuf>),
    /// The artist closed the dialog of the OS without an image for the background.
    ///
    /// Nothing changes.
    BackgroundImageCancelled,
    /// The head of the file that
    /// [`FileEffect::ReadBackgroundImageHead`](crate::FileEffect::ReadBackgroundImageHead)
    /// named was read, or could not be read.
    ///
    /// When the head shows a PNG, JPEG, BMP, GIF or WebP file, the model asks for the whole file with
    /// [`FileEffect::ReadBackgroundImage`](crate::FileEffect::ReadBackgroundImage).
    /// Otherwise, the model stops asking for an image, and nothing else changes.
    BackgroundImageHeadRead {
        /// The file.
        path: PathBuf,
        /// The head of the file. [`None`] when the file could not be read.
        bytes: Option<Vec<u8>>,
    },
    /// The file that
    /// [`FileEffect::ReadBackgroundImage`](crate::FileEffect::ReadBackgroundImage) named was
    /// read, or could not be read.
    ///
    /// The model stops asking for an image in every case. See
    /// [`Model::is_asking_background_image`](crate::Model::is_asking_background_image).
    /// A PNG, JPEG, BMP, GIF or WebP file waits for the choice of its placement. See
    /// [`Model::pending_background_image`](crate::Model::pending_background_image).
    /// A file that is not PNG, JPEG, BMP, GIF or WebP, and a file that could not be read, change nothing else
    /// but [`Model::has_background_image_failed`](crate::Model::has_background_image_failed).
    /// Such a file of [`Event::BackgroundImageDropped`] does not change that either.
    /// A PNG, JPEG, BMP, GIF or WebP file of [`Event::BackgroundImageDropped`] counts as an action of the
    /// artist, so the failures that the model keeps end.
    BackgroundImageRead {
        /// The file.
        path: PathBuf,
        /// The content of the file. [`None`] when the file could not be read.
        bytes: Option<Vec<u8>>,
    },
    /// The artist chose how to place the image that waits for the choice.
    ///
    /// The image becomes the background image of the sheet. It takes the place of the
    /// background image that the sheet had.
    /// [`BackgroundImageChoice::SheetToImage`](crate::BackgroundImageChoice::SheetToImage)
    /// also changes the size of the sheet, and the model remembers the size for the next new
    /// sheet and returns the effect that writes the settings.
    BackgroundImagePlaced(BackgroundImageChoice),
    /// The artist cancelled the choice of the placement.
    ///
    /// The image that waited for the choice is dropped. The background image stays as it was.
    BackgroundImageChoiceCancelled,
    /// The artist pressed the button that takes the background image off.
    ///
    /// The sheet has no background image afterwards.
    BackgroundImageRemoved,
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
    /// The model asks for the head of one file with
    /// [`FileEffect::ReadFileHead`](crate::FileEffect::ReadFileHead).
    /// With a sheet, several files do nothing.
    /// Without a sheet, the first file is used, and the others are ignored.
    /// This event can arrive before the sheet is made.
    FilesDropped {
        /// The dropped files.
        paths: Vec<PathBuf>,
        /// The drop point in pixels of the sheet. [`None`] when the sheet is not shown.
        at: Option<(f32, f32)>,
    },
    /// The head of the file that
    /// [`FileEffect::ReadFileHead`](crate::FileEffect::ReadFileHead) named was read.
    ///
    /// When the head shows a PNG, JPEG, BMP, GIF or WebP file, the model asks for the whole file with
    /// [`FileEffect::ReadFile`](crate::FileEffect::ReadFile). Otherwise, nothing happens.
    FileHeadRead {
        /// The file.
        path: PathBuf,
        /// The drop point in pixels of the sheet, as [`Event::FilesDropped`] had it.
        at: Option<(f32, f32)>,
        /// The head of the file. [`None`] when the file could not be read.
        bytes: Option<Vec<u8>>,
    },
    /// The file that [`FileEffect::ReadFile`](crate::FileEffect::ReadFile) named was read.
    ///
    /// A PNG, JPEG, BMP, GIF or WebP file is added to the sheet as an image, and the image is selected.
    /// Without a sheet, the image becomes the background image of a new white sheet of its pixel
    /// size. The size and the color for the next new sheet stay as they were. An image larger
    /// than a sheet makes no sheet, and
    /// [`Model::is_dropped_image_too_large`](crate::Model::is_dropped_image_too_large) tells it.
    /// A file that is not PNG, JPEG, BMP, GIF or WebP, and a file that could not be read, do nothing.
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
    /// The artist pressed the button that adds a vertical text, in the toolbar.
    ///
    /// A vertical text without characters is added at the center of the sheet, on top of the
    /// other objects.
    /// The text is selected.
    AddVerticalTextPressed,
    /// The artist chose a drawing function in the menu of the button that adds a drawing.
    ///
    /// The model asks for the fields of the current plugin version with
    /// [`FileEffect::CallUsage`](crate::FileEffect::CallUsage).
    DrawingFunctionChosen {
        /// The place of the plugin, relative to the folder of the drawing functions, with `/`.
        plugin: String,
        /// A random number for the seeds without a default value.
        random: u32,
    },
    /// The call that [`FileEffect::CallUsage`](crate::FileEffect::CallUsage) asked for
    /// returned.
    ///
    /// While a drawing is being added, the model asks to draw with the default values of the
    /// fields, with [`FileEffect::CallDraw`](crate::FileEffect::CallDraw).
    /// The result of a call that [`Event::UndoPressed`] or [`Event::RedoPressed`] dropped is
    /// ignored.
    /// This event must arrive only after [`FileEffect::CallUsage`](crate::FileEffect::CallUsage).
    UsageReturned(Result<UsageInfo, UsageFailure>),
    /// The call that [`FileEffect::CallDraw`](crate::FileEffect::CallDraw) asked for returned.
    ///
    /// While a drawing is being added, the first `draw` is called without a frame size. When it
    /// comes back, the model makes the frame from the size of its SVG, and asks to draw again
    /// with that frame size. When the second one comes back, the drawing is added at the center
    /// of the sheet, on top of the other objects, and it is selected. It has the SVG of the
    /// second `draw`, or the SVG of the first one when the second one failed.
    /// The result of a call that [`Event::UndoPressed`] or [`Event::RedoPressed`] dropped is
    /// ignored.
    /// This event must arrive only after [`FileEffect::CallDraw`](crate::FileEffect::CallDraw).
    DrawReturned(Result<Drawing, DrawFailure>),
    /// The artist clicked a drawing in the object panel.
    ///
    /// The drawing is selected. The model asks for the fields of the plugin version of the
    /// drawing with [`FileEffect::CallUsage`](crate::FileEffect::CallUsage). A click on the
    /// selected drawing does nothing.
    DrawingClicked {
        /// The drawing.
        id: ObjectId,
        /// A random number for the seeds without a default value.
        random: u32,
    },
    /// The artist clicked an object in the object panel.
    ///
    /// The object is selected. A click on the selected object does nothing.
    ObjectClicked(ObjectId),
    /// The artist pressed the primary button on the view of the sheet, at a point in pixels
    /// of the sheet. The point may be outside the sheet.
    ///
    /// When the selected object contains the point, nothing changes. Otherwise the top
    /// visible object whose frame (turned by its angle) contains the point is selected, as
    /// [`Event::ObjectClicked`] or [`Event::DrawingClicked`] selects it. When no visible object
    /// contains the point, the selection is cleared. This event must not arrive before the
    /// sheet is made.
    SheetPressed {
        /// The x of the point in pixels of the sheet.
        x: f32,
        /// The y of the point in pixels of the sheet.
        y: f32,
        /// A random number for the seeds without a default value, as in
        /// [`Event::DrawingClicked`].
        random: u32,
    },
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
    /// The artist pressed the delete key while no field took it.
    ///
    /// The selected object leaves the sheet, as at [`Event::ObjectDeleted`].
    /// Without a selection, nothing happens. Nothing happens either while the caret of the
    /// selected text shows, because the key then deletes characters; see
    /// [`Model::shows_text_caret`](crate::Model::shows_text_caret).
    DeletePressed,
    /// The artist pressed the eye button of an object in the object panel.
    ///
    /// The object is shown or hidden. A hidden object is not drawn on the sheet, in the
    /// exported PNG, in the exported PDF or in the thumbnail, and a press on the sheet does not select it. The
    /// selection does not change.
    VisibilityChanged {
        /// The object.
        id: ObjectId,
        /// Whether the object is shown.
        visible: bool,
    },
    /// The artist pressed the duplicate button of the object panel.
    ///
    /// A copy of the selected object goes one above it in the stacking order, moved right and
    /// down by 16 pixels of the sheet, and is selected. The copy of a drawing is selected as
    /// [`Event::DrawingClicked`] selects a drawing, so the model may ask for its fields.
    /// Without a selection, nothing happens.
    DuplicatePressed {
        /// A random number for the seeds without a default value.
        random: u32,
    },
    /// The artist pressed the save button.
    ///
    /// With an open save file, the model asks to draw the thumbnail of the sheet for it with
    /// [`ScreenEffect::DrawThumbnail`](crate::ScreenEffect::DrawThumbnail). Without one, it asks
    /// where to save the sheet with
    /// [`ScreenEffect::AskSavePath`](crate::ScreenEffect::AskSavePath).
    /// This event must not arrive without unsaved changes; see
    /// [`Model::has_unsaved_changes`](crate::Model::has_unsaved_changes).
    SavePressed,
    /// The artist pressed the item of the file menu that saves the sheet as another file.
    ///
    /// The model asks where to save the sheet with
    /// [`ScreenEffect::AskSavePath`](crate::ScreenEffect::AskSavePath), even without unsaved
    /// changes. The name of the open save file is the default name. The file that is written
    /// becomes the open save file.
    /// This event must not arrive before the sheet is made.
    SaveAsPressed,
    /// The artist chose where to save the sheet, in the dialog of the OS.
    ///
    /// The model asks to draw the thumbnail of the sheet for the file with
    /// [`ScreenEffect::DrawThumbnail`](crate::ScreenEffect::DrawThumbnail).
    /// A path without the extension `.zine` gets it at the end.
    SavePathChosen(PathBuf),
    /// The artist closed the dialog of the OS without a place to save the sheet.
    ///
    /// Nothing changes.
    SaveCancelled,
    /// The thumbnail that [`ScreenEffect::DrawThumbnail`](crate::ScreenEffect::DrawThumbnail)
    /// named was drawn, or could not be drawn.
    ///
    /// The model makes the content of the save file, with the thumbnail turned into a JPEG of
    /// quality 85 as `thumbnail.jpg` at its root, and asks to write it with
    /// [`FileEffect::WriteSaveFile`](crate::FileEffect::WriteSaveFile).
    /// Without a thumbnail, or with one that is not a PNG image, the save file has no
    /// `thumbnail.jpg`.
    /// The model handles only the thumbnail for the file that it asked to save last.
    /// This event must not arrive before the sheet is made.
    ThumbnailDrawn {
        /// The save file that the thumbnail is for.
        path: PathBuf,
        /// The PNG image. [`None`] when the thumbnail could not be drawn.
        png: Option<Vec<u8>>,
    },
    /// The file that [`FileEffect::WriteSaveFile`](crate::FileEffect::WriteSaveFile) named
    /// was written, or could not be written.
    ///
    /// The model handles only the result for the file that it asked to write last.
    /// A written file becomes the open save file. A failure is kept until the next thing
    /// that the artist does; see [`Model::has_save_failed`](crate::Model::has_save_failed).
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
    /// The artist chose the save file to open, in the dialog of the OS, or gave it to the app
    /// when it started.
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
    /// The artist asked to leave the sheet: to open a save file, to make a new sheet, or to
    /// quit the app. The close button of the window asks to quit.
    ///
    /// Without unsaved changes, the model returns the effect of the action at once. With
    /// them, it remembers the action and asks the artist; see
    /// [`Model::confirming_leave`](crate::Model::confirming_leave).
    /// It does nothing while the model already asks, or waits for the sheet to be saved.
    /// This event can arrive before the sheet is made.
    LeaveRequested(Leave),
    /// The artist pressed the save button of the question about unsaved changes.
    ///
    /// The model saves the sheet, and goes on with the remembered action only when the sheet
    /// is saved. It does nothing when it does not ask.
    LeaveSavePressed,
    /// The artist pressed the button of the question about unsaved changes that leaves
    /// without saving.
    ///
    /// The model goes on with the remembered action. It does nothing when it does not ask.
    LeaveDiscardPressed,
    /// The artist cancelled the question about unsaved changes.
    ///
    /// The model drops the remembered action. It does nothing when it does not ask.
    LeaveCancelPressed,
    /// The artist chose a kind of file in the export menu.
    ///
    /// The model asks where to write the file of that kind with
    /// [`ScreenEffect::AskExportPath`](crate::ScreenEffect::AskExportPath).
    ExportPressed(ExportKind),
    /// The artist chose where to write the exported file, in the dialog of the OS.
    ///
    /// For [`ExportKind::Png`], the model asks to draw the sheet with
    /// [`ScreenEffect::DrawSheetPng`](crate::ScreenEffect::DrawSheetPng).
    /// For [`ExportKind::Pdf`], it asks with
    /// [`ScreenEffect::DrawSheetPdf`](crate::ScreenEffect::DrawSheetPdf).
    /// A path without the extension of the kind, in small or capital letters, gets it at
    /// the end.
    ExportPathChosen {
        /// The kind that [`ScreenEffect::AskExportPath`](crate::ScreenEffect::AskExportPath)
        /// named.
        kind: ExportKind,
        /// The chosen place.
        path: PathBuf,
    },
    /// The artist closed the dialog of the OS without a place to write the exported file.
    ///
    /// Nothing changes.
    ExportCancelled,
    /// The sheet that [`ScreenEffect::DrawSheetPng`](crate::ScreenEffect::DrawSheetPng) or
    /// [`ScreenEffect::DrawSheetPdf`](crate::ScreenEffect::DrawSheetPdf) named was drawn, or
    /// could not be drawn.
    ///
    /// The model asks to write the bytes with
    /// [`FileEffect::WriteExportFile`](crate::FileEffect::WriteExportFile).
    /// The model keeps a failure until the next thing that the artist does.
    /// See [`Model::has_export_failed`](crate::Model::has_export_failed).
    ExportDrawn {
        /// The file that the bytes are for.
        path: PathBuf,
        /// The PNG image or the PDF. [`None`] when the sheet could not be drawn.
        bytes: Option<Vec<u8>>,
    },
    /// The file that [`FileEffect::WriteExportFile`](crate::FileEffect::WriteExportFile) named was
    /// written, or could not be written.
    ///
    /// The model keeps a failure until the next thing that the artist does.
    /// See [`Model::has_export_failed`](crate::Model::has_export_failed).
    ExportFileWritten {
        /// The file.
        path: PathBuf,
        /// Whether the file was written.
        succeeded: bool,
    },
    /// The artist chose whether the size of an image or a drawing object keeps its ratio.
    ///
    /// See [`Model::keeps_ratio`](crate::Model::keeps_ratio).
    /// The choice goes to the settings file. It can be sent with or without a sheet.
    /// It does not change the sheet.
    KeepsRatioChosen(bool),
    /// The artist chose whether the app shows the start screen at the launch.
    ///
    /// See [`Model::shows_start_screen`](crate::Model::shows_start_screen).
    /// The choice goes to the settings file. It can be sent with or without a sheet.
    /// It does not change the screen that is shown now.
    ShowsStartScreenChosen(bool),
    /// The artist chose the language of the text on the screen.
    ///
    /// The choice goes to the settings file. It can be sent with or without a sheet.
    /// It does not change the sheet.
    LanguageChosen(Language),
    /// The window of the app took a new size.
    ///
    /// The size goes to the settings file, and the next launch opens the window with it.
    /// It can be sent with or without a sheet. It does not change the sheet.
    WindowResized(WindowSize),
    /// The artist pressed an arrow key on the sheet screen.
    ///
    /// The selected object moves by 1 pixel of the sheet toward the arrow, or by 5 pixels
    /// with Shift. Nothing moves when no object is selected, and while the caret of the
    /// selected text shows. See [`Model::shows_text_caret`](crate::Model::shows_text_caret).
    ArrowPressed {
        /// The arrow key that was pressed.
        arrow: Arrow,
        /// Whether Shift was held.
        with_shift: bool,
    },
    /// The artist released an arrow key on the sheet screen.
    ///
    /// The moves by [`Event::ArrowPressed`] up to here are one step of undo, and the next press
    /// starts another step. The steps of the other changes stay as they are.
    ArrowReleased,
    /// The artist moved a floating dialog by its title bar and released it.
    ///
    /// The place goes to the settings file, and the next launch shows the dialog there.
    /// It does not change the sheet.
    DialogMoved {
        /// The dialog that was moved.
        dialog: FloatingDialog,
        /// The place where the dialog was released.
        position: DialogPosition,
    },
    /// The artist picked a color in the color panel, and the panel was closed.
    ///
    /// The color goes to the newest place of the color history. A color that the history
    /// already has moves there. The history keeps at most 16 colors, and the oldest color
    /// leaves it. The history goes to the settings file.
    /// It can be sent with or without a sheet. It does not change the sheet.
    /// See [`Model::color_history`](crate::Model::color_history).
    ColorUsed(RgbColor),
    /// The artist pressed the button that opens the folder of the drawing functions, in the
    /// dialog of the app settings.
    ///
    /// It can be sent with or without a sheet. It does not change the sheet.
    DrawingFunctionsFolderPressed,
    /// The folder of the drawing functions was opened, or could not be opened, for
    /// [`FileEffect::OpenDrawingFunctionsFolder`](crate::FileEffect::OpenDrawingFunctionsFolder).
    ///
    /// See [`Model::has_drawing_functions_folder_failed`](crate::Model::has_drawing_functions_folder_failed).
    DrawingFunctionsFolderOpened {
        /// Whether the folder was opened.
        succeeded: bool,
    },
    /// The area where the screen shows the sheet got a size.
    ///
    /// The scale of the sheet follows the size, unless the artist chose a scale.
    ViewResized {
        /// The width of the area in logical pixels.
        width: f32,
        /// The height of the area in logical pixels.
        height: f32,
    },
    /// The artist changed the scale of the sheet.
    ///
    /// The chosen scale stays when the view is resized, until a new sheet is made, a save file
    /// is opened or the artist zooms by [`Zoom::Fit`].
    Zoomed {
        /// How the scale changes.
        zoom: Zoom,
        /// The point of the view that stays still, in logical pixels from the top left corner of
        /// the view. [`None`] is the center of the view. [`Zoom::Fit`] does not use it.
        anchor: Option<(f32, f32)>,
    },
    /// The artist moved the view over the sheet.
    ///
    /// The sheet moves the other way, but 50 pixels of it stay in the view.
    /// Nothing moves until the artist chooses a scale by [`Event::Zoomed`].
    Scrolled {
        /// How far the view moves to the right, in logical pixels.
        dx: f32,
        /// How far the view moves down, in logical pixels.
        dy: f32,
    },
    /// The artist ended an operation that sends its event many times, such as a drag.
    ///
    /// The same operation on the same object is a new step of the undo history afterwards
    /// (ADR 023). The sheet and the selection stay as they are.
    /// This event can arrive before the sheet is made.
    StepEnded,
    /// The artist asked to undo the last operation on the sheet.
    ///
    /// The sheet, the selection and the caret of the selected text go back to what they were
    /// before that operation (ADR 023). Nothing outside the sheet goes back, such as the
    /// settings and the scale.
    /// The model stops waiting for a call of a drawing function. When the selection that comes
    /// back is a drawing, the model asks for its fields as at [`Event::DrawingClicked`].
    /// When there is nothing to undo, nothing happens; see
    /// [`Model::can_undo`](crate::Model::can_undo).
    /// This event can arrive before the sheet is made.
    UndoPressed {
        /// A random number for the seeds without a default value, as in
        /// [`Event::DrawingClicked`].
        random: u32,
    },
    /// The artist asked to do the last undone operation again.
    ///
    /// The sheet, the selection and the caret of the selected text go back to what they were
    /// at the matching [`Event::UndoPressed`]. The calls of the drawing functions are handled
    /// as at that event too. An operation that changes the sheet after an
    /// undo leaves nothing to redo.
    /// When there is nothing to redo, nothing happens; see
    /// [`Model::can_redo`](crate::Model::can_redo).
    /// This event can arrive before the sheet is made.
    RedoPressed {
        /// A random number for the seeds without a default value, as in
        /// [`Event::DrawingClicked`].
        random: u32,
    },
}

/// An arrow key.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Arrow {
    /// The left arrow key.
    Left,
    /// The right arrow key.
    Right,
    /// The up arrow key.
    Up,
    /// The down arrow key.
    Down,
}

impl Arrow {
    pub(crate) fn direction(self) -> (i64, i64) {
        match self {
            Self::Left => (-1, 0),
            Self::Right => (1, 0),
            Self::Up => (0, -1),
            Self::Down => (0, 1),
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
    /// The top left corner of the object moves toward the point, in pixels of the sheet.
    /// The object moves by whole pixels and keeps the fraction of its place.
    Dragged {
        /// The new left edge of the object.
        x: f32,
        /// The new top edge of the object.
        y: f32,
    },
    /// The artist pressed the deselect button of the object panel.
    ///
    /// Nothing is selected afterwards.
    DeselectPressed,
    /// The artist gave an opacity in the opacity field.
    ///
    /// The selected object gets the opacity.
    OpacityChanged(Opacity),
    /// The artist chose a blend mode in the blend mode menu.
    ///
    /// The selected object gets the blend mode.
    BlendChanged(BlendMode),
    /// The artist gave an angle to the selected object.
    ///
    /// The selected object turns to the angle. Its place and size stay as they are.
    RotationChanged(Rotation),
    /// The artist pressed the toggle that flips the selected object from left to right.
    ///
    /// The picture of the object is mirrored in its frame, or turned back when it was mirrored.
    /// The place, the size and the angle stay as they are.
    FlipHorizontallyPressed,
    /// The artist pressed the toggle that flips the selected object from top to bottom.
    ///
    /// The picture of the object is mirrored in its frame, or turned back when it was mirrored.
    /// The place, the size and the angle stay as they are.
    FlipVerticallyPressed,
    /// The artist typed a width and a height for the selected object.
    ///
    /// The width and the height are rounded to hundredths of a pixel, and they stop at 10
    /// pixels. The top left corner of the frame, turned by the angle of the object, stays where
    /// it is on the sheet. The angle stays as it is.
    /// When the rounded width and height are the same as now, nothing changes.
    SizeChanged {
        /// The width in pixels of the sheet.
        width: f64,
        /// The height in pixels of the sheet.
        height: f64,
    },
    /// The artist dragged the rotation handle of the selected object.
    ///
    /// The angle becomes the direction from the center of the frame to the point, as
    /// [`crate::ObjectGeometry::direction_of`] gives it, less `offset`, rounded to a tenth of a
    /// degree.
    TurnedToward {
        /// Where the pointer is across the sheet.
        x: f32,
        /// Where the pointer is down the sheet.
        y: f32,
        /// The direction of the point pressed at the start of the drag, less the angle that
        /// the object had then, in degrees.
        offset: f64,
        /// Whether the angle is rounded to a multiple of 15 degrees.
        by_15: bool,
    },
}

/// What the screen tells the selected image.
///
/// These events can be sent only while an image is selected.
#[derive(Debug, Clone, PartialEq)]
pub enum ImageSelectedEvent {
    /// The artist dragged a handle of the image.
    ///
    /// Every handle keeps `ratio`.
    /// A handle on a side moves the side to the point, in pixels of the sheet, along the
    /// angle of the image. The other length follows `ratio`. It grows or shrinks by the
    /// same amount on both sides of the center line of the frame.
    /// A handle on a corner follows the point across or down the image, the one that makes
    /// the image larger.
    /// `fixed`, the point opposite to the handle, stays where it is on the sheet.
    /// The new width and height are rounded to hundredths of a pixel first, and then the
    /// place is worked out from `fixed` and rounded to hundredths of a pixel.
    /// A handle stops when the shorter side reaches 10 pixels.
    /// If the image was smaller when the drag started, a handle stops at the size in `ratio`.
    Resized {
        /// The handle that the artist dragged.
        handle: ResizeHandle,
        /// Where the artist dragged the handle across the sheet.
        x: f32,
        /// Where the artist dragged the handle down the sheet.
        y: f32,
        /// The width and the height whose ratio the handle keeps.
        ///
        /// The screen sends the size of the image when the drag started.
        /// Both of them must be 1 or larger.
        ratio: (f64, f64),
        /// The point that stays where it is, as [`crate::ObjectGeometry::fixed_point`] gave it
        /// when the drag started.
        fixed: (f64, f64),
    },
    /// The artist dragged a handle of the image without keeping the ratio.
    ///
    /// The side or the corner under the handle moves to the point, in pixels of the sheet,
    /// along the angle of the image.
    /// `fixed`, the point opposite to the handle, stays where it is on the sheet.
    /// The new width and height are rounded to hundredths of a pixel first, and then the
    /// place is worked out from `fixed` and rounded to hundredths of a pixel.
    /// The width and the height stop at 10 pixels.
    ResizedFreely {
        /// The handle that the artist dragged.
        handle: ResizeHandle,
        /// Where the artist dragged the handle across the sheet.
        x: f32,
        /// Where the artist dragged the handle down the sheet.
        y: f32,
        /// The point that stays where it is, as [`crate::ObjectGeometry::fixed_point`] gave it
        /// when the drag started.
        fixed: (f64, f64),
    },
    /// The artist pressed the button that sets the image back to its original size.
    ///
    /// The width and the height become [`sss_zine_document::ImageObject::pixel_width`] and
    /// [`sss_zine_document::ImageObject::pixel_height`], like
    /// [`crate::SelectedEvent::SizeChanged`] with them.
    /// The top left corner of the frame, turned by the angle of the image, stays where it is on
    /// the sheet. The angle and the flip stay as they are.
    /// When the image already has that size, nothing changes.
    OriginalSizePressed,
}

/// What the screen tells the selected text.
///
/// These events can be sent only while a text is selected.
#[derive(Debug, Clone, PartialEq)]
pub enum TextSelectedEvent {
    /// The artist pressed the inside, the frame or a handle of the text on the sheet.
    ///
    /// The caret shows again when a click in the object panel hid it; see
    /// [`Model::shows_text_caret`](crate::Model::shows_text_caret). Nothing else changes.
    Pressed,
    /// The text of the selected text object changed.
    ///
    /// The event has the whole new text, with the characters that the input method has
    /// committed and without the ones it is still composing. The text of the object becomes
    /// it. The same text as now is not an operation of the artist, so it keeps the failure
    /// messages.
    TextChanged(String),
    /// The artist dragged a handle of the text.
    ///
    /// The frame changes like the frame of an image at [`ImageSelectedEvent::ResizedFreely`].
    Resized {
        /// The handle that the artist dragged.
        handle: ResizeHandle,
        /// Where the artist dragged the handle across the sheet.
        x: f32,
        /// Where the artist dragged the handle down the sheet.
        y: f32,
        /// The point that stays where it is, as [`crate::ObjectGeometry::fixed_point`] gave it
        /// when the drag started.
        fixed: (f64, f64),
    },
    /// The artist gave a font size in the font size field.
    ///
    /// The text object gets the font size. The model remembers it for the next new text
    /// object.
    FontSizeChanged(FontSize),
    /// The artist chose a font in the font menu.
    ///
    /// The text object gets the font family. [`None`] gives it the default font.
    /// The model remembers the font for the next new text object, even when the text object
    /// has it already. Choosing the font the text object has already is not an operation of
    /// the artist, so it keeps the failure messages.
    FontFamilyChanged(Option<String>),
    /// The artist chose a color for the characters.
    ///
    /// The whole text object gets the color.
    ColorChanged(RgbColor),
    /// The artist turned bold on or off.
    ///
    /// The whole text object gets it. The model remembers the choice for the next new text
    /// object, even when the text object has it already. Choosing what the text object has
    /// already is not an operation of the artist, so it keeps the failure messages.
    BoldChanged(bool),
    /// The artist turned italic on or off.
    ///
    /// It is handled like [`TextSelectedEvent::BoldChanged`].
    ItalicChanged(bool),
    /// The artist chose how the lines sit.
    ///
    /// It is handled like [`TextSelectedEvent::BoldChanged`].
    AlignChanged(TextAlign),
    /// The artist turned the shadow on or off.
    ///
    /// It is handled like [`TextSelectedEvent::BoldChanged`].
    ShadowChanged(bool),
    /// The artist gave how far the shadow moves to the right.
    ///
    /// It is handled like [`TextSelectedEvent::BoldChanged`].
    ShadowXChanged(ShadowOffset),
    /// The artist gave how far the shadow moves down.
    ///
    /// It is handled like [`TextSelectedEvent::BoldChanged`].
    ShadowYChanged(ShadowOffset),
    /// The artist gave how much the shadow is blurred.
    ///
    /// It is handled like [`TextSelectedEvent::BoldChanged`].
    ShadowBlurChanged(ShadowBlur),
    /// The artist chose the color of the shadow.
    ///
    /// It is handled like [`TextSelectedEvent::BoldChanged`].
    ShadowColorChanged(RgbColor),
    /// The artist gave a letter spacing.
    ///
    /// It is handled like [`TextSelectedEvent::BoldChanged`].
    LetterSpacingChanged(LetterSpacing),
    /// The artist gave a line height.
    ///
    /// It is handled like [`TextSelectedEvent::BoldChanged`].
    LineHeightChanged(LineHeight),
    /// The artist pressed the button that resets the format.
    ///
    /// The whole text object gets the color, bold, italic, the alignment, the letter spacing,
    /// the line height and the shadow of a text object of the first launch. The font and the
    /// font size stay. The model remembers these values for the next new text object. A text
    /// object that has them already is not an operation of the artist, so it keeps the
    /// failure messages.
    FormatReset,
}

/// What the screen tells the selected drawing.
///
/// These events can be sent only while a drawing is selected.
#[derive(Debug, Clone, PartialEq)]
pub enum DrawingSelectedEvent {
    /// The artist changed the value of an input in the drawing options panel.
    ///
    /// The random button of a seed sends it too, with the random number as the value.
    /// The model asks to draw with all the values of the inputs, with
    /// [`FileEffect::CallDraw`](crate::FileEffect::CallDraw).
    /// It can be sent only while the panel shows the inputs, and the value must fit the field.
    ValueChanged {
        /// The name of the field.
        name: String,
        /// The new value.
        value: Value,
    },
    /// The artist dragged a handle of the drawing.
    ///
    /// The frame changes like the frame of an image at [`ImageSelectedEvent::Resized`].
    /// The SVG stays the same, and no drawing function is called.
    /// It can be sent whatever the drawing options panel shows.
    Resized {
        /// The handle that the artist dragged.
        handle: ResizeHandle,
        /// Where the artist dragged the handle across the sheet.
        x: f32,
        /// Where the artist dragged the handle down the sheet.
        y: f32,
        /// The width and the height whose ratio the handle keeps.
        ///
        /// The screen sends the size of the frame when the drag started.
        /// Both of them must be 1 or larger.
        ratio: (f64, f64),
        /// The point that stays where it is, as [`crate::ObjectGeometry::fixed_point`] gave it
        /// when the drag started.
        fixed: (f64, f64),
    },
    /// The artist dragged a handle of the drawing without keeping the ratio.
    ///
    /// The frame changes like the frame of an image at [`ImageSelectedEvent::ResizedFreely`].
    /// The SVG stays the same, and no drawing function is called.
    /// It can be sent whatever the drawing options panel shows.
    ResizedFreely {
        /// The handle that the artist dragged.
        handle: ResizeHandle,
        /// Where the artist dragged the handle across the sheet.
        x: f32,
        /// Where the artist dragged the handle down the sheet.
        y: f32,
        /// The point that stays where it is, as [`crate::ObjectGeometry::fixed_point`] gave it
        /// when the drag started.
        fixed: (f64, f64),
    },
    /// The artist released the handle that [`DrawingSelectedEvent::Resized`] or
    /// [`DrawingSelectedEvent::ResizedFreely`] moved.
    ///
    /// When the size of the frame is not `from` and the drawing options panel shows the inputs,
    /// the model asks to draw with the arguments of the drawing and the size of its frame, with
    /// [`FileEffect::CallDraw`](crate::FileEffect::CallDraw). A frame larger than 16384 is passed
    /// shrunk with its ratio until the longer side is 16384.
    /// It can be sent whatever the drawing options panel shows.
    ResizeEnded {
        /// The width and the height of the frame when the drag started.
        from: (f64, f64),
    },
}
