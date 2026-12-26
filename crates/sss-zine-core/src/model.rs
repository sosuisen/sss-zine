mod drawings;
mod history;
mod writing;

use std::path::{Path, PathBuf};

pub use drawings::SelectedDrawing;

use history::{History, Step};
use writing::Writing;

use crate::{
    AddDrawingFailure, Arrow, BackgroundImageChoice, DrawingFunction, DrawingPanel, Effect, Event,
    FileEffect, ImageSelectedEvent, Language, ScreenEffect, SelectedEvent, TextSelectedEvent,
    WindowSize,
    dialog_position::{DialogPosition, DialogPositions, FloatingDialog},
    drawing::PendingCall,
    extension::{PNG_EXTENSION, export_name_of, save_name_of, with_extension},
    object_geometry::{ObjectActions, ObjectGeometry, nearest_rotation},
    resize::ResizeFrame,
    scroll::{ScrollAxis, ScrollBar},
    settings::{self, COLOR_HISTORY_LIMIT, Kept},
    sheet_actions::SheetPlaces,
    zoom::{Zoom, fit_scale, step_above, step_below},
};
use sss_zine_document::{
    BackgroundImage, BackgroundPlacement, DecodedImage, DrawingObject, FontSize, Frame, Hundredths,
    ImageObject, MAX_SAVE_FILE_SIZE, Object, ObjectId, ReadZineError, RgbColor, Sheet, SheetSize,
    TextFormat, TextObject, TextShadow, WritingMode, ZINE_EXTENSION, read_zine_from, write_zine,
};

/// What is selected on the sheet (ADR 003).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Selection {
    /// No object is selected.
    NoSelection,
    /// An image is selected.
    ImageSelected(ObjectId),
    /// A text is selected.
    TextSelected(ObjectId),
    /// A drawing is selected.
    DrawingSelected(ObjectId),
}

/// What the artist does that leaves the sheet.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Leave {
    /// Open a save file, which takes the place of the sheet.
    Open,
    /// Make a new sheet, which takes the place of the sheet.
    New,
    /// Quit the app.
    Quit,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum LeaveStage {
    Asking,
    Saving,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
struct PendingLeave {
    leave: Leave,
    stage: LeaveStage,
}

/// Why the save file that the artist chose was not opened.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum OpenFailure {
    /// A newer version of the app made the file.
    NewerVersion,
    /// The file could not be read, it is larger than the limit, or it is not a save file.
    Unreadable,
}

/// The state of the app.
#[derive(Debug, Clone)]
pub struct Model {
    last_sheet_size: SheetSize,
    last_font_family: Option<String>,
    last_font_size: FontSize,
    last_background: RgbColor,
    last_text_color: RgbColor,
    last_text_format: TextFormat,
    last_text_shadow: TextShadow,
    keeps_ratio: bool,
    color_history: Vec<RgbColor>,
    window_size: Option<WindowSize>,
    dialog_positions: DialogPositions,
    language: Language,
    language_is_kept: bool,
    shows_start_screen: bool,
    sheet: Option<Sheet>,
    selection: Selection,
    is_text_caret_hidden: bool,
    view_size: Option<(f32, f32)>,
    chosen_view: Option<ChosenView>,
    next_object_id: u64,
    has_save_failed: bool,
    file_path: Option<PathBuf>,
    default_save_name: Option<String>,
    saved_sheet: Option<Sheet>,
    pending_save: Option<(PathBuf, Sheet)>,
    pending_leave: Option<PendingLeave>,
    has_export_failed: bool,
    open_failure: Option<OpenFailure>,
    is_dropped_image_too_large: bool,
    font_families: Option<Vec<String>>,
    missing_fonts: Vec<String>,
    awaited_background_image: Option<BackgroundImageSource>,
    pending_background_image: Option<(BackgroundImage, BackgroundImageSource)>,
    has_background_image_failed: bool,
    pending_call: Option<PendingCall>,
    dropped_usages: usize,
    dropped_draws: usize,
    drawing_functions: Vec<DrawingFunction>,
    add_drawing_failure: Option<AddDrawingFailure>,
    drawing_panel: Option<DrawingPanel>,
    has_drawing_functions_folder_failed: bool,
    history: History,
}

#[derive(Debug, Clone, Copy, PartialEq)]
enum BackgroundImageSource {
    Dialog,
    Drop,
}

#[derive(Debug, Clone, Copy, PartialEq)]
struct ChosenView {
    scale: f32,
    position: Option<(f32, f32)>,
}

const APP_NAME: &str = "sss-zine";
const SHEET_MARGIN: f32 = 16.;
const DUPLICATE_OFFSET: Hundredths = Hundredths::from_pixels(16);
const ARROW_STEP: Hundredths = Hundredths::from_pixels(1);
const SHIFT_ARROW_STEP: Hundredths = Hundredths::from_pixels(5);
const VISIBLE_SHEET_EDGE: f32 = 50.;
const NEW_TEXT_WIDTH: u32 = 400;
const NEW_TEXT_HEIGHT: u32 = 100;
const IMAGE_HEAD_SIZE: u64 = 16;
const DEFAULT_TEXT_COLOR: RgbColor = RgbColor::BLACK;

impl Model {
    /// Starts the model without a sheet.
    ///
    /// `settings` is the content of the settings file, or [`None`] when there is no file.
    /// The size of the last sheet and the font chosen last come from it, each on its own.
    /// A size that is missing or cannot be understood gives the default size, and a font that
    /// is missing, is not a name or is an empty name gives the default font. The color of the
    /// last sheet comes from it too; a color that is missing or cannot be understood gives
    /// white.
    pub fn new(settings: Option<&str>) -> Self {
        let settings = settings.map(settings::read_settings).unwrap_or_default();
        Self {
            last_sheet_size: settings.last_sheet_size.unwrap_or_default(),
            last_font_family: settings.last_font_family,
            last_font_size: settings.last_font_size,
            last_background: settings.last_background.unwrap_or(RgbColor::WHITE),
            last_text_color: settings.last_text_color.unwrap_or(DEFAULT_TEXT_COLOR),
            last_text_format: settings.last_text_format,
            last_text_shadow: settings.last_text_shadow,
            keeps_ratio: settings.keeps_ratio,
            color_history: settings.color_history,
            window_size: settings.window_size,
            dialog_positions: settings.dialog_positions,
            language: settings.language.unwrap_or_default(),
            language_is_kept: settings.language.is_some(),
            shows_start_screen: settings.shows_start_screen,
            sheet: None,
            selection: Selection::NoSelection,
            is_text_caret_hidden: false,
            view_size: None,
            chosen_view: None,
            next_object_id: 0,
            has_save_failed: false,
            file_path: None,
            default_save_name: None,
            saved_sheet: None,
            pending_save: None,
            pending_leave: None,
            has_export_failed: false,
            open_failure: None,
            is_dropped_image_too_large: false,
            font_families: None,
            missing_fonts: Vec::new(),
            awaited_background_image: None,
            pending_background_image: None,
            has_background_image_failed: false,
            pending_call: None,
            dropped_usages: 0,
            dropped_draws: 0,
            drawing_functions: Vec::new(),
            add_drawing_failure: None,
            drawing_panel: None,
            has_drawing_functions_folder_failed: false,
            history: History::default(),
        }
    }

    /// Returns the size of the last sheet that was made, at this launch or an earlier one,
    /// or the default size.
    pub fn last_sheet_size(&self) -> SheetSize {
        self.last_sheet_size
    }

    /// Returns the background color chosen last, at this launch or an earlier one, or white.
    ///
    /// A new sheet starts with this color.
    pub fn last_background(&self) -> RgbColor {
        self.last_background
    }

    /// Returns the language of the text on the screen.
    pub fn language(&self) -> Language {
        self.language
    }

    /// Returns whether the app shows the start screen at the launch.
    ///
    /// When it is `false`, the app starts with the main screen without a sheet. It is `true`
    /// until the artist turns it off. See [`Event::ShowsStartScreenChosen`].
    pub fn shows_start_screen(&self) -> bool {
        self.shows_start_screen
    }

    /// Returns whether the size of an image or a drawing object keeps its ratio.
    ///
    /// When it is `true`, a drag of a corner handle or a side handle keeps the ratio while
    /// Shift is not held, and a typed width or height changes the other side by the ratio.
    /// When it is `false`, a drag of a corner handle or a side handle keeps the ratio only
    /// while Shift is held.
    pub fn keeps_ratio(&self) -> bool {
        self.keeps_ratio
    }

