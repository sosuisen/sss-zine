use freya::prelude::Color;

/// A color of hue, saturation and value.
///
/// The hue is in degrees, from 0 up to 360. The saturation and the value are from 0 to 1.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Hsv {
    hue: f32,
    saturation: f32,
    value: f32,
}

impl Hsv {
    /// Makes the color of the given hue, saturation and value.
    ///
    /// The hue goes round every 360 degrees. The saturation and the value are clamped to 0 to 1.
    pub fn new(hue: f32, saturation: f32, value: f32) -> Self {
        Self {
            hue: hue.rem_euclid(360.),
            saturation: saturation.clamp(0., 1.),
            value: value.clamp(0., 1.),
        }
    }

    /// Returns the hue, saturation and value of the given color.
    ///
    /// A grey has the hue 0.
    ///
    /// The alpha of the color is ignored.
    pub fn of(rgb: Color) -> Self {
        let [red, green, blue] =
            [rgb.r(), rgb.g(), rgb.b()].map(|channel| f32::from(channel) / 255.);
        let max = red.max(green).max(blue);
        let min = red.min(green).min(blue);
        let range = max - min;
        let hue = if range == 0. {
            0.
        } else if max == red {
            60. * ((green - blue) / range)
        } else if max == green {
            60. * ((blue - red) / range + 2.)
        } else {
            60. * ((red - green) / range + 4.)
        };
        let saturation = if max == 0. { 0. } else { range / max };
        Self::new(hue, saturation, max)
    }

    /// Returns the hue in degrees.
    pub fn hue(self) -> f32 {
        self.hue
    }

    /// Returns the saturation.
    pub fn saturation(self) -> f32 {
        self.saturation
    }

    /// Returns the value.
    pub fn value(self) -> f32 {
        self.value
    }

    /// Returns the opaque color of red, green and blue.
    pub fn to_rgb(self) -> Color {
        let chroma = self.value * self.saturation;
        let sector = self.hue / 60.;
        let second = chroma * (1. - (sector.rem_euclid(2.) - 1.).abs());
        let (red, green, blue) = match sector as u8 {
            0 => (chroma, second, 0.),
            1 => (second, chroma, 0.),
            2 => (0., chroma, second),
            3 => (0., second, chroma),
            4 => (second, 0., chroma),
            _ => (chroma, 0., second),
        };
        let lift = self.value - chroma;
        let [red, green, blue] =
            [red, green, blue].map(|channel| ((channel + lift) * 255.).round() as u8);
        Color::from_rgb(red, green, blue)
    }
}
