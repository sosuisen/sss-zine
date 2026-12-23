use super::Model;
use crate::{DrawingSelectedEvent, Event, ImageSelectedEvent, SelectedEvent, TextSelectedEvent};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(super) enum Writing {
    Nothing,
    Once,
}

impl Model {
    pub(super) fn writing_of(&self, event: &Event) -> Writing {
        match event {
            Event::DeletePressed if self.shows_text_caret() => Writing::Nothing,
            Event::BackgroundColorChosen(_)
            | Event::SheetSizeChanged(_)
            | Event::BackgroundImagePlaced(_)
            | Event::BackgroundImageRemoved
            | Event::FileRead { .. }
            | Event::AddTextPressed
            | Event::AddVerticalTextPressed
            | Event::DrawReturned(_)
            | Event::ObjectReordered { .. }
            | Event::ObjectDeleted(_)
            | Event::DeletePressed
            | Event::VisibilityChanged { .. }
            | Event::DuplicatePressed { .. } => Writing::Once,
            Event::Started { .. }
            | Event::DrawingFunctionsRead(_)
            | Event::FontFamiliesFound(_)
            | Event::MissingFontsClosed
            | Event::SheetSizeChosen(_)
            | Event::NewSheetSizeChosen(_)
            | Event::BackgroundImagePressed
            | Event::BackgroundImagePathChosen(_)
            | Event::BackgroundImageDropped(_)
            | Event::BackgroundImageCancelled
            | Event::BackgroundImageHeadRead { .. }
            | Event::BackgroundImageRead { .. }
            | Event::BackgroundImageChoiceCancelled
            | Event::FilesDropped { .. }
            | Event::FileHeadRead { .. }
            | Event::DrawingFunctionChosen { .. }
            | Event::UsageReturned(_)
            | Event::DrawingClicked { .. }
            | Event::ObjectClicked(_)
            | Event::SheetPressed { .. }
            | Event::SavePressed
            | Event::SaveAsPressed
            | Event::SavePathChosen(_)
            | Event::SaveCancelled
            | Event::ThumbnailDrawn { .. }
            | Event::SaveFileWritten { .. }
            | Event::OpenPressed
            | Event::OpenPathChosen(_)
            | Event::OpenCancelled
            | Event::SaveFileRead { .. }
            | Event::LeaveRequested(_)
            | Event::LeaveSavePressed
            | Event::LeaveDiscardPressed
            | Event::LeaveCancelPressed
            | Event::ExportPressed
            | Event::ExportPathChosen(_)
            | Event::ExportCancelled
            | Event::SheetPngDrawn { .. }
            | Event::PngFileWritten { .. }
            | Event::KeepsRatioChosen(_)
            | Event::ShowsStartScreenChosen(_)
            | Event::LanguageChosen(_)
            | Event::WindowResized(_)
            | Event::ColorUsed(_)
            | Event::DrawingFunctionsFolderPressed
            | Event::DrawingFunctionsFolderOpened { .. }
            | Event::ViewResized { .. }
            | Event::Zoomed { .. }
            | Event::Scrolled { .. }
            | Event::StepEnded
            | Event::UndoPressed { .. }
            | Event::RedoPressed { .. } => Writing::Nothing,
        }
    }
}

impl SelectedEvent {
    pub(super) fn writing(&self) -> Writing {
        match self {
            Self::DeselectPressed => Writing::Nothing,
            Self::Dragged { .. }
            | Self::RotationChanged(_)
            | Self::TurnedToward { .. }
            | Self::OpacityChanged(_)
            | Self::BlendChanged(_)
            | Self::FlipHorizontallyPressed
            | Self::FlipVerticallyPressed
            | Self::SizeChanged { .. } => Writing::Once,
        }
    }
}

impl ImageSelectedEvent {
    pub(super) fn writing(&self) -> Writing {
        match self {
            Self::Resized { .. } | Self::ResizedFreely { .. } | Self::OriginalSizePressed => {
                Writing::Once
            }
        }
    }
}

impl TextSelectedEvent {
    pub(super) fn writing(&self) -> Writing {
        match self {
            Self::Pressed => Writing::Nothing,
            Self::TextChanged(_)
            | Self::Resized { .. }
            | Self::FontSizeChanged(_)
            | Self::FontFamilyChanged(_)
            | Self::ColorChanged(_)
            | Self::BoldChanged(_)
            | Self::ItalicChanged(_)
            | Self::AlignChanged(_)
            | Self::ShadowChanged(_)
            | Self::ShadowXChanged(_)
            | Self::ShadowYChanged(_)
            | Self::ShadowBlurChanged(_)
            | Self::ShadowColorChanged(_)
            | Self::LetterSpacingChanged(_)
            | Self::LineHeightChanged(_) => Writing::Once,
        }
    }
}

impl DrawingSelectedEvent {
    pub(super) fn writing(&self) -> Writing {
        match self {
            Self::Resized { .. } | Self::ResizedFreely { .. } => Writing::Once,
            Self::ValueChanged { .. } | Self::ResizeEnded { .. } => Writing::Nothing,
        }
    }
}
