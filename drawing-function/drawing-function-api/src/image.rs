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
    match reader.bytes()? {
        [0xff, 0xd8] => jpeg(&mut reader),
        [b'B', b'M'] => bmp(&mut reader),
        [0x89, b'P'] => {
            let [b'N', b'G', b'\r', b'\n', 0x1a, b'\n'] = reader.bytes()? else {
                return None;
            };
            png(&mut reader)
        }
        [b'G', b'I'] => gif(&mut reader),
        [b'R', b'I'] => webp(&mut reader),
        _ => None,
    }
}

fn pair(width: impl Into<u64>, height: impl Into<u64>) -> Option<(u64, u64)> {
    Some((width.into(), height.into()))
}

fn jpeg(reader: &mut Reader) -> Option<(u64, u64)> {
    loop {
        let [0xff] = reader.bytes()? else {
            return None;
        };
        let mut marker = 0xff;
        while marker == 0xff {
            [marker] = reader.bytes()?;
        }
        match marker {
            0xc0..=0xcf if !matches!(marker, 0xc4 | 0xc8 | 0xcc) => {
                let [_, _, _, h0, h1, w0, w1] = reader.bytes()?;
                return pair(u16::from_be_bytes([w0, w1]), u16::from_be_bytes([h0, h1]));
            }
            0x01 | 0xd0..=0xd7 => {}
            0x00 | 0xd8..=0xda => return None,
            _ => {
                let length = u16::from_be_bytes(reader.bytes()?);
                reader.skip(usize::from(length.checked_sub(2)?))?;
            }
        }
    }
}

fn bmp(reader: &mut Reader) -> Option<(u64, u64)> {
    reader.skip(12)?;
    let header = u32::from_le_bytes(reader.bytes()?);
    if header == 12 {
        let width = u16::from_le_bytes(reader.bytes()?);
        let height = u16::from_le_bytes(reader.bytes()?);
        return pair(width, height);
    }
    let width = i32::from_le_bytes(reader.bytes()?);
    let height = i32::from_le_bytes(reader.bytes()?);
    pair(u32::try_from(width).ok()?, height.unsigned_abs())
}

fn gif(reader: &mut Reader) -> Option<(u64, u64)> {
    let [b'F', b'8', b'7' | b'9', b'a', w0, w1, h0, h1, packed, _, _] = reader.bytes()? else {
        return None;
    };
    if packed & 0x80 != 0 {
        reader.skip(3 << ((packed & 7) + 1))?;
    }
    loop {
        match reader.bytes()? {
            [0x21] => {
                reader.skip(1)?;
                loop {
                    let [size] = reader.bytes()?;
                    if size == 0 {
                        break;
                    }
                    reader.skip(usize::from(size))?;
                }
            }
            [0x2c] => {
                let [l0, l1, t0, t1, fw0, fw1, fh0, fh1] = reader.bytes()?;
                let reach = |start: [u8; 2], length: [u8; 2]| {
                    u32::from(u16::from_le_bytes(start)) + u32::from(u16::from_le_bytes(length))
                };
                return pair(
                    reach([l0, l1], [fw0, fw1]).max(u32::from(u16::from_le_bytes([w0, w1]))),
                    reach([t0, t1], [fh0, fh1]).max(u32::from(u16::from_le_bytes([h0, h1]))),
                );
            }
            _ => return None,
        }
    }
}

fn webp(reader: &mut Reader) -> Option<(u64, u64)> {
    let [b'F', b'F', _, _, _, _, b'W', b'E', b'B', b'P'] = reader.bytes()? else {
        return None;
    };
    let chunk: [u8; 4] = reader.bytes()?;
    reader.skip(4)?;
    match &chunk {
        b"VP8 " => {
            let [_, _, _, 0x9d, 0x01, 0x2a, w0, w1, h0, h1] = reader.bytes()? else {
                return None;
            };
            pair(
                u16::from_le_bytes([w0, w1]) & 0x3fff,
                u16::from_le_bytes([h0, h1]) & 0x3fff,
            )
        }
        b"VP8L" => {
            let [0x2f, b0, b1, b2, b3] = reader.bytes()? else {
                return None;
            };
            let bits = u32::from_le_bytes([b0, b1, b2, b3]);
            pair((bits & 0x3fff) + 1, (bits >> 14 & 0x3fff) + 1)
        }
        b"VP8X" => {
            let [_, _, _, _, w0, w1, w2, h0, h1, h2] = reader.bytes()?;
            pair(
                u32::from_le_bytes([w0, w1, w2, 0]) + 1,
                u32::from_le_bytes([h0, h1, h2, 0]) + 1,
            )
        }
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

    fn skip(&mut self, count: usize) -> Option<()> {
        for _ in 0..count {
            self.0.next()?;
        }
        Some(())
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
            self.group = ((self.group << 6) + value) & 0xffff;
            self.bits += 6;
        }
        self.bits -= 8;
        u8::try_from(self.group >> self.bits & 0xff).ok()
    }
}