    /// Returns the size of the window that the settings file keeps, or [`None`] when it keeps
    /// none.
    ///
    /// It comes from the settings file at the start. See [`Event::WindowResized`].
    pub fn window_size(&self) -> Option<WindowSize> {
        self.window_size
    }

    /// Returns the place of the floating dialog that the settings file keeps, or [`None`] when
    /// it keeps none.
    ///
    /// See [`Event::DialogMoved`].
    pub fn dialog_position(&self, dialog: FloatingDialog) -> Option<DialogPosition> {
        self.dialog_positions.of(dialog)
    }

    /// Returns the colors that the artist used in the color panel, the newest first.
    ///
    /// It has at most 16 colors, and each color once. It comes from the settings file at the
    /// start. See [`Event::ColorUsed`].
    pub fn color_history(&self) -> &[RgbColor] {
        &self.color_history
    }

    /// Returns the plugins that were in the folder of the drawing functions at the start, in
    /// the order that the folder was read.
    ///
    /// It is empty until [`Event::DrawingFunctionsRead`] arrives.
    pub fn drawing_functions(&self) -> &[DrawingFunction] {
        &self.drawing_functions
    }

    /// Returns the plugin that draws `drawing`.
    ///
    /// It is the first of [`drawing_functions`](Self::drawing_functions) whose file name is
    /// the plugin of the drawing. The folders of the plugin do not matter.
    ///
    /// When no plugin has that file name, it is the first plugin whose file name is the
    /// plugin of the drawing after a namespace and a `.`, such as `example.star.wasm` for
    /// `star.wasm`. A drawing that was made before plugins had a namespace finds its plugin
    /// this way. When a file is opened or the plugins are read, such a drawing takes the
    /// file name of the plugin that was found.
    /// Returns [`None`] when no plugin fits.
    pub fn drawing_function_of(&self, drawing: &DrawingObject) -> Option<&DrawingFunction> {
        drawing_function_named(&self.drawing_functions, drawing.plugin())
    }

    /// Returns why the last drawing that the artist chose was not added.
    pub fn add_drawing_failure(&self) -> Option<&AddDrawingFailure> {
        self.add_drawing_failure.as_ref()
    }

    /// Returns what the drawing options panel shows for the selected drawing.
    ///
    /// It is [`None`] while no drawing is selected.
    pub fn drawing_panel(&self) -> Option<&DrawingPanel> {
        self.drawing_panel.as_ref()
    }

    /// Returns the sheet, if it is made.
    pub fn sheet(&self) -> Option<&Sheet> {
        self.sheet.as_ref()
    }

    /// Returns what is selected on the sheet.
    pub fn selection(&self) -> Selection {
        self.selection
    }

    /// Returns whether the caret of the selected text shows.
    ///
    /// While it shows, the keys go to the characters of the text. It does not show when no text
    /// is selected, when the text is hidden, and after a click on the text in the object panel.
    /// [`TextSelectedEvent::Pressed`] shows it again.
    pub fn shows_text_caret(&self) -> bool {
        !self.is_text_caret_hidden
            && self
                .selected_object()
                .is_some_and(|object| object.is_visible() && object.as_text().is_some())
    }

    /// Returns the size of the area where the screen shows the sheet, in logical pixels.
    ///
    /// It is [`None`] until the screen tells the size.
    pub fn view_size(&self) -> Option<(f32, f32)> {
        self.view_size
    }

    /// Returns the scale at which the sheet is shown.
    ///
    /// It is the scale the artist chose by [`Event::Zoomed`].
    /// Until the artist chooses one, the whole sheet fits the view, with a margin of 16 pixels on
    /// each side. That fitted scale is 1 at most, and 0 when the view has no room.
    /// It is [`None`] until the sheet is made and the screen tells the size of the view.
    pub fn scale(&self) -> Option<f32> {
        let size = self.sheet.as_ref()?.size();
        let (width, height) = self.view_size?;
        Some(self.chosen_view.map_or_else(
            || fit_scale(size, width - 2. * SHEET_MARGIN, height - 2. * SHEET_MARGIN),
            |chosen| chosen.scale,
        ))
    }

    /// Returns the top left corner of the sheet in the view, in logical pixels from the top left
    /// corner of the view.
    ///
    /// It is [`None`] until the sheet is made and the screen tells the size of the view.
    pub fn sheet_position(&self) -> Option<(f32, f32)> {
        let (shown_width, shown_height) = self.shown_size()?;
        let (width, height) = self.view_size?;
        let requested = self.chosen_view.and_then(|chosen| chosen.position);
        Some((
            place(width, shown_width, requested.map(|at| at.0)),
            place(height, shown_height, requested.map(|at| at.1)),
        ))
    }

    fn shown_size(&self) -> Option<(f32, f32)> {
        let scale = self.scale()?;
        let size = self.sheet.as_ref()?.size();
        Some((size.width() as f32 * scale, size.height() as f32 * scale))
    }

