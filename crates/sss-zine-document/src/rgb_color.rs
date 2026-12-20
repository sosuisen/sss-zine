/// A color of red, green and blue.
///
/// It is always opaque.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct RgbColor {
    red: u8,
    green: u8,
    blue: u8,
}

impl RgbColor {
    /// The color of a new sheet on the first launch.
    pub const WHITE: Self = Self::new(255, 255, 255);

    /// The color of the characters of a new text object on the first launch.
    pub const BLACK: Self = Self::new(0, 0, 0);

    /// Makes the color of the given red, green and blue values.
    pub const fn new(red: u8, green: u8, blue: u8) -> Self {
        Self { red, green, blue }
    }

    /// Returns the red value.
    pub fn red(self) -> u8 {
        self.red
    }

    /// Returns the green value.
    pub fn green(self) -> u8 {
        self.green
    }

    /// Returns the blue value.
    pub fn blue(self) -> u8 {
        self.blue
    }

    /// Returns the code of the color: a hash and six lowercase hex digits, such as `#00ff80`.
    pub fn to_hex(self) -> String {
        format!("#{:02x}{:02x}{:02x}", self.red, self.green, self.blue)
    }

    /// Makes a color from the text of a color code.
    ///
    /// The hash is optional. Letters can be in any case. Spaces around the code are ignored.
    ///
    /// # Errors
    ///
    /// Returns [`RgbColorError`] when the text is not six hex digits.
    pub fn parse(text: &str) -> Result<Self, RgbColorError> {
        let code = text.trim();
        let digits = code.strip_prefix('#').unwrap_or(code);
        Self::from_hex(&format!("#{digits}")).ok_or(RgbColorError)
    }

    /// Makes a color from a code as [`RgbColor::to_hex`] gives it: a hash and six hex digits.
    ///
    /// Letters can be in any case. Returns [`None`] for any other text.
    pub fn from_hex(text: &str) -> Option<Self> {
        let digits = text.strip_prefix('#')?;
        if digits.len() != 6 || !digits.bytes().all(|byte| byte.is_ascii_hexdigit()) {
            return None;
        }
        let [_, red, green, blue] = u32::from_str_radix(digits, 16).ok()?.to_be_bytes();
        Some(Self::new(red, green, blue))
    }
}

/// The text is not a color code.
///
/// A color code is six hex digits, with or without a hash.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct RgbColorError;
