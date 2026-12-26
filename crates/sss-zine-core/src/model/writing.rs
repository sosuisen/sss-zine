use super::Model;
use crate::{DrawingSelectedEvent, Event, ImageSelectedEvent, SelectedEvent, TextSelectedEvent};
use sss_zine_document::ObjectId;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(super) enum Writing {
    Nothing,
    Replacing,
    Once,
    Continuing(Run),
    Answer,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(super) struct Run {
    kind: Kind,
    target: Target,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Target {
    Sheet,
    Object(ObjectId),
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Kind {
    BackgroundColor,
    Move,
    Arrow,
    Resize,
    Turn,
    Angle,
    Opacity,
    Characters,
    FontSize,
    TextColor,
    LetterSpacing,
    LineHeight,
    ShadowX,
    ShadowY,
    ShadowBlur,
    ShadowColor,
    DrawingValue,
}

impl Run {
    pub(super) fn is_of_arrow_keys(self) -> bool {
        self.kind == Kind::Arrow
    }
}

fn continuing(kind: Kind, id: ObjectId) -> Writing {
    Writing::Continuing(Run {
        kind,
        target: Target::Object(id),
    })
}

impl Model {
    pub(super) fn writing_of(&self, event: &Event) -> Writing {
        match event {
            Event::DeletePressed if self.shows_text_caret() => Writing::Nothing,
            Event::ArrowPressed { .. } => self
                .arrow_target()
                .map_or(Writing::Nothing, |id| continuing(Kind::Arrow, id)),
            Event::BackgroundColorChosen(_) => Writing::Continuing(Run {
                kind: Kind::BackgroundColor,
                target: Target::Sheet,
            }),
            Event::DrawReturned(_) => self.writing_of_returned_draw(),
            Event::SheetSizeChanged(_)
            | Event::BackgroundImagePlaced(_)
            | Event::BackgroundImageRemoved
            | Event::FileRead { .. }
            | Event::AddTextPressed
            | Event::AddVerticalTextPressed
            | Event::ObjectReordered { .. }
            | Event::ObjectDeleted(_)
            | Event::DeletePressed
            | Event::VisibilityChanged { .. }
            | Event::DuplicatePressed { .. } => Writing::Once,
            Event::SheetSizeChosen { .. }
            | Event::NewSheetSizeChosen { .. }
            | Event::SaveFileRead { .. }
            | Event::UndoPressed { .. }
            | Event::RedoPressed { .. } => Writing::Replacing,
            Event::Started { .. }
            | Event::DrawingFunctionsRead(_)
            | Event::FontFamiliesFound(_)
            | Event::MissingFontsClosed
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
            | Event::LeaveRequested(_)
            | Event::LeaveSavePressed
            | Event::LeaveDiscardPressed
            | Event::LeaveCancelPressed
            | Event::ExportPressed(_)
            | Event::ExportPathChosen { .. }
            | Event::ExportCancelled
            | Event::ExportDrawn { .. }
            | Event::ExportFileWritten { .. }
            | Event::KeepsRatioChosen(_)
            | Event::ShowsStartScreenChosen(_)
            | Event::LanguageChosen(_)
            | Event::WindowResized(_)
            | Event::DialogMoved { .. }
            | Event::ColorUsed(_)
            | Event::DrawingFunctionsFolderPressed
            | Event::DrawingFunctionsFolderOpened { .. }
            | Event::ViewResized { .. }
            | Event::Zoomed { .. }
            | Event::Scrolled { .. }
            | Event::ArrowReleased
            | Event::StepEnded => Writing::Nothing,
        }
    }
}

impl SelectedEvent {
    pub(super) fn writing(&self, id: ObjectId) -> Writing {
        match self {
            Self::DeselectPressed => Writing::Nothing,
            Self::Dragged { .. } => continuing(Kind::Move, id),
            Self::TurnedToward { .. } => continuing(Kind::Turn, id),
            Self::OpacityChanged(_) => continuing(Kind::Opacity, id),
            Self::RotationChanged(_) => continuing(Kind::Angle, id),
            Self::BlendChanged(_)
            | Self::FlipHorizontallyPressed
            | Self::FlipVerticallyPressed
            | Self::SizeChanged { .. } => Writing::Once,
        }
    }
}

impl ImageSelectedEvent {
    pub(super) fn writing(&self, id: ObjectId) -> Writing {
        match self {
            Self::Resized { .. } | Self::ResizedFreely { .. } => continuing(Kind::Resize, id),
            Self::OriginalSizePressed => Writing::Once,
        }
    }
}

impl TextSelectedEvent {
    pub(super) fn writing(&self, id: ObjectId) -> Writing {
        match self {
            Self::Pressed => Writing::Nothing,
            Self::TextChanged(_) => continuing(Kind::Characters, id),
            Self::Resized { .. } => continuing(Kind::Resize, id),
            Self::FontSizeChanged(_) => continuing(Kind::FontSize, id),
            Self::ColorChanged(_) => continuing(Kind::TextColor, id),
            Self::ShadowXChanged(_) => continuing(Kind::ShadowX, id),
            Self::ShadowYChanged(_) => continuing(Kind::ShadowY, id),
            Self::ShadowBlurChanged(_) => continuing(Kind::ShadowBlur, id),
            Self::ShadowColorChanged(_) => continuing(Kind::ShadowColor, id),
            Self::LetterSpacingChanged(_) => continuing(Kind::LetterSpacing, id),
            Self::LineHeightChanged(_) => continuing(Kind::LineHeight, id),
            Self::FontFamilyChanged(_)
            | Self::BoldChanged(_)
            | Self::ItalicChanged(_)
            | Self::AlignChanged(_)
            | Self::ShadowChanged(_)
            | Self::FormatReset => Writing::Once,
        }
    }
}

impl DrawingSelectedEvent {
    pub(super) fn writing(&self, id: ObjectId) -> Writing {
        match self {
            Self::Resized { .. } | Self::ResizedFreely { .. } => continuing(Kind::Resize, id),
            Self::ValueChanged { .. } => continuing(Kind::DrawingValue, id),
            Self::ResizeEnded { .. } => Writing::Nothing,
        }
    }
}