    /// Returns the scroll bar of the view in the given direction.
    ///
    /// It is [`None`] when the sheet fits the view in that direction with the margin on both
    /// sides, while the scale fits the sheet to the view, and until the sheet is made and the
    /// screen tells the size of the view.
    pub fn scroll_bar(&self, axis: ScrollAxis) -> Option<ScrollBar> {
        self.chosen_view?;
        let (shown_width, shown_height) = self.shown_size()?;
        let (width, height) = self.view_size?;
        let position = self.sheet_position()?;
        let (shown, view_length, at) = match axis {
            ScrollAxis::Horizontal => (shown_width, width, position.0),
            ScrollAxis::Vertical => (shown_height, height, position.1),
        };
        let start = view_length - VISIBLE_SHEET_EDGE;
        can_scroll(view_length, shown).then_some(ScrollBar {
            content_length: shown + 2. * start,
            view_length,
            offset: start - at,
        })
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
            Selection::ImageSelected(id)
            | Selection::TextSelected(id)
            | Selection::DrawingSelected(id) => self
                .sheet
                .as_ref()?
                .objects()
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
            Selection::ImageSelected(id)
            | Selection::TextSelected(id)
            | Selection::DrawingSelected(id) => Some(SelectedObject { model: self, id }),
        }
    }

    /// Returns the selected image, or [`None`] when no image is selected.
    ///
    /// The events that need a selected image go through the returned value.
    pub fn selected_image_mut(&mut self) -> Option<SelectedImage<'_>> {
        match self.selection {
            Selection::NoSelection | Selection::TextSelected(_) | Selection::DrawingSelected(_) => {
                None
            }
            Selection::ImageSelected(id) => Some(SelectedImage { model: self, id }),
        }
    }

    /// Returns the selected text, or [`None`] when no text is selected.
    ///
    /// The events that need a selected text go through the returned value.
    pub fn selected_text_mut(&mut self) -> Option<SelectedText<'_>> {
        match self.selection {
            Selection::NoSelection
            | Selection::ImageSelected(_)
            | Selection::DrawingSelected(_) => None,
            Selection::TextSelected(id) => Some(SelectedText { model: self, id }),
        }
    }

    /// Returns the selected drawing, or [`None`] when no drawing is selected.
    ///
    /// The events that need a selected drawing go through the returned value.
    pub fn selected_drawing_mut(&mut self) -> Option<SelectedDrawing<'_>> {
        match self.selection {
            Selection::DrawingSelected(id) => Some(SelectedDrawing { model: self, id }),
            _ => None,
        }
    }

    /// Returns whether the last save of the sheet failed.
    ///
    /// It is true from a failed write of the save file until the next thing that the
    /// artist does.
    pub fn has_save_failed(&self) -> bool {
        self.has_save_failed
    }

    /// Returns the save file that is open now.
    ///
    /// It is the file that was opened or saved last, and [`None`] before the sheet is first
    /// saved.
    pub fn file_path(&self) -> Option<&Path> {
        self.file_path.as_deref()
    }

    /// Returns the title of the window.
    ///
    /// It is the name of the open file without its folder, and the name of the app, such as
    /// `sample.zine - sss-zine`. While no file is open, it is the name of the app only.
    /// See [`Model::file_path`].
    pub fn window_title(&self) -> String {
        self.open_file_name().map_or_else(
            || APP_NAME.to_owned(),
            |name| format!("{name} - {APP_NAME}"),
        )
    }

    /// Returns whether the sheet has changes that are not in the open save file.
    ///
    /// A new sheet has them, because it has no file yet. It is false before the sheet is made.
    pub fn has_unsaved_changes(&self) -> bool {
        self.sheet.is_some() && self.saved_sheet != self.sheet
    }

    /// Returns the action that waits for the answer to the question about unsaved changes.
    ///
    /// It is [`Some`] from [`Event::LeaveRequested`] with unsaved changes until the artist
    /// answers. The screen shows the question while it is [`Some`].
    pub fn confirming_leave(&self) -> Option<Leave> {
        self.pending_leave
            .filter(|pending| pending.stage == LeaveStage::Asking)
            .map(|pending| pending.leave)
    }

    /// Returns whether the folder of the drawing functions could not be opened, the last time
    /// that the artist asked for it.
    ///
    /// It is true from the failure until the next thing that the artist does, or until the
    /// folder is opened.
    pub fn has_drawing_functions_folder_failed(&self) -> bool {
        self.has_drawing_functions_folder_failed
    }

    /// Returns whether the last export of the sheet failed.
    ///
    /// It is true from a sheet that could not be drawn, or a failed write of the PNG file,
    /// until the next thing that the artist does.
    pub fn has_export_failed(&self) -> bool {
        self.has_export_failed
    }

    /// Returns why the last save file that the artist chose was not opened.
    ///
    /// It is [`Some`] from a save file that could not be opened until the next thing that
    /// the artist does.
    pub fn open_failure(&self) -> Option<OpenFailure> {
        self.open_failure
    }

    /// Returns whether the last image that the artist dropped without a sheet was too large to be
    /// a sheet.
    ///
    /// It is `true` from an image with a side over [`SheetSize::MAX_SIDE`] until the next thing
    /// that the artist does.
    pub fn is_dropped_image_too_large(&self) -> bool {
        self.is_dropped_image_too_large
    }

    /// Returns the names of the font families of the text objects in the last opened save file
    /// that the machine does not have, each once, in the order of the objects.
    ///
    /// The fonts are checked against the names of
    /// [`Event::FontFamiliesFound`](crate::Event::FontFamiliesFound), with no regard to case.
    /// The names stay until [`Event::MissingFontsClosed`](crate::Event::MissingFontsClosed)
    /// arrives, a new sheet is made, or another save file is opened.
    pub fn missing_fonts(&self) -> &[String] {
        &self.missing_fonts
    }

    /// Returns whether the model waits for the artist to choose a background image, or for
    /// its file to be read.
    ///
    /// It is true from [`Event::BackgroundImagePressed`], and from one file of
    /// [`Event::BackgroundImageDropped`], until the file is read or the artist cancels the
    /// dialog. For a dropped file, it also ends when the head of the file is not PNG, JPEG, BMP, GIF or WebP.
    pub fn is_asking_background_image(&self) -> bool {
        self.awaited_background_image.is_some()
    }

    /// Returns the background image that waits for the choice of its placement.
    ///
    /// It is [`Some`] from a file that was read until the artist chooses or cancels, and
    /// until a save file is opened.
    /// The image is not on the sheet yet.
    pub fn pending_background_image(&self) -> Option<&BackgroundImage> {
        self.pending_background_image
            .as_ref()
            .map(|(image, _)| image)
    }

    /// Returns whether the last file chosen for the background image could not be used.
    ///
    /// It is true from a file that could not be read, or is not PNG, JPEG, BMP, GIF or WebP, until the
    /// next thing that the artist does. A file of [`Event::BackgroundImageDropped`] never
    /// makes it true. Such a file makes it false when it is a PNG, JPEG, BMP, GIF or WebP file.
    pub fn has_background_image_failed(&self) -> bool {
        self.has_background_image_failed
    }

    /// Returns whether [`Event::UndoPressed`] changes anything now.
    pub fn can_undo(&self) -> bool {
        self.history.can_undo(self.sheet.as_ref())
    }

    /// Returns whether [`Event::RedoPressed`] changes anything now.
    pub fn can_redo(&self) -> bool {
        self.history.can_redo()
    }

    /// Handles an event, and returns what the outside must do next.
    ///
    /// # Panics
    ///
    /// Panics when the event breaks its contract.
    pub fn handle(&mut self, event: Event) -> Vec<Effect> {
        self.record(self.writing_of(&event), |model| model.apply(event))
    }

    fn apply(&mut self, event: Event) -> Vec<Effect> {
        match event {
            Event::Started { os_language } => return self.start(os_language.as_deref()),
            Event::DrawingFunctionsRead(functions) => self.read_drawing_functions(functions),
            Event::FontFamiliesFound(families) => self.font_families = Some(families),
            Event::MissingFontsClosed => self.missing_fonts.clear(),
            Event::SheetSizeChosen { size, background } => {
                return self.create_sheet(size, background);
            }
            Event::BackgroundColorChosen(color) => return self.choose_background(color),
            Event::SheetSizeChanged(size) => return self.change_sheet_size(size),
            Event::BackgroundImagePressed => return self.ask_background_image(),
            Event::BackgroundImagePathChosen(path) => return self.read_background_image(path),
            Event::BackgroundImageDropped(paths) => return self.drop_background_image(paths),
            Event::BackgroundImageHeadRead { path, bytes } => {
                return self.background_image_head_read(path, bytes.as_deref());
            }
            Event::BackgroundImageCancelled => self.cancel_background_image(),
            Event::BackgroundImageRead { path, bytes } => self.background_image_read(path, bytes),
            Event::BackgroundImagePlaced(choice) => return self.place_background_image(choice),
            Event::BackgroundImageChoiceCancelled => self.cancel_background_image_choice(),
            Event::BackgroundImageRemoved => self.remove_background_image(),
            Event::FilesDropped { paths, at } => return self.drop_files(paths, at),
            Event::FileHeadRead { path, at, bytes } => {
                return file_head_read(path, at, bytes.as_deref());
            }
            Event::FileRead { path, at, bytes } => self.use_dropped_file(path, at, bytes),
            Event::AddTextPressed => self.add_text(WritingMode::HorizontalTb),
            Event::AddVerticalTextPressed => self.add_text(WritingMode::VerticalRl),
            Event::DrawingFunctionChosen { plugin, random } => {
                return self.choose_drawing_function(plugin, random);
            }
            Event::UsageReturned(result) => return self.usage_returned(result),
            Event::DrawReturned(result) => return self.draw_returned(result),
            Event::ObjectClicked(id) => self.click_in_panel(id),
            Event::SheetPressed { x, y, random } => return self.press_sheet((x, y), random),
            Event::DrawingClicked { id, random } => return self.click_drawing(id, random),
            Event::ObjectReordered { id, to } => self.reorder_object(id, to),
            Event::ObjectDeleted(id) => self.delete_object(id),
            Event::DeletePressed => self.delete_selected(),
            Event::ArrowPressed { arrow, with_shift } => self.press_arrow(arrow, with_shift),
            Event::VisibilityChanged { id, visible } => self.change_visibility(id, visible),
            Event::DuplicatePressed { random } => return self.duplicate(random),
            Event::SavePressed => return self.ask_save_path(),
            Event::NewSheetSizeChosen { size, background } => {
                return self.replace_sheet(size, background);
            }
            Event::SaveAsPressed => return self.ask_save_as_path(),
            Event::LanguageChosen(language) => {
                self.language = language;
                return vec![self.settings_effect()];
            }
            Event::KeepsRatioChosen(keeps) => {
                self.keeps_ratio = keeps;
                return vec![self.settings_effect()];
            }
            Event::ShowsStartScreenChosen(shows) => {
                self.shows_start_screen = shows;
                return vec![self.settings_effect()];
            }
            Event::WindowResized(size) => return self.resize_window(size),
            Event::DialogMoved { dialog, position } => {
                return self.move_dialog(dialog, position);
            }
            Event::ColorUsed(color) => return self.use_color(color),
            Event::DrawingFunctionsFolderPressed => {
                self.artist_acted();
                return vec![Effect::File(FileEffect::OpenDrawingFunctionsFolder)];
            }
            Event::DrawingFunctionsFolderOpened { succeeded } => {
                self.has_drawing_functions_folder_failed = !succeeded;
            }
            Event::SavePathChosen(path) => return self.save_to(path),
            Event::SaveCancelled => self.cancel_save(),
            Event::SaveFileWritten { path, succeeded } => {
                return self.save_file_written(path, succeeded);
            }
            Event::OpenPressed => return self.ask_open_path(),
            Event::OpenPathChosen(path) => return read_save_file(path),
            Event::OpenCancelled => {}
            Event::SaveFileRead { path, bytes } => self.open_sheet(path, bytes),
            Event::LeaveRequested(leave) => return self.request_leave(leave),
            Event::LeaveSavePressed => return self.confirm_save(),
            Event::LeaveDiscardPressed => return self.confirm_discard(),
            Event::LeaveCancelPressed => self.confirm_cancel(),
            Event::ExportPressed => return self.ask_export_path(),
            Event::ExportPathChosen(path) => return self.draw_to(path),
            Event::ExportCancelled => self.cancel_export(),
            Event::SheetPngDrawn { path, bytes } => return self.write_png(path, bytes),
            Event::ThumbnailDrawn { path, png } => return self.thumbnail_drawn(&path, png),
            Event::PngFileWritten { succeeded, .. } => self.png_file_written(succeeded),
            Event::ViewResized { width, height } => self.view_resized(width, height),
            Event::Zoomed { zoom, anchor } => self.zoom(zoom, anchor),
            Event::Scrolled { dx, dy } => self.scroll(dx, dy),
            Event::StepEnded => self.history.cut(self.sheet.as_ref()),
            Event::ArrowReleased => self.history.cut_arrow_keys(self.sheet.as_ref()),
            Event::UndoPressed { random } => return self.travel(History::undo, random),
            Event::RedoPressed { random } => return self.travel(History::redo, random),
        }
        Vec::new()
    }

    fn record<T>(&mut self, writing: Writing, write: impl FnOnce(&mut Self) -> T) -> T {
        let selection = self.selection;
        let before = if self.history.needs_step(writing, self.sheet.as_ref()) {
            self.step()
        } else {
            None
        };
        let unwritten = if cfg!(debug_assertions) && writing == Writing::Nothing {
            self.sheet.clone()
        } else {
            None
        };
        let returned = write(self);
        debug_assert!(
            unwritten.is_none() || unwritten == self.sheet,
            "contract: an event classified as not writing must leave the sheet as it is"
        );
        if let Some(before) = before
            && self.sheet.as_ref() != Some(&before.sheet)
        {
            self.history.push(before);
        }
        if writing == Writing::Answer {
            self.history.answered(self.sheet.as_ref());
        }
        if self.selection != selection {
            self.history.cut(self.sheet.as_ref());
        }
        returned
    }

    fn step(&self) -> Option<Step> {
        Some(Step {
            sheet: self.sheet.clone()?,
            selection: self.selection,
            is_text_caret_hidden: self.is_text_caret_hidden,
        })
    }

    fn travel(&mut self, go: fn(&mut History, Step) -> Option<Step>, random: u32) -> Vec<Effect> {
        self.history.cut(self.sheet.as_ref());
        let Some(step) = self.step().and_then(|now| go(&mut self.history, now)) else {
            return Vec::new();
        };
        self.sheet = Some(step.sheet);
        self.select(step.selection);
        self.is_text_caret_hidden = step.is_text_caret_hidden;
        self.drop_pending_call();
        self.artist_acted();
        match step.selection {
            Selection::DrawingSelected(id) => self.make_drawing_panel(id, random),
            Selection::NoSelection | Selection::ImageSelected(_) | Selection::TextSelected(_) => {
                Vec::new()
            }
        }
    }

    fn artist_acted(&mut self) {
        self.has_save_failed = false;
        self.has_export_failed = false;
        self.open_failure = None;
        self.is_dropped_image_too_large = false;
        self.has_background_image_failed = false;
        self.add_drawing_failure = None;
        self.has_drawing_functions_folder_failed = false;
    }

    fn is_choosing_background_image(&self) -> bool {
        self.awaited_background_image.is_some() || self.pending_background_image.is_some()
    }

    fn ask_background_image(&mut self) -> Vec<Effect> {
        assert!(
            self.sheet.is_some(),
            "contract: BackgroundImagePressed must not arrive before the sheet is made"
        );
        assert!(
            !self.is_choosing_background_image(),
            "contract: BackgroundImagePressed must not arrive while an image is being chosen"
        );
        self.artist_acted();
        self.awaited_background_image = Some(BackgroundImageSource::Dialog);
        vec![Effect::Screen(ScreenEffect::AskBackgroundImagePath)]
    }

    fn read_background_image(&self, path: PathBuf) -> Vec<Effect> {
        assert!(
            self.awaited_background_image.is_some(),
            "contract: BackgroundImagePathChosen must arrive after BackgroundImagePressed"
        );
        vec![Effect::File(FileEffect::ReadBackgroundImage { path })]
    }

    fn drop_background_image(&mut self, paths: Vec<PathBuf>) -> Vec<Effect> {
        assert!(
            self.sheet.is_some(),
            "contract: BackgroundImageDropped must not arrive before the sheet is made"
        );
        assert!(
            !self.is_choosing_background_image(),
            "contract: BackgroundImageDropped must not arrive while an image is being chosen"
        );
        let Ok([path]) = <[PathBuf; 1]>::try_from(paths) else {
            return Vec::new();
        };
        self.awaited_background_image = Some(BackgroundImageSource::Drop);
        vec![Effect::File(FileEffect::ReadBackgroundImageHead {
            path,
            size: IMAGE_HEAD_SIZE,
        })]
    }

    fn background_image_head_read(&mut self, path: PathBuf, head: Option<&[u8]>) -> Vec<Effect> {
        assert!(
            self.awaited_background_image.is_some(),
            "contract: BackgroundImageHeadRead must arrive while a background image is awaited"
        );
        if head.is_some_and(DecodedImage::is_head_of_image) {
            vec![Effect::File(FileEffect::ReadBackgroundImage { path })]
        } else {
            self.awaited_background_image = None;
            Vec::new()
        }
    }

    fn cancel_background_image(&mut self) {
        assert!(
            self.awaited_background_image.take().is_some(),
            "contract: BackgroundImageCancelled must arrive after BackgroundImagePressed"
        );
    }

    fn background_image_read(&mut self, path: PathBuf, bytes: Option<Vec<u8>>) {
        let source = self.awaited_background_image.take().expect(
            "contract: BackgroundImageRead must arrive while a background image is awaited",
        );
        self.pending_background_image = bytes
            .as_deref()
            .and_then(DecodedImage::decode)
            .map(|image| (BackgroundImage::new(path, image), source));
        match (source, self.pending_background_image.is_some()) {
            (BackgroundImageSource::Dialog, is_read) => self.has_background_image_failed = !is_read,
            (BackgroundImageSource::Drop, true) => self.artist_acted(),
            (BackgroundImageSource::Drop, false) => {}
        }
    }

    fn place_background_image(&mut self, choice: BackgroundImageChoice) -> Vec<Effect> {
        let (mut image, source) = self
            .pending_background_image
            .take()
            .expect("contract: BackgroundImagePlaced must arrive while an image waits");
        if source == BackgroundImageSource::Drop {
            self.default_save_name
                .get_or_insert_with(|| save_name_of(&image.file_name()));
        }
        let sheet = self
            .sheet
            .as_mut()
            .expect("contract: BackgroundImagePlaced must not arrive before the sheet is made");
        image.set_placement(match choice {
            BackgroundImageChoice::Actual | BackgroundImageChoice::SheetToImage => {
                BackgroundPlacement::Actual
            }
            BackgroundImageChoice::Fit => BackgroundPlacement::Fit,
        });
        let size = (choice == BackgroundImageChoice::SheetToImage).then(|| {
            image.sheet_size().expect(
                "contract: SheetToImage must not be chosen for an image larger than a sheet",
            )
        });
        sheet.set_background_image(Some(image));
        if let Some(size) = size {
            sheet.set_size(size);
            self.last_sheet_size = size;
        }
        self.artist_acted();
        size.map(|_| self.settings_effect()).into_iter().collect()
    }

    fn cancel_background_image_choice(&mut self) {
        assert!(
            self.pending_background_image.take().is_some(),
            "contract: BackgroundImageChoiceCancelled must arrive while an image waits"
        );
    }

    fn remove_background_image(&mut self) {
        let sheet = self
            .sheet
            .as_mut()
            .expect("contract: BackgroundImageRemoved must not arrive before the sheet is made");
        assert!(
            sheet.background_image().is_some(),
            "contract: BackgroundImageRemoved must arrive while the sheet has a background image"
        );
        sheet.set_background_image(None);
        self.artist_acted();
    }

    fn request_leave(&mut self, leave: Leave) -> Vec<Effect> {
        if self.pending_leave.is_some() {
            return Vec::new();
        }
        if self.has_unsaved_changes() {
            self.pending_leave = Some(PendingLeave {
                leave,
                stage: LeaveStage::Asking,
            });
            return Vec::new();
        }
        self.go_ahead(leave)
    }

    fn go_ahead(&mut self, leave: Leave) -> Vec<Effect> {
        match leave {
            Leave::Open => self.ask_open_path(),
            Leave::New => vec![Effect::Screen(ScreenEffect::AskNewSheetSize)],
            Leave::Quit => vec![Effect::Screen(ScreenEffect::Exit)],
        }
    }

    fn take_leave(&mut self, stage: LeaveStage) -> Option<Leave> {
        self.pending_leave
            .take_if(|pending| pending.stage == stage)
            .map(|pending| pending.leave)
    }

    fn confirm_discard(&mut self) -> Vec<Effect> {
        self.take_leave(LeaveStage::Asking)
            .map_or_else(Vec::new, |leave| self.go_ahead(leave))
    }

    fn confirm_cancel(&mut self) {
        self.take_leave(LeaveStage::Asking);
    }

    fn confirm_save(&mut self) -> Vec<Effect> {
        let Some(leave) = self.take_leave(LeaveStage::Asking) else {
            return Vec::new();
        };
        if !self.has_unsaved_changes() {
            return self.go_ahead(leave);
        }
        self.pending_leave = Some(PendingLeave {
            leave,
            stage: LeaveStage::Saving,
        });
        self.artist_acted();
        match self.file_path.clone() {
            Some(path) => self.write_save_file(path),
            None => self.save_path_question(),
        }
    }

    fn ask_open_path(&mut self) -> Vec<Effect> {
        self.artist_acted();
        vec![Effect::Screen(ScreenEffect::AskOpenPath)]
    }

    fn missing_fonts_of(&self, sheet: &Sheet) -> Vec<String> {
        let Some(families) = &self.font_families else {
            return Vec::new();
        };
        let mut missing: Vec<String> = Vec::new();
        for family in sheet
            .objects()
            .iter()
            .filter_map(|object| object.as_text()?.font_family())
        {
            let is_same = |name: &String| name.to_lowercase() == family.to_lowercase();
            if !families.iter().any(is_same) && !missing.iter().any(is_same) {
                missing.push(family.to_owned());
            }
        }
        missing
    }

    fn read_drawing_functions(&mut self, functions: Vec<DrawingFunction>) {
        self.drawing_functions = functions;
        for sheet in self.sheet.iter_mut().chain(&mut self.saved_sheet) {
            name_plugins_as_found(sheet, &self.drawing_functions);
        }
    }

    fn open_sheet(&mut self, path: PathBuf, bytes: Option<Vec<u8>>) {
        let first_id = self.next_object_id;
        let read = bytes
            .ok_or(ReadZineError::Invalid)
            .and_then(|bytes| read_zine_from(&bytes, MAX_SAVE_FILE_SIZE, first_id));
        match read {
            Ok(mut sheet) => {
                name_plugins_as_found(&mut sheet, &self.drawing_functions);
                self.next_object_id += sheet.objects().len() as u64;
                self.missing_fonts = self.missing_fonts_of(&sheet);
                self.file_path = Some(path);
                self.saved_sheet = Some(sheet.clone());
                self.history = History::default();
                self.pending_save = None;
                self.pending_leave = None;
                self.sheet = Some(sheet);
                self.pending_background_image = None;
                self.chosen_view = None;
                self.select(Selection::NoSelection);
                self.artist_acted();
            }
            Err(ReadZineError::NewerVersion) => {
                self.open_failure = Some(OpenFailure::NewerVersion);
            }
            Err(ReadZineError::Invalid | ReadZineError::TooLarge) => {
                self.open_failure = Some(OpenFailure::Unreadable);
            }
        }
    }

    fn cancel_save(&mut self) {
        assert!(
            self.sheet.is_some(),
            "contract: SaveCancelled must not arrive before the sheet is made"
        );
        self.take_leave(LeaveStage::Saving);
    }

    fn save_file_written(&mut self, path: PathBuf, succeeded: bool) -> Vec<Effect> {
        assert!(
            self.sheet.is_some(),
            "contract: SaveFileWritten must not arrive before the sheet is made"
        );
        let Some((_, sheet)) = self.pending_save.take_if(|(pending, _)| *pending == path) else {
            return Vec::new();
        };
        let leave = self.take_leave(LeaveStage::Saving);
        if !succeeded {
            self.has_save_failed = true;
            return Vec::new();
        }
        self.file_path = Some(path);
        self.saved_sheet = Some(sheet);
        leave.map_or_else(Vec::new, |leave| self.go_ahead(leave))
    }

    fn ask_save_path(&mut self) -> Vec<Effect> {
        assert!(
            self.sheet.is_some(),
            "contract: SavePressed must not arrive before the sheet is made"
        );
        assert!(
            self.has_unsaved_changes(),
            "contract: SavePressed must not arrive without unsaved changes"
        );
        self.artist_acted();
        if let Some(path) = self.file_path.clone() {
            return self.write_save_file(path);
        }
        self.save_path_question()
    }

    fn ask_save_as_path(&mut self) -> Vec<Effect> {
        assert!(
            self.sheet.is_some(),
            "contract: SaveAsPressed must not arrive before the sheet is made"
        );
        self.artist_acted();
        self.save_path_question()
    }

    fn open_file_name(&self) -> Option<String> {
        self.file_path()
            .and_then(Path::file_name)
            .map(|name| name.to_string_lossy().into_owned())
    }

    fn save_name(&self) -> Option<String> {
        self.open_file_name()
            .or_else(|| self.default_save_name.clone())
    }

    fn save_path_question(&self) -> Vec<Effect> {
        vec![Effect::Screen(ScreenEffect::AskSavePath {
            default_name: self.save_name(),
        })]
    }

    fn ask_export_path(&mut self) -> Vec<Effect> {
        assert!(
            self.sheet.is_some(),
            "contract: ExportPressed must not arrive before the sheet is made"
        );
        self.artist_acted();
        vec![Effect::Screen(ScreenEffect::AskExportPath {
            default_name: self.save_name().as_deref().map(export_name_of),
        })]
    }

    fn draw_to(&self, path: PathBuf) -> Vec<Effect> {
        let sheet = self
            .sheet
            .clone()
            .expect("contract: ExportPathChosen must not arrive before the sheet is made");
        vec![Effect::Screen(ScreenEffect::DrawSheetPng {
            sheet,
            path: with_extension(path, PNG_EXTENSION),
        })]
    }

    fn write_png(&mut self, path: PathBuf, bytes: Option<Vec<u8>>) -> Vec<Effect> {
        assert!(
            self.sheet.is_some(),
            "contract: SheetPngDrawn must not arrive before the sheet is made"
        );
        match bytes {
            Some(bytes) => vec![Effect::File(FileEffect::WritePngFile { path, bytes })],
            None => {
                self.has_export_failed = true;
                Vec::new()
            }
        }
    }

    fn png_file_written(&mut self, succeeded: bool) {
        assert!(
            self.sheet.is_some(),
            "contract: PngFileWritten must not arrive before the sheet is made"
        );
        self.has_export_failed = !succeeded;
    }

    fn cancel_export(&self) {
        assert!(
            self.sheet.is_some(),
            "contract: ExportCancelled must not arrive before the sheet is made"
        );
    }

    fn create_sheet(&mut self, size: SheetSize, background: RgbColor) -> Vec<Effect> {
        assert!(
            self.sheet.is_none(),
            "contract: SheetSizeChosen must not arrive when a sheet exists"
        );
        self.sheet = Some(Sheet::new(size, Vec::new(), background, None));
        self.last_sheet_size = size;
        self.last_background = background;
        self.artist_acted();
        vec![self.settings_effect()]
    }

    fn replace_sheet(&mut self, size: SheetSize, background: RgbColor) -> Vec<Effect> {
        assert!(
            self.sheet.is_some(),
            "contract: NewSheetSizeChosen must not arrive before the sheet is made"
        );
        self.sheet = None;
        self.file_path = None;
        self.default_save_name = None;
        self.saved_sheet = None;
        self.pending_save = None;
        self.pending_leave = None;
        self.pending_background_image = None;
        self.chosen_view = None;
        self.missing_fonts.clear();
        self.history = History::default();
        self.select(Selection::NoSelection);
        self.create_sheet(size, background)
    }

    fn settings_effect(&self) -> Effect {
        Effect::File(FileEffect::WriteSettings(settings::settings_of(&Kept {
            sheet_size: self.last_sheet_size,
            font_family: self.last_font_family.as_deref(),
            font_size: self.last_font_size,
            background: self.last_background,
            text_color: self.last_text_color,
            text_format: self.last_text_format,
            text_shadow: self.last_text_shadow,
            keeps_ratio: self.keeps_ratio,
            color_history: &self.color_history,
            window_size: self.window_size,
            dialog_positions: self.dialog_positions,
            language: self.language,
            shows_start_screen: self.shows_start_screen,
        })))
    }

    fn start(&mut self, os_language: Option<&str>) -> Vec<Effect> {
        let mut effects = vec![Effect::File(FileEffect::ReadDrawingFunctions)];
        if !self.language_is_kept {
            self.language = Language::of_os(os_language);
            self.language_is_kept = true;
            effects.push(self.settings_effect());
        }
        effects
    }

    fn resize_window(&mut self, size: WindowSize) -> Vec<Effect> {
        if self.window_size == Some(size) {
            return Vec::new();
        }
        self.window_size = Some(size);
        vec![self.settings_effect()]
    }

    fn move_dialog(&mut self, dialog: FloatingDialog, position: DialogPosition) -> Vec<Effect> {
        if self.dialog_positions.of(dialog) == Some(position) {
            return Vec::new();
        }
        self.dialog_positions.set(dialog, position);
        vec![self.settings_effect()]
    }

    fn use_color(&mut self, color: RgbColor) -> Vec<Effect> {
        self.color_history.retain(|kept| *kept != color);
        self.color_history.insert(0, color);
        self.color_history.truncate(COLOR_HISTORY_LIMIT);
        vec![self.settings_effect()]
    }

    fn change_sheet_size(&mut self, size: SheetSize) -> Vec<Effect> {
        let sheet = self
            .sheet
            .as_mut()
            .expect("contract: SheetSizeChanged must not arrive before the sheet is made");
        if sheet.size() != size {
            sheet.set_size(size);
            self.artist_acted();
        }
        self.last_sheet_size = size;
        vec![self.settings_effect()]
    }

    fn choose_background(&mut self, color: RgbColor) -> Vec<Effect> {
        let sheet = self
            .sheet
            .as_mut()
            .expect("contract: BackgroundColorChosen must not arrive before the sheet is made");
        if sheet.background() != color {
            sheet.set_background(color);
            self.artist_acted();
        }
        self.last_background = color;
        vec![self.settings_effect()]
    }

    fn drop_files(&mut self, paths: Vec<PathBuf>, at: Option<(f32, f32)>) -> Vec<Effect> {
        let used = if self.sheet.is_some() {
            <[PathBuf; 1]>::try_from(paths).ok().map(|[path]| path)
        } else {
            paths.into_iter().next()
        };
        used.map(|path| {
            Effect::File(FileEffect::ReadFileHead {
                path,
                at,
                size: IMAGE_HEAD_SIZE,
            })
        })
        .into_iter()
        .collect()
    }

    fn use_dropped_file(&mut self, path: PathBuf, at: Option<(f32, f32)>, bytes: Option<Vec<u8>>) {
        if self.sheet.is_none() && bytes.as_deref().is_some_and(is_larger_than_a_sheet) {
            self.artist_acted();
            self.is_dropped_image_too_large = true;
            return;
        }
        let Some(image) = bytes.as_deref().and_then(DecodedImage::decode) else {
            return;
        };
        if self.sheet.is_some() {
            self.add_image(path, at, image);
        } else {
            self.create_sheet_from(BackgroundImage::new(path, image));
        }
    }

    fn create_sheet_from(&mut self, image: BackgroundImage) {
        let size = image
            .sheet_size()
            .expect("contract: an image larger than a sheet does not come here");
        self.default_save_name = Some(save_name_of(&image.file_name()));
        self.sheet = Some(Sheet::new(size, Vec::new(), RgbColor::WHITE, Some(image)));
        self.artist_acted();
    }

    fn add_image(&mut self, path: PathBuf, at: Option<(f32, f32)>, image: DecodedImage) {
        let sheet = self
            .sheet
            .as_mut()
            .expect("contract: an image is added only after the sheet is made");
        let (width, height) = (image.width(), image.height());

        let center = at
            .filter(|point| sheet.contains(*point))
            .unwrap_or_else(|| sheet.center());
        let (shown_width, shown_height) = shrunk_to_fit(width, height, sheet.size());
        let id = ObjectId::new(self.next_object_id);
        self.next_object_id += 1;
        let frame = Frame::whole(
            (center.0 - shown_width as f32 / 2.).round() as i64,
            (center.1 - shown_height as f32 / 2.).round() as i64,
            i64::from(shown_width),
            i64::from(shown_height),
        );
        let object = ImageObject::new(id, path, frame, image);
        self.default_save_name
            .get_or_insert_with(|| save_name_of(&object.file_name()));
        sheet.objects_mut().push(Object::Image(object));
        self.select(Selection::ImageSelected(id));
        self.artist_acted();
    }

    fn save_to(&mut self, path: PathBuf) -> Vec<Effect> {
        assert!(
            self.sheet.is_some(),
            "contract: SavePathChosen must not arrive before the sheet is made"
        );
        self.write_save_file(with_extension(path, ZINE_EXTENSION))
    }

    fn write_save_file(&mut self, path: PathBuf) -> Vec<Effect> {
        let sheet = self
            .sheet
            .clone()
            .expect("contract: a save file is written only after the sheet is made");
        self.history.cut(Some(&sheet));
        self.pending_save = Some((path.clone(), sheet.clone()));
        vec![Effect::Screen(ScreenEffect::DrawThumbnail { sheet, path })]
    }

    fn thumbnail_drawn(&self, path: &Path, png: Option<Vec<u8>>) -> Vec<Effect> {
        assert!(
            self.sheet.is_some(),
            "contract: ThumbnailDrawn must not arrive before the sheet is made"
        );
        let Some((path, sheet)) = self
            .pending_save
            .as_ref()
            .filter(|(pending, _)| pending == path)
        else {
            return Vec::new();
        };
        let bytes = write_zine(sheet, png.as_deref());
        vec![Effect::File(FileEffect::WriteSaveFile {
            path: path.clone(),
            bytes,
        })]
    }

    fn add_text(&mut self, writing_mode: WritingMode) {
        let sheet = self
            .sheet
            .as_mut()
            .expect("contract: AddTextPressed must not arrive before the sheet is made");
        let center = sheet.center();
        let (width, height) = match writing_mode {
            WritingMode::HorizontalTb => (NEW_TEXT_WIDTH, NEW_TEXT_HEIGHT),
            WritingMode::VerticalRl => (NEW_TEXT_HEIGHT, NEW_TEXT_WIDTH),
        };
        let id = ObjectId::new(self.next_object_id);
        self.next_object_id += 1;
        let frame = Frame::whole(
            (center.0 - width as f32 / 2.).round() as i64,
            (center.1 - height as f32 / 2.).round() as i64,
            i64::from(width),
            i64::from(height),
        );
        let mut text = TextObject::new(id, frame, self.last_font_size.into(), writing_mode);
        text.set_font_family(self.last_font_family.clone());
        text.set_color(self.last_text_color);
        text.set_format(self.last_text_format);
        text.set_shadow(self.last_text_shadow);
        sheet.objects_mut().push(Object::Text(text));
        self.select(Selection::TextSelected(id));
        self.artist_acted();
    }

    fn select(&mut self, selection: Selection) {
        self.selection = selection;
        self.is_text_caret_hidden = false;
        self.drawing_panel = None;
    }

    fn view_resized(&mut self, width: f32, height: f32) {
        assert!(
            self.sheet.is_some(),
            "contract: ViewResized must not arrive before the sheet is made"
        );
        self.view_size = Some((width, height));
    }

    fn zoom(&mut self, zoom: Zoom, anchor: Option<(f32, f32)>) {
        assert!(
            self.sheet.is_some(),
            "contract: Zoomed must not arrive before the sheet is made"
        );
        let (Some(scale), Some(position), Some((width, height))) =
            (self.scale(), self.sheet_position(), self.view_size)
        else {
            return;
        };
        let zoomed = match zoom {
            Zoom::In => step_above(scale),
            Zoom::Out => step_below(scale),
            Zoom::Actual => Some(1.),
            Zoom::Fit => {
                self.chosen_view = None;
                return;
            }
        };
        let Some(zoomed) = zoomed else {
            return;
        };
        let anchor = anchor.unwrap_or((width / 2., height / 2.));
        let ratio = zoomed / scale;
        self.chosen_view = Some(ChosenView {
            scale: zoomed,
            position: (scale > 0.).then_some((
                anchor.0 - (anchor.0 - position.0) * ratio,
                anchor.1 - (anchor.1 - position.1) * ratio,
            )),
        });
    }

    fn scroll(&mut self, dx: f32, dy: f32) {
        assert!(
            self.sheet.is_some(),
            "contract: Scrolled must not arrive before the sheet is made"
        );
        let (Some(chosen), Some(position)) = (self.chosen_view, self.sheet_position()) else {
            return;
        };
        self.chosen_view = Some(ChosenView {
            position: Some((position.0 - dx, position.1 - dy)),
            ..chosen
        });
    }

    fn press_sheet(&mut self, point: (f32, f32), random: u32) -> Vec<Effect> {
        let sheet = self
            .sheet
            .as_ref()
            .expect("contract: SheetPressed must not arrive before the sheet is made");
        if self
            .selected_object()
            .is_some_and(|object| object.contains(point))
        {
            return Vec::new();
        }
        let pressed = sheet
            .objects()
            .iter()
            .rev()
            .find(|object| object.is_visible() && object.contains(point))
            .map(|object| (object.id(), matches!(object, Object::Drawing(_))));
        match pressed {
            Some((id, true)) => self.click_drawing(id, random),
            Some((id, false)) => {
                self.click_object(id);
                Vec::new()
            }
            None => {
                if self.selection != Selection::NoSelection {
                    self.select(Selection::NoSelection);
                    self.artist_acted();
                }
                Vec::new()
            }
        }
    }

    fn click_in_panel(&mut self, id: ObjectId) {
        self.click_object(id);
        if self.selection == Selection::TextSelected(id) {
            self.is_text_caret_hidden = true;
        }
    }

    fn click_object(&mut self, id: ObjectId) {
        let sheet = self
            .sheet
            .as_ref()
            .expect("contract: ObjectClicked must not arrive before the sheet is made");
        let Some(object) = sheet.objects().iter().find(|object| object.id() == id) else {
            return;
        };
        let selection = match object {
            Object::Image(_) => Selection::ImageSelected(id),
            Object::Text(_) => Selection::TextSelected(id),
            Object::Drawing(_) => panic!("contract: ObjectClicked must not name a drawing"),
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
        let object = sheet.objects_mut().remove(from);
        sheet.objects_mut().insert(to, object);
        if from != to {
            self.artist_acted();
        }
    }

    fn duplicate(&mut self, random: u32) -> Vec<Effect> {
        let Some(id) = self.selected_object().map(Object::id) else {
            return Vec::new();
        };
        let copy_id = ObjectId::new(self.next_object_id);
        self.next_object_id += 1;
        let sheet = self
            .sheet
            .as_mut()
            .expect("contract: an object is selected only on a sheet");
        let index = sheet
            .index_of(id)
            .expect("contract: the selected object is on the sheet");
        let mut copy = sheet.objects()[index].clone();
        copy.set_id(copy_id);
        let frame = copy.frame();
        copy.move_to(
            Hundredths(frame.x.0 + DUPLICATE_OFFSET.0),
            Hundredths(frame.y.0 + DUPLICATE_OFFSET.0),
        );
        let selection = match copy {
            Object::Image(_) => Some(Selection::ImageSelected(copy_id)),
            Object::Text(_) => Some(Selection::TextSelected(copy_id)),
            Object::Drawing(_) => None,
        };
        sheet.objects_mut().insert(index + 1, copy);
        let Some(selection) = selection else {
            return self.click_drawing(copy_id, random);
        };
        self.select(selection);
        self.artist_acted();
        Vec::new()
    }

    fn delete_selected(&mut self) {
        if self.shows_text_caret() {
            return;
        }
        if let Some(id) = self.selected_object().map(Object::id) {
            self.delete_object(id);
        }
    }

    fn arrow_target(&self) -> Option<ObjectId> {
        if self.shows_text_caret() {
            return None;
        }
        self.selected_object().map(Object::id)
    }

    fn press_arrow(&mut self, arrow: Arrow, with_shift: bool) {
        if self.arrow_target().is_none() {
            return;
        }
        let step = if with_shift {
            SHIFT_ARROW_STEP
        } else {
            ARROW_STEP
        };
        let (right, down) = arrow.direction();
        let mut selected = self
            .selected_mut()
            .expect("the target of the arrow key is the selected object");
        let object = selected.object_mut();
        let frame = object.frame();
        object.move_to(
            Hundredths(frame.x.0 + right * step.0),
            Hundredths(frame.y.0 + down * step.0),
        );
        self.artist_acted();
    }

    fn delete_object(&mut self, id: ObjectId) {
        let sheet = self
            .sheet
            .as_mut()
            .expect("contract: ObjectDeleted must not arrive before the sheet is made");
        let Some(index) = sheet.index_of(id) else {
            return;
        };
        sheet.objects_mut().remove(index);
        if let Selection::ImageSelected(selected)
        | Selection::TextSelected(selected)
        | Selection::DrawingSelected(selected) = self.selection
            && selected == id
        {
            self.select(Selection::NoSelection);
        }
        self.artist_acted();
    }

    fn change_visibility(&mut self, id: ObjectId, visible: bool) {
        let sheet = self
            .sheet
            .as_mut()
            .expect("contract: VisibilityChanged must not arrive before the sheet is made");
        if let Some(object) = sheet
            .objects_mut()
            .iter_mut()
            .find(|object| object.id() == id)
        {
            object.set_visible(visible);
            self.artist_acted();
        }
    }
}

