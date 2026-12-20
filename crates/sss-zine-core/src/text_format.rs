use crate::{LetterSpacing, LineHeight};

/// How the lines of a text object sit between its left and right sides.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum TextAlign {
    /// The lines start at the left side. This is the default.
    #[default]
    Left,
    /// The lines are centered.
    Center,
    /// The lines end at the right side.
    Right,
    /// Every line but the last one is stretched to fill the width.
    Justify,
}

impl TextAlign {
    pub(crate) fn name(self) -> &'static str {
        match self {
            Self::Left => "left",
            Self::Center => "center",
            Self::Right => "right",
            Self::Justify => "justify",
        }
    }

    pub(crate) fn from_name(name: &str) -> Option<Self> {
        [Self::Left, Self::Center, Self::Right, Self::Justify]
            .into_iter()
            .find(|align| align.name() == name)
    }
}

/// How the characters of a text object run.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum WritingMode {
    /// The characters run from left to right, and the lines run from top to bottom.
    /// This is the default.
    #[default]
    HorizontalTb,
    /// The characters run from top to bottom, and the columns run from right to left.
    VerticalRl,
}

impl WritingMode {
    pub(crate) fn name(self) -> &'static str {
        match self {
            Self::HorizontalTb => "horizontal-tb",
            Self::VerticalRl => "vertical-rl",
        }
    }

    pub(crate) fn from_name(name: &str) -> Option<Self> {
        [Self::HorizontalTb, Self::VerticalRl]
            .into_iter()
            .find(|mode| mode.name() == name)
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub(crate) struct TextFormat {
    pub(crate) bold: bool,
    pub(crate) italic: bool,
    pub(crate) align: TextAlign,
    pub(crate) letter_spacing: LetterSpacing,
    pub(crate) line_height: LineHeight,
}
