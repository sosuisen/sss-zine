/// The color of the sheet behind the objects.
///
/// It is always opaque.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct BackgroundColor {
    red: u8,
    green: u8,
    blue: u8,
}

impl BackgroundColor {
    /// The color of a new sheet on the first launch.
    pub const WHITE: Self = Self::new(255, 255, 255);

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

    pub(crate) fn to_hex(self) -> String {
        format!("#{:02x}{:02x}{:02x}", self.red, self.green, self.blue)
    }

    pub(crate) fn from_hex(text: &str) -> Option<Self> {
        let digits = text.strip_prefix('#')?;
        if digits.len() != 6 || !digits.bytes().all(|byte| byte.is_ascii_hexdigit()) {
            return None;
        }
        let [_, red, green, blue] = u32::from_str_radix(digits, 16).ok()?.to_be_bytes();
        Some(Self::new(red, green, blue))
    }
}

impl Default for BackgroundColor {
    fn default() -> Self {
        Self::WHITE
    }
}
