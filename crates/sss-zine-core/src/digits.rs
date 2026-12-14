pub(crate) fn half_width_digits(text: &str) -> Option<String> {
    text.chars().map(half_width_digit).collect()
}

fn half_width_digit(c: char) -> Option<char> {
    match c {
        '0'..='9' => Some(c),
        '０'..='９' => char::from_u32(c as u32 - '０' as u32 + '0' as u32),
        _ => None,
    }
}

pub(crate) fn signed_whole_number(text: &str) -> Option<i32> {
    let (sign, digits) = match text.strip_prefix(['-', '－']) {
        Some(digits) => (-1, digits),
        None => (1, text),
    };
    let magnitude: i32 = half_width_digits(digits)?.parse().ok()?;
    Some(sign * magnitude)
}
