use std::path::PathBuf;

use drawing_function_api::{Argument, FrameSize};

use sss_zine_document::Sheet;

use crate::ExportKind;

/// What the model asks the outside to do.
///
/// The model never touches the outside world. It returns these values from
/// [`Model::handle`](crate::Model::handle) instead.
#[derive(Debug, Clone, PartialEq)]
pub enum Effect {
    /// Something that the file access does.
    File(FileEffect),
    /// Something that the screen does.
    Screen(ScreenEffect),
}

/// What the model asks the screen to do.
#[derive(Debug, Clone, PartialEq)]
pub enum ScreenEffect {
    /// Ask the artist where to save the sheet, with the "save as" dialog of the OS.
    ///
    /// The screen answers with [`Event::SavePathChosen`](crate::Event::SavePathChosen) or
    /// [`Event::SaveCancelled`](crate::Event::SaveCancelled).
    AskSavePath {
        /// The file name that the dialog shows at first.
        ///
        /// It is the name of the open file. When no file is open, it is the name of the
        /// dropped image that made the sheet, with the extension of a save file. On a sheet
        /// that no image made, it is the name of the first image dropped on the sheet or
        /// dropped on the row of the sheet and placed as the background image.
        /// It is [`None`] when none of them gives a name. Then the screen makes the name in the
        /// language of the screen.
        default_name: Option<String>,
    },
    /// Ask the artist which save file to open, with the "open" dialog of the OS.
    ///
    /// The screen answers with [`Event::OpenPathChosen`](crate::Event::OpenPathChosen) or
    /// [`Event::OpenCancelled`](crate::Event::OpenCancelled).
    AskOpenPath,
    /// Ask the artist for the size of a new sheet, with the size dialog.
    ///
    /// With a sheet, the screen answers with
    /// [`Event::NewSheetSizeChosen`](crate::Event::NewSheetSizeChosen).
    /// Without a sheet, it answers with
    /// [`Event::SheetSizeChosen`](crate::Event::SheetSizeChosen).
    /// When the artist cancels the dialog, it answers with nothing.
    AskNewSheetSize,
    /// End the app.
    Exit,
    /// Ask the artist where to write the exported file, with the "save as" dialog of the OS.
    ///
    /// The screen answers with [`Event::ExportPathChosen`](crate::Event::ExportPathChosen),
    /// which carries the same kind, or with
    /// [`Event::ExportCancelled`](crate::Event::ExportCancelled).
    AskExportPath {
        /// The kind of file to write. The dialog offers only this kind.
        kind: ExportKind,
        /// The file name that the dialog shows at first.
        ///
        /// It is the first file name of [`AskSavePath`](Self::AskSavePath), with the
        /// extension of the kind. It is [`None`] when that name is [`None`]. Then the
        /// screen makes the name in the language of the screen.
        default_name: Option<String>,
    },
    /// Ask the artist which image to use as the background image of the sheet, with the
    /// "open" dialog of the OS.
    ///
    /// The screen answers with
    /// [`Event::BackgroundImagePathChosen`](crate::Event::BackgroundImagePathChosen) or
    /// [`Event::BackgroundImageCancelled`](crate::Event::BackgroundImageCancelled).
    AskBackgroundImagePath,
    /// Draw the sheet as one PNG image of the size of the sheet in pixels.
    ///
    /// The image shows the color of the sheet, the background image and the objects in the
    /// stacking order.
    /// The parts of the objects outside the sheet are cut.
    /// The screen answers with [`Event::ExportDrawn`](crate::Event::ExportDrawn).
    DrawSheetPng {
        /// The sheet to draw.
        sheet: Sheet,
        /// The file that the image is for. It goes back to the model as it is.
        path: PathBuf,
    },
    /// Draw the sheet as a PDF of one page.
    ///
    /// The page shows what [`ScreenEffect::DrawSheetPng`] shows.
    /// The screen answers with [`Event::ExportDrawn`](crate::Event::ExportDrawn).
    DrawSheetPdf {
        /// The sheet to draw.
        sheet: Sheet,
        /// The file that the PDF is for. It goes back to the model as it is.
        path: PathBuf,
    },
    /// Draw the thumbnail of the sheet for a save file, as one PNG image.
    ///
    /// The image shows what [`ScreenEffect::DrawSheetPng`] shows, scaled so that the longer side is 256
    /// pixels, with the ratio of the width to the height of the sheet. Each side is at least
    /// 1 pixel.
    /// The screen answers with [`Event::ThumbnailDrawn`](crate::Event::ThumbnailDrawn).
    DrawThumbnail {
        /// The sheet to draw.
        sheet: Sheet,
        /// The save file that the thumbnail is for. It goes back to the model as it is.
        path: PathBuf,
    },
}

