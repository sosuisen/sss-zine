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

    /// Returns the largest scale at which the whole sheet fits the given area.
    ///
    /// The width and the height of the area are in pixels.
    /// The scale is 1 at most: a sheet smaller than the area is not enlarged.
    /// The scale is 0 when the area has no room. The sheet cannot be shown then.
    pub fn fit_scale(&self, area_width: f32, area_height: f32) -> f32 {
        if area_width <= 0. || area_height <= 0. {
            return 0.;
        }
        let by_width = area_width / self.width as f32;
        let by_height = area_height / self.height as f32;
        by_width.min(by_height).min(1.)
    }

    /// Returns the width in pixels.
    pub fn width(&self) -> u32 {
        self.width
    }

    /// Returns the height in pixels.
    pub fn height(&self) -> u32 {
        self.height
    }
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
