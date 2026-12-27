use skia_safe::{
    Canvas, Color, FontStyle, Point, TextBlob,
    font_style::{Slant, Weight, Width},
    textlayout::{FontCollection, TextStyle},
};
use sss_zine_document::{TextAlign, TextObject, WritingMode};

use crate::{
    geometry::Geometry,
    horizontal,
    links::{self, Link},
    shaping, vertical_shaping,
};

#[derive(Clone, Copy, PartialEq, Debug)]
pub(crate) struct Shadow {
    pub(crate) color: Color,
    pub(crate) offset: (f32, f32),
    pub(crate) blur_sigma: f32,
}

#[derive(Clone, PartialEq, Debug)]
pub(crate) struct TextSpec {
    pub(crate) text: String,
    font_family: Option<String>,
    pub(crate) font_size: f32,
    pub(crate) color: Color,
    is_bold: bool,
    is_italic: bool,
    pub(crate) letter_spacing: f32,
    pub(crate) line_height: Option<f32>,
    pub(crate) shadow: Option<Shadow>,
    pub(crate) frame: (f32, f32),
    pub(crate) align: TextAlign,
    mode: WritingMode,
}

impl TextSpec {
    pub(crate) fn of(object: &TextObject, scale: f32) -> Self {
        let font_size = object.font_size() as f32 * scale;
        let color = object.color();
        Self {
            text: object.text().to_owned(),
            font_family: object.font_family().map(str::to_owned),
            font_size,
            color: Color::from_rgb(color.red(), color.green(), color.blue()),
            is_bold: object.is_bold(),
            is_italic: object.is_italic(),
            letter_spacing: font_size * object.letter_spacing().get() as f32 / 100.,
            line_height: object
                .line_height()
                .get()
                .map(|percent| percent as f32 / 100.),
            shadow: shadow_of(object, font_size),
            frame: (
                object.width() as f32 * scale,
                object.height() as f32 * scale,
            ),
            align: object.align(),
            mode: object.writing_mode(),
        }
    }

    pub(crate) fn align_share(&self) -> f32 {
        match self.align {
            TextAlign::Center => 0.5,
            TextAlign::Right => 1.,
            TextAlign::Left | TextAlign::Justify | TextAlign::JustifyAll => 0.,
        }
    }

    pub(crate) fn text_style(&self, fallback_families: &[String]) -> TextStyle {
        let mut style = TextStyle::new();
        let mut names: Vec<&str> = self.font_family.iter().map(String::as_str).collect();
        names.extend(fallback_families.iter().map(String::as_str));
        style.set_font_families(&names);
        style.set_font_size(self.font_size);
        style.set_font_style(FontStyle::new(
            if self.is_bold {
                Weight::BOLD
            } else {
                Weight::NORMAL
            },
            Width::NORMAL,
            if self.is_italic {
                Slant::Italic
            } else {
                Slant::Upright
            },
        ));
        if self.letter_spacing != 0. {
            style.add_font_feature("liga", 0);
        }
        style
    }
}

fn shadow_of(object: &TextObject, font_size: f32) -> Option<Shadow> {
    let shadow = object.shadow();
    let percent = |value: i32| value as f32 * font_size / 100.;
    let color = shadow.color();
    shadow.is_on().then(|| Shadow {
        color: Color::from_rgb(color.red(), color.green(), color.blue()),
        offset: (percent(shadow.x().get()), percent(shadow.y().get())),
        blur_sigma: shadow.blur().get() as f32 * font_size / 100. / 2.,
    })
}

/// The characters of a text object, placed in its frame and ready to be drawn.
///
/// [`Resources::text_layout`](crate::Resources::text_layout) makes it.
pub struct TextLayout {
    spec: TextSpec,
    blobs: Vec<TextBlob>,
    geometry: Geometry,
    links: Vec<Link>,
}

impl TextLayout {
    pub(crate) fn new(
        spec: TextSpec,
        font_family: Option<&str>,
        fonts: &FontCollection,
        fallback_families: &[String],
    ) -> Self {
        let drawn = TextSpec {
            font_family: font_family.map(str::to_owned),
            ..spec.clone()
        };
        let (blobs, geometry) = match spec.mode {
            WritingMode::HorizontalTb => horizontal::lay_out(&drawn, fonts, fallback_families),
            WritingMode::VerticalRl => vertical_shaping::lay_out(&drawn, fonts, fallback_families),
        };
        let links = links::links_of(&spec.text, &geometry);
        Self {
            spec,
            blobs,
            geometry,
            links,
        }
    }

    pub(crate) fn is_of(&self, spec: &TextSpec) -> bool {
        self.spec == *spec
    }

    /// Returns the height that the characters take, in pixels of the canvas.
    ///
    /// For a horizontal text, it is the height of all the lines. It can be larger or smaller
    /// than the height of the frame. For a vertical text, it is the height of the frame.
    pub fn height(&self) -> f32 {
        match self.spec.mode {
            WritingMode::HorizontalTb => self.geometry.extent(),
            WritingMode::VerticalRl => self.spec.frame.1,
        }
    }

    /// Returns the boxes of the characters and of the lines of the text.
    pub fn geometry(&self) -> &Geometry {
        &self.geometry
    }

    /// Draws the characters and their shadow, with the top left corner of the frame at `origin`.
    ///
    /// It does not turn or mirror the characters, and it draws them fully opaque.
    /// [`draw_object`](crate::draw_object) does the rest.
    ///
    /// It also tells the canvas where the URLs of the text are. The canvas of a PDF makes
    /// links of them, as [`render_sheet_pdf`](crate::render_sheet_pdf) tells. A canvas of pixels
    /// does nothing with them.
    pub fn draw(&self, canvas: &Canvas, origin: (f32, f32)) {
        let origin = Point::from(origin);
        shaping::paint(canvas, &self.blobs, origin, &self.spec);
        links::annotate(canvas, &self.links, origin);
    }
}
