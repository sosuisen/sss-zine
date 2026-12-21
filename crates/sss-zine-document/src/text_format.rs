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
    /// Every line but the last one of a paragraph is stretched to fill the width.
    Justify,
    /// Every line is stretched to fill the width.
    JustifyAll,
}

impl TextAlign {
    /// Returns the name of the alignment in the files: `left`, `center`, `right`, `justify`
    /// or `justify-all`.
    pub fn name(self) -> &'static str {
        match self {
            Self::Left => "left",
            Self::Center => "center",
            Self::Right => "right",
            Self::Justify => "justify",
            Self::JustifyAll => "justify-all",
        }
    }

    /// Returns the alignment that has the name, as [`TextAlign::name`] gives it.
    ///
    /// Returns [`None`] when no alignment has the name.
    pub fn from_name(name: &str) -> Option<Self> {
        [
            Self::Left,
            Self::Center,
            Self::Right,
            Self::Justify,
            Self::JustifyAll,
        ]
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

/// The look of the characters of a text object, except for the font and the color.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct TextFormat {
    /// Whether the characters are bold.
    pub bold: bool,
    /// Whether the characters are italic.
    pub italic: bool,
    /// How the lines sit between the left and the right sides of the frame.
    pub align: TextAlign,
    /// The space between the characters.
    pub letter_spacing: LetterSpacing,
    /// The height of the lines.
    pub line_height: LineHeight,
}
