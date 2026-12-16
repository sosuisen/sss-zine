use crate::limits;

const LARGEST: u64 = 4096 * 4096;

const LONGEST_MEDIA_TYPE: usize = 256;

const SPACES: [u8; 5] = *b" \t\n\x0c\r";

pub fn image_amounts(value: &str) -> impl Iterator<Item = u32> + '_ {
    value
        .as_bytes()
        .windows(5)
        .enumerate()
        .filter(|(_, window)| window.eq_ignore_ascii_case(b"data:"))
        .map(|(at, _)| image_amount(&value.as_bytes()[at + 5..]))
}

fn image_amount(rest: &[u8]) -> u32 {
    let pixels = size(rest)
        .map(|(width, height)| width * height)
        .filter(|pixels| (1..=LARGEST).contains(pixels))
        .unwrap_or(LARGEST);
    u32::try_from(pixels.div_ceil(u64::from(limits::SVG_IMAGE_WEIGHT))).unwrap_or(u32::MAX)
}

fn size(rest: &[u8]) -> Option<(u64, u64)> {
    let comma = rest
        .iter()
        .take(LONGEST_MEDIA_TYPE)
        .position(|byte| *byte == b',')?;
    if !rest[..comma].to_ascii_lowercase().ends_with(b";base64") {
        return None;
    }
    let mut reader = Reader(Decoded::new(&rest[comma + 1..]));
    let signature: [u8; 8] = reader.bytes()?;
    match signature {
        [0x89, b'P', b'N', b'G', b'\r', b'\n', 0x1a, b'\n'] => png(&mut reader),
        _ => None,
    }
}

fn png(reader: &mut Reader) -> Option<(u64, u64)> {
    let [_, _, _, _, b'I', b'H', b'D', b'R'] = reader.bytes()? else {
        return None;
    };
    let width = u32::from_be_bytes(reader.bytes()?);
    let height = u32::from_be_bytes(reader.bytes()?);
    Some((u64::from(width), u64::from(height)))
}

struct Reader<'a>(Decoded<'a>);

impl Reader<'_> {
    fn bytes<const N: usize>(&mut self) -> Option<[u8; N]> {
        let mut bytes = [0; N];
        for byte in &mut bytes {
            *byte = self.0.next()?;
        }
        Some(bytes)
    }
}

struct Decoded<'a> {
    text: &'a [u8],
    group: u32,
    bits: u32,
}

impl<'a> Decoded<'a> {
    fn new(text: &'a [u8]) -> Self {
        Self {
            text,
            group: 0,
            bits: 0,
        }
    }

    fn character(&mut self) -> Option<u8> {
        loop {
            let (&first, rest) = self.text.split_first()?;
            self.text = rest;
            if SPACES.contains(&first) {
                continue;
            }
            if first != b'%' {
                return Some(first);
            }
            let [high, low, ..] = *rest else {
                return Some(first);
            };
            let hex = |digit: u8| char::from(digit).to_digit(16);
            match (hex(high), hex(low)) {
                (Some(high), Some(low)) => {
                    self.text = &rest[2..];
                    return u8::try_from(high * 16 + low).ok();
                }
                _ => return Some(first),
            }
        }
    }
}

fn sextet(character: u8) -> Option<u32> {
    let value = match character {
        b'A'..=b'Z' => character - b'A',
        b'a'..=b'z' => character - b'a' + 26,
        b'0'..=b'9' => character - b'0' + 52,
        b'+' => 62,
        b'/' => 63,
        _ => return None,
    };
    Some(u32::from(value))
}

impl Iterator for Decoded<'_> {
    type Item = u8;

    fn next(&mut self) -> Option<u8> {
        while self.bits < 8 {
            let value = sextet(self.character()?)?;
            self.group = (self.group << 6 | value) & 0xffff;
            self.bits += 6;
        }
        self.bits -= 8;
        u8::try_from(self.group >> self.bits & 0xff).ok()
    }
}
