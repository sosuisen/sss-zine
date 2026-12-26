use crate::digits::half_width_digits;

/// The size of a base sheet in pixels.
///
/// Each side is from 1px to [`SheetSize::MAX_SIDE`]. A value outside this range cannot exist.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct SheetSize {
    width: u32,
    height: u32,
}

/// The width or the height is not a side of a sheet.
///
/// A side is a whole number from 1 to [`SheetSize::MAX_SIDE`].
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct SheetSizeError;

impl SheetSize {
    /// The largest side in pixels.
    pub const MAX_SIDE: u32 = 16384;

    /// The dots per inch of a sheet whose size is not that of a preset with a paper size.
    pub const DEFAULT_DPI: u32 = 144;

    /// Makes a sheet size from the width and the height in pixels.
    ///
    /// # Errors
    ///
    /// Returns [`SheetSizeError`] when a side is 0 or larger than [`SheetSize::MAX_SIDE`].
    pub fn new(width: u32, height: u32) -> Result<Self, SheetSizeError> {
        Ok(Self {
            width: check_side(width)?,
            height: check_side(height)?,
        })
    }

    /// Makes a sheet size from the text of the width and the height in pixels.
    ///
    /// Full-width digits are read as half-width digits.
    ///
    /// # Errors
    ///
    /// Returns [`SheetSizeError`] when a text is empty or has a character that is not a
    /// digit. Returns it also when a side is 0 or larger than [`SheetSize::MAX_SIDE`].
    pub fn parse(width: &str, height: &str) -> Result<Self, SheetSizeError> {
        Ok(Self {
            width: parse_side(width)?,
            height: parse_side(height)?,
        })
    }

    /// Returns the text of a size field in half-width digits.
    ///
    /// Full-width digits become half-width digits. Empty text stays empty.
    /// Returns [`None`] when the text has a character that is not a digit.
    pub fn side_input(text: &str) -> Option<String> {
        half_width_digits(text)
    }

    /// Returns the width in pixels.
    pub fn width(&self) -> u32 {
        self.width
    }

    /// Returns the height in pixels.
    pub fn height(&self) -> u32 {
        self.height
    }

    /// Returns the dots per inch of the sheet on paper (ADR 025).
    ///
    /// It is the one of the preset that has the size of the sheet, upright or on its side.
    /// It is [`SheetSize::DEFAULT_DPI`] for a sheet of another size.
    #[must_use]
    pub fn dpi(&self) -> u32 {
        let on_its_side = Self {
            width: self.height,
            height: self.width,
        };
        SHEET_SIZE_PRESETS
            .iter()
            .filter(|preset| preset.size == *self || preset.size == on_its_side)
            .find_map(SheetSizePreset::dpi)
            .unwrap_or(Self::DEFAULT_DPI)
    }

    /// Returns the largest width and height that keep the ratio of an image and fit inside the
    /// sheet.
    ///
    /// `width` and `height` are the size of the image in pixels. A small image is enlarged.
    /// A side that is not a whole number is rounded to the nearest whole number, and a half is
    /// rounded up. A side is at least 1px.
    ///
    /// # Panics
    ///
    /// Panics when `width` or `height` is 0.
    pub fn fitted(&self, width: u32, height: u32) -> (u32, u32) {
        let (width, height) = (u64::from(width), u64::from(height));
        let (sheet_width, sheet_height) = (u64::from(self.width), u64::from(self.height));
        let (fitted_width, fitted_height) = if width * sheet_height >= height * sheet_width {
            (sheet_width, divided(height * sheet_width, width))
        } else {
            (divided(width * sheet_height, height), sheet_height)
        };
        (fitted_width.max(1) as u32, fitted_height.max(1) as u32)
    }
}

fn divided(numerator: u64, denominator: u64) -> u64 {
    (numerator + denominator / 2) / denominator
}

fn parse_side(text: &str) -> Result<u32, SheetSizeError> {
    let digits = SheetSize::side_input(text).ok_or(SheetSizeError)?;
    check_side(digits.parse::<u32>().map_err(|_| SheetSizeError)?)
}

fn check_side(side: u32) -> Result<u32, SheetSizeError> {
    if (1..=SheetSize::MAX_SIDE).contains(&side) {
        Ok(side)
    } else {
        Err(SheetSizeError)
    }
}

/// The size in the dialog at the first launch: the first preset.
impl Default for SheetSize {
    fn default() -> Self {
        SHEET_SIZE_PRESETS[0].size
    }
}

/// The kind of a sheet size preset. The screen names it in the language of the screen.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum SheetSizePresetKind {
    /// A4 at 144dpi.
    A4,
    /// A postcard at 288dpi.
    Postcard,
    /// The ratio of 3 to 4.
    ThreeToFour,
    /// A square.
    Square,
}

/// A sheet size of a known kind, offered in the dialog at launch.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct SheetSizePreset {
    kind: SheetSizePresetKind,
    size: SheetSize,
}

impl SheetSizePreset {
    /// Returns the dots per inch of the preset, if its kind has a paper size.
    #[must_use]
    pub fn dpi(&self) -> Option<u32> {
        match self.kind {
            SheetSizePresetKind::A4 => Some(144),
            SheetSizePresetKind::Postcard => Some(288),
            SheetSizePresetKind::ThreeToFour | SheetSizePresetKind::Square => None,
        }
    }

    /// Returns the kind of the preset.
    pub fn kind(&self) -> SheetSizePresetKind {
        self.kind
    }

    /// Returns the size of the preset.
    pub fn size(&self) -> SheetSize {
        self.size
    }

    /// Returns the preset that has this size, if there is one.
    pub fn matching(size: SheetSize) -> Option<&'static SheetSizePreset> {
        SHEET_SIZE_PRESETS.iter().find(|preset| preset.size == size)
    }
}

/// The presets, in the order of the menu.
pub static SHEET_SIZE_PRESETS: [SheetSizePreset; 4] = [
    preset(SheetSizePresetKind::A4, 1192, 1684),
    preset(SheetSizePresetKind::Postcard, 1134, 1678),
    preset(SheetSizePresetKind::ThreeToFour, 1200, 1600),
    preset(SheetSizePresetKind::Square, 1000, 1000),
];

const fn preset(kind: SheetSizePresetKind, width: u32, height: u32) -> SheetSizePreset {
    SheetSizePreset {
        kind,
        size: SheetSize { width, height },
    }
}
