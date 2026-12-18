use freya::prelude::Color;

pub(crate) fn to_hex(color: Color) -> String {
    format!("#{:02x}{:02x}{:02x}", color.r(), color.g(), color.b())
}

pub(crate) fn parse_hex(text: &str) -> Option<Color> {
    let code = text.trim();
    let digits = code.strip_prefix('#').unwrap_or(code);
    if digits.len() != 6 || !digits.bytes().all(|byte| byte.is_ascii_hexdigit()) {
        return None;
    }
    let [_, red, green, blue] = u32::from_str_radix(digits, 16).ok()?.to_be_bytes();
    Some(Color::from_rgb(red, green, blue))
}
