/// A color of a color field.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Color {
    /// The red part.
    pub red: u8,
    /// The green part.
    pub green: u8,
    /// The blue part.
    pub blue: u8,
    /// The opacity. 0 is clear, and 255 hides what is behind.
    pub opacity: u8,
}

impl Color {
    /// Returns the color of 8 hex digits: red, green, blue and opacity.
    ///
    /// Returns `None` for any other text.
    #[must_use]
    pub fn parse(hex: &str) -> Option<Self> {
        if hex.len() != 8 || !hex.bytes().all(|byte| byte.is_ascii_hexdigit()) {
            return None;
        }
        let [red, green, blue, opacity] = u32::from_str_radix(hex, 16).ok()?.to_be_bytes();
        Some(Self {
            red,
            green,
            blue,
            opacity,
        })
    }

    /// Returns the color as 8 lowercase hex digits: red, green, blue and opacity.
    #[must_use]
    pub fn hex(&self) -> String {
        format!(
            "{:02x}{:02x}{:02x}{:02x}",
            self.red, self.green, self.blue, self.opacity
        )
    }
}