fn can_scroll(view: f32, shown: f32) -> bool {
    shown + 2. * SHEET_MARGIN > view && shown + view > 2. * VISIBLE_SHEET_EDGE
}

fn place(view: f32, shown: f32, requested: Option<f32>) -> f32 {
    let centered = (view - shown) / 2.;
    if !can_scroll(view, shown) {
        return centered;
    }
    requested
        .unwrap_or(centered)
        .clamp(VISIBLE_SHEET_EDGE - shown, view - VISIBLE_SHEET_EDGE)
}

fn is_larger_than_a_sheet(bytes: &[u8]) -> bool {
    DecodedImage::stored_size(bytes)
        .is_some_and(|(width, height)| width.max(height) > SheetSize::MAX_SIDE)
}

fn file_head_read(path: PathBuf, at: Option<(f32, f32)>, head: Option<&[u8]>) -> Vec<Effect> {
    if head.is_some_and(DecodedImage::is_head_of_image) {
        vec![Effect::File(FileEffect::ReadFile { path, at })]
    } else {
        Vec::new()
    }
}

fn read_save_file(path: PathBuf) -> Vec<Effect> {
    vec![Effect::File(FileEffect::ReadSaveFile {
        path,
        max_size: MAX_SAVE_FILE_SIZE,
    })]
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
        let id = self.id;
        self.model.record(event.writing(id), |model| {
            SelectedObject { model, id }.apply(event);
        });
    }

    fn apply(&mut self, event: SelectedEvent) {
        match event {
            SelectedEvent::Dragged { x, y } => {
                self.object_mut().drag_to(x, y);
                self.model.artist_acted();
            }
            SelectedEvent::DeselectPressed => {
                self.model.select(Selection::NoSelection);
                self.model.artist_acted();
            }
            SelectedEvent::OpacityChanged(opacity) => {
                self.object_mut().set_opacity(opacity);
                self.model.artist_acted();
            }
            SelectedEvent::BlendChanged(blend) => {
                self.object_mut().set_blend(blend);
                self.model.artist_acted();
            }
            SelectedEvent::RotationChanged(rotation) => {
                self.object_mut().set_rotation(rotation);
                self.model.artist_acted();
            }
            SelectedEvent::FlipHorizontallyPressed => {
                let object = self.object_mut();
                object.set_flipped_horizontally(!object.is_flipped_horizontally());
                self.model.artist_acted();
            }
            SelectedEvent::FlipVerticallyPressed => {
                let object = self.object_mut();
                object.set_flipped_vertically(!object.is_flipped_vertically());
                self.model.artist_acted();
            }
            SelectedEvent::SizeChanged { width, height } => {
                if self.object_mut().resize_to(width, height) {
                    self.model.artist_acted();
                }
            }
            SelectedEvent::TurnedToward {
                x,
                y,
                offset,
                by_15,
            } => {
                let object = self.object_mut();
                let Some(direction) = object.direction_of((x, y)) else {
                    return;
                };
                let step = if by_15 { 150 } else { 1 };
                object.set_rotation(nearest_rotation(direction - offset, step));
                self.model.artist_acted();
            }
        }
    }

    fn object_mut(&mut self) -> &mut Object {
        let id = self.id;
        self.model
            .sheet
            .as_mut()
            .and_then(|sheet| {
                sheet
                    .objects_mut()
                    .iter_mut()
                    .find(|object| object.id() == id)
            })
            .expect("contract: the selected object is on the sheet")
    }
}

