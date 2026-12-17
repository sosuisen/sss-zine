/// A color of a color field.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Color {
    /// The red part.
    pub red: u8,
    /// The green part.
    pub green: u8,
    /// The blue part.
    pub blue: u8,
}

impl Color {
    /// Returns the color of 6 hex digits: red, green and blue.
    ///
    /// Returns `None` for any other text.
    #[must_use]
    pub fn parse(hex: &str) -> Option<Self> {
        if hex.len() != 6 || !hex.bytes().all(|byte| byte.is_ascii_hexdigit()) {
            return None;
        }
        let [_, red, green, blue] = u32::from_str_radix(hex, 16).ok()?.to_be_bytes();
        Some(Self { red, green, blue })
    }

    /// Returns the color as 6 lowercase hex digits: red, green and blue.
    #[must_use]
    pub fn hex(&self) -> String {
        format!("{:02x}{:02x}{:02x}", self.red, self.green, self.blue)
    }
}
