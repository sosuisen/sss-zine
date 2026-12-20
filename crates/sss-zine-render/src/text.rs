use skia_safe::{
    Canvas, Color, FontStyle, Point, TextBlob,
    font_style::{Slant, Weight, Width},
    textlayout::{
        FontCollection, Paragraph, ParagraphBuilder, ParagraphStyle, TextAlign as SkTextAlign,
        TextShadow as SkTextShadow, TextStyle,
    },
};
use sss_zine_document::{TextAlign, TextObject, WritingMode};

use crate::{vertical::Geometry, vertical_shaping};

const WRAP_SLACK: f32 = 1.;

#[derive(Clone, Copy, PartialEq, Debug)]
pub(crate) struct Shadow {
    pub(crate) color: Color,
    pub(crate) offset: (f32, f32),
    pub(crate) blur_sigma: f32,
}

#[derive(Clone, PartialEq, Debug)]
pub(crate) struct TextSpec {
    pub(crate) text: String,
    pub(crate) font_family: Option<String>,
    pub(crate) font_size: f32,
    pub(crate) color: Color,
    pub(crate) is_bold: bool,
    pub(crate) is_italic: bool,
    pub(crate) letter_spacing: f32,
    pub(crate) line_height: Option<f32>,
    pub(crate) shadow: Option<Shadow>,
    pub(crate) frame: (f32, f32),
    align: TextAlign,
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

enum Laid {
    Horizontal(Paragraph),
    Vertical {
        blobs: Vec<TextBlob>,
        geometry: Geometry,
    },
}

/// The characters of a text object, placed in its frame and ready to be drawn.
///
/// [`Resources::text_layout`](crate::Resources::text_layout) makes it.
pub struct TextLayout {
    spec: TextSpec,
    laid: Laid,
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
        let laid = match spec.mode {
            WritingMode::HorizontalTb => {
                Laid::Horizontal(horizontal_paragraph(&drawn, fonts, fallback_families))
            }
            WritingMode::VerticalRl => {
                let (blobs, geometry) = vertical_shaping::lay_out(&drawn, fonts, fallback_families);
                Laid::Vertical { blobs, geometry }
            }
        };
        Self { spec, laid }
    }

    pub(crate) fn is_of(&self, spec: &TextSpec) -> bool {
        self.spec == *spec
    }

    /// Returns the height that the characters take, in pixels of the canvas.
    ///
    /// For a horizontal text, it is the height of all the lines. It can be larger or smaller
    /// than the height of the frame. For a vertical text, it is the height of the frame.
    pub fn height(&self) -> f32 {
        match &self.laid {
            Laid::Horizontal(paragraph) => paragraph.height(),
            Laid::Vertical { .. } => self.spec.frame.1,
        }
    }

    /// Returns the boxes of the characters and of the columns of a vertical text.
    ///
    /// Returns [`None`] for a horizontal text.
    pub fn vertical(&self) -> Option<&Geometry> {
        match &self.laid {
            Laid::Horizontal(_) => None,
            Laid::Vertical { geometry, .. } => Some(geometry),
        }
    }

    /// Draws the characters and their shadow, with the top left corner of the frame at `origin`.
    ///
    /// It does not turn or mirror the characters, and it draws them fully opaque.
    /// [`draw_object`](crate::draw_object) does the rest.
    pub fn draw(&self, canvas: &Canvas, origin: (f32, f32)) {
        match &self.laid {
            Laid::Horizontal(paragraph) => {
                let count = canvas.save();
                canvas.translate(origin);
                paragraph.paint(canvas, (0., 0.));
                canvas.restore_to_count(count);
            }
            Laid::Vertical { blobs, .. } => {
                vertical_shaping::paint(canvas, blobs, Point::from(origin), &self.spec);
            }
        }
    }
}

fn horizontal_paragraph(
    spec: &TextSpec,
    fonts: &FontCollection,
    fallback_families: &[String],
) -> Paragraph {
    let mut style = spec.text_style(fallback_families);
    style.set_color(spec.color);
    style.set_letter_spacing(spec.letter_spacing);
    if let Some(line_height) = spec.line_height {
        style.set_height_override(true);
        style.set_height(line_height);
    }
    if let Some(shadow) = spec.shadow {
        style.add_shadow(SkTextShadow::new(
            shadow.color,
            Point::from(shadow.offset),
            f64::from(shadow.blur_sigma),
        ));
    }
    let mut paragraph_style = ParagraphStyle::default();
    paragraph_style.set_text_style(&style);
    paragraph_style.set_text_align(match spec.align {
        TextAlign::Left => SkTextAlign::Left,
        TextAlign::Center => SkTextAlign::Center,
        TextAlign::Right => SkTextAlign::Right,
        TextAlign::Justify => SkTextAlign::Justify,
    });
    let mut builder = ParagraphBuilder::new(&paragraph_style, fonts.clone());
    builder.push_style(&style);
    builder.add_text(&spec.text);
    let mut paragraph = builder.build();
    paragraph.layout(spec.frame.0 + WRAP_SLACK);
    paragraph
}