/// The selected image, open to the events that need a selected image.
///
/// [`Model::selected_image_mut`] hands it out.
#[derive(Debug)]
pub struct SelectedImage<'a> {
    model: &'a mut Model,
    id: ObjectId,
}

impl SelectedImage<'_> {
    /// Handles an event from the screen.
    ///
    /// # Panics
    ///
    /// Panics when the ratio of [`ImageSelectedEvent::Resized`] has a zero.
    /// Panics when the selected image is not on the sheet.
    /// The model does not let this happen.
    pub fn handle(&mut self, event: ImageSelectedEvent) {
        let id = self.id;
        self.model.record(event.writing(id), |model| {
            SelectedImage { model, id }.apply(event);
        });
    }

    fn apply(&mut self, event: ImageSelectedEvent) {
        match event {
            ImageSelectedEvent::Resized {
                handle,
                x,
                y,
                ratio,
                fixed,
            } => {
                assert!(
                    ratio.0 >= 1. && ratio.1 >= 1.,
                    "contract: the ratio of a resize has no zero"
                );
                let image = self.image_mut();
                let degrees = image.rotation().degrees();
                let frame =
                    image
                        .frame()
                        .resized_keeping_ratio(handle, (x, y), fixed, degrees, ratio);
                image.set_frame(frame);
            }
            ImageSelectedEvent::ResizedFreely {
                handle,
                x,
                y,
                fixed,
            } => {
                let image = self.image_mut();
                let degrees = image.rotation().degrees();
                let frame = image.frame().resized(handle, (x, y), fixed, degrees);
                image.set_frame(frame);
            }
            ImageSelectedEvent::OriginalSizePressed => {
                let image = self.image_mut();
                let size = SelectedEvent::SizeChanged {
                    width: f64::from(image.pixel_width()),
                    height: f64::from(image.pixel_height()),
                };
                let id = self.id;
                SelectedObject {
                    model: self.model,
                    id,
                }
                .apply(size);
                return;
            }
        }
        self.model.artist_acted();
    }

    fn image_mut(&mut self) -> &mut ImageObject {
        let id = self.id;
        self.model
            .sheet
            .as_mut()
            .and_then(|sheet| {
                sheet
                    .objects_mut()
                    .iter_mut()
                    .find_map(|object| match object {
                        Object::Image(image) if image.id() == id => Some(image),
                        _ => None,
                    })
            })
            .expect("contract: the selected image is on the sheet")
    }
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
    /// Handles an event from the screen, and returns what the outside must do next.
    ///
    /// # Panics
    ///
    /// Panics when the selected text is not on the sheet.
    /// The model does not let this happen.
    pub fn handle(&mut self, event: TextSelectedEvent) -> Vec<Effect> {
        let id = self.id;
        self.model.record(event.writing(id), |model| {
            SelectedText { model, id }.apply(event)
        })
    }

    fn apply(&mut self, event: TextSelectedEvent) -> Vec<Effect> {
        match event {
            TextSelectedEvent::Pressed => self.model.is_text_caret_hidden = false,
            TextSelectedEvent::TextChanged(text) => {
                if self.text_mut().text() != text {
                    self.text_mut().set_text(text);
                    self.model.artist_acted();
                }
            }
            TextSelectedEvent::Resized {
                handle,
                x,
                y,
                fixed,
            } => {
                let text = self.text_mut();
                let degrees = text.rotation().degrees();
                let frame = text.frame().resized(handle, (x, y), fixed, degrees);
                text.set_frame(frame);
                self.model.artist_acted();
            }
            TextSelectedEvent::FontSizeChanged(size) => {
                self.text_mut().set_font_size(size);
                self.model.artist_acted();
                self.model.last_font_size = size;
                return vec![self.model.settings_effect()];
            }
            TextSelectedEvent::ColorChanged(color) => {
                if self.text_mut().color() != color {
                    self.text_mut().set_color(color);
                    self.model.artist_acted();
                }
                self.model.last_text_color = color;
                return vec![self.model.settings_effect()];
            }
            TextSelectedEvent::BoldChanged(bold) => {
                return self.change_format(|format| format.bold = bold);
            }
            TextSelectedEvent::ItalicChanged(italic) => {
                return self.change_format(|format| format.italic = italic);
            }
            TextSelectedEvent::AlignChanged(align) => {
                return self.change_format(|format| format.align = align);
            }
            TextSelectedEvent::ShadowChanged(on) => {
                return self.change_shadow(|shadow| shadow.set_on(on));
            }
            TextSelectedEvent::ShadowXChanged(x) => {
                return self.change_shadow(|shadow| shadow.set_x(x));
            }
            TextSelectedEvent::ShadowYChanged(y) => {
                return self.change_shadow(|shadow| shadow.set_y(y));
            }
            TextSelectedEvent::ShadowBlurChanged(blur) => {
                return self.change_shadow(|shadow| shadow.set_blur(blur));
            }
            TextSelectedEvent::ShadowColorChanged(color) => {
                return self.change_shadow(|shadow| shadow.set_color(color));
            }
            TextSelectedEvent::LetterSpacingChanged(spacing) => {
                return self.change_format(|format| format.letter_spacing = spacing);
            }
            TextSelectedEvent::LineHeightChanged(height) => {
                return self.change_format(|format| format.line_height = height);
            }
            TextSelectedEvent::FormatReset => return self.reset_format(),
            TextSelectedEvent::FontFamilyChanged(family) => {
                if self.text_mut().font_family() != family.as_deref() {
                    self.text_mut().set_font_family(family.clone());
                    self.model.artist_acted();
                }
                self.model.last_font_family = family;
                return vec![self.model.settings_effect()];
            }
        }
        Vec::new()
    }

    fn change_format(&mut self, change: impl Fn(&mut TextFormat)) -> Vec<Effect> {
        let mut format = self.text_mut().format();
        change(&mut format);
        if self.text_mut().format() != format {
            self.text_mut().set_format(format);
            self.model.artist_acted();
        }
        change(&mut self.model.last_text_format);
        vec![self.model.settings_effect()]
    }

    fn reset_format(&mut self) -> Vec<Effect> {
        let text = self.text_mut();
        let before = (text.color(), text.format(), text.shadow());
        let first = (
            DEFAULT_TEXT_COLOR,
            TextFormat::default(),
            TextShadow::default(),
        );
        if before != first {
            text.set_color(first.0);
            text.set_format(first.1);
            text.set_shadow(first.2);
            self.model.artist_acted();
        }
        (
            self.model.last_text_color,
            self.model.last_text_format,
            self.model.last_text_shadow,
        ) = first;
        vec![self.model.settings_effect()]
    }

    fn change_shadow(&mut self, change: impl Fn(&mut TextShadow)) -> Vec<Effect> {
        let mut shadow = self.text_mut().shadow();
        change(&mut shadow);
        if self.text_mut().shadow() != shadow {
            self.text_mut().set_shadow(shadow);
            self.model.artist_acted();
        }
        change(&mut self.model.last_text_shadow);
        vec![self.model.settings_effect()]
    }

    fn text_mut(&mut self) -> &mut TextObject {
        let id = self.id;
        self.model
            .sheet
            .as_mut()
            .and_then(|sheet| {
                sheet
                    .objects_mut()
                    .iter_mut()
                    .find_map(|object| match object {
                        Object::Text(text) if text.id() == id => Some(text),
                        _ => None,
                    })
            })
            .expect("contract: the selected text is on the sheet")
    }
}

fn shrunk_to_fit(width: u32, height: u32, sheet: SheetSize) -> (u32, u32) {
    if width <= sheet.width() && height <= sheet.height() {
        (width, height)
    } else {
        sheet.fitted(width, height)
    }
}

fn drawing_function_named<'a>(
    functions: &'a [DrawingFunction],
    plugin: &str,
) -> Option<&'a DrawingFunction> {
    functions
        .iter()
        .find(|function| function.file_name() == plugin)
        .or_else(|| {
            functions
                .iter()
                .find(|function| function.file_name_without_namespace() == Some(plugin))
        })
}

fn name_plugins_as_found(sheet: &mut Sheet, functions: &[DrawingFunction]) {
    for object in sheet.objects_mut() {
        if let Object::Drawing(drawing) = object
            && let Some(function) = drawing_function_named(functions, drawing.plugin())
        {
            drawing.set_plugin(function.file_name());
        }
    }
}