/// What the model asks the file access to do.
#[derive(Debug, Clone, PartialEq)]
pub enum FileEffect {
    /// Write the settings file. The value is the whole content of the file.
    ///
    /// A failure is not told to the model.
    WriteSettings(String),
    /// Read the head of a file, and answer with
    /// [`Event::FileHeadRead`](crate::Event::FileHeadRead).
    ///
    /// A file shorter than `size` is read whole.
    ReadFileHead {
        /// The file to read.
        path: PathBuf,
        /// The drop point of the file. It goes back to the model as it is.
        at: Option<(f32, f32)>,
        /// The most bytes to read from the start of the file.
        size: u64,
    },
    /// Read a file, and answer with [`Event::FileRead`](crate::Event::FileRead).
    ReadFile {
        /// The file to read.
        path: PathBuf,
        /// The drop point of the file. It goes back to the model as it is.
        at: Option<(f32, f32)>,
    },
    /// Write the save file of the sheet, and answer with
    /// [`Event::SaveFileWritten`](crate::Event::SaveFileWritten).
    WriteSaveFile {
        /// The file to write.
        path: PathBuf,
        /// The whole content of the file.
        bytes: Vec<u8>,
    },
    /// Write the PNG file or the PDF file of the sheet, and answer with
    /// [`Event::ExportFileWritten`](crate::Event::ExportFileWritten).
    WriteExportFile {
        /// The file to write.
        path: PathBuf,
        /// The whole content of the file.
        bytes: Vec<u8>,
    },
    /// Read the head of the file that the artist dropped as the background image, and answer
    /// with [`Event::BackgroundImageHeadRead`](crate::Event::BackgroundImageHeadRead).
    ///
    /// A file shorter than `size` is read whole.
    ReadBackgroundImageHead {
        /// The file to read.
        path: PathBuf,
        /// The most bytes to read from the start of the file.
        size: u64,
    },
    /// Read the image that the artist chose or dropped as the background image, and answer with
    /// [`Event::BackgroundImageRead`](crate::Event::BackgroundImageRead).
    ReadBackgroundImage {
        /// The file to read.
        path: PathBuf,
    },
    /// Read a save file, and answer with [`Event::SaveFileRead`](crate::Event::SaveFileRead).
    ///
    /// A file larger than `max_size` is not read.
    ReadSaveFile {
        /// The file to read.
        path: PathBuf,
        /// The most bytes that the file may have.
        max_size: u64,
    },
    /// Call `usage` of a plugin, and answer with
    /// [`Event::UsageReturned`](crate::Event::UsageReturned).
    CallUsage {
        /// The place of the plugin, relative to the folder of the drawing functions, with `/`.
        plugin: String,
        /// The plugin version to ask for. [`None`] asks for the current one.
        plugin_version: Option<u32>,
    },
    /// Call `draw` of a plugin, and answer with
    /// [`Event::DrawReturned`](crate::Event::DrawReturned).
    CallDraw {
        /// The place of the plugin, relative to the folder of the drawing functions, with `/`.
        plugin: String,
        /// The plugin version to draw with.
        plugin_version: u32,
        /// The arguments, one for each field, in the order of the fields.
        arguments: Vec<Argument>,
        /// The size of the frame of the drawing. [`None`] when the drawing has no frame yet.
        frame: Option<FrameSize>,
    },
    /// Read the folder of the drawing functions and the metadata of each plugin in it, and
    /// answer with [`Event::DrawingFunctionsRead`](crate::Event::DrawingFunctionsRead).
    ReadDrawingFunctions,
    /// Make the folder of the drawing functions if it is missing, start the file manager of the
    /// OS on it, and answer with
    /// [`Event::DrawingFunctionsFolderOpened`](crate::Event::DrawingFunctionsFolderOpened).
    OpenDrawingFunctionsFolder,
}
