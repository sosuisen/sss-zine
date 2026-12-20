use freya::prelude::Color;
use sss_zine_document::RgbColor;

pub(crate) fn color_of(rgb: RgbColor) -> Color {
    Color::from_rgb(rgb.red(), rgb.green(), rgb.blue())
}

pub(crate) fn rgb_of(color: Color) -> RgbColor {
    RgbColor::new(color.r(), color.g(), color.b())
}
