use skia_safe::{
    BlurStyle, Canvas, Color, Font, FontHinting, GlyphId, MaskFilter, Paint, Point, Rect, TextBlob,
    textlayout::{
        FontCollection, Paragraph, ParagraphBuilder, ParagraphStyle, RectHeightStyle,
        RectWidthStyle, TextStyle, paragraph::VisitorInfo,
    },
};

use unicode_segmentation::UnicodeSegmentation;

use crate::text::TextSpec;

pub(crate) struct Shaped {
    pub(crate) font: Font,
    pub(crate) glyphs: Vec<GlyphId>,
    pub(crate) starts: Vec<u32>,
    pub(crate) xs: Vec<f32>,
    pub(crate) ys: Vec<f32>,
    pub(crate) advances: Vec<f32>,
    pub(crate) left: f32,
    pub(crate) right: f32,
}

impl Shaped {
    pub(crate) fn bounds_of(&self, glyph: usize) -> Rect {
        let size = self.font.size();
        let units = self
            .font
            .typeface()
            .units_per_em()
            .and_then(|units| u16::try_from(units).ok())
            .map_or(size, f32::from);
        let Some(mut outline_font) = self.font.with_size(units) else {
            return Rect::default();
        };
        outline_font
            .set_hinting(FontHinting::None)
            .set_subpixel(true)
            .set_linear_metrics(true);
        let Some(path) = outline_font.get_path(self.glyphs[glyph]) else {
            return Rect::default();
        };
        let outline = path.compute_tight_bounds();
        let scale = if units > 0. { size / units } else { 0. };
        Rect::new(
            outline.left * scale,
            outline.top * scale,
            outline.right * scale,
            outline.bottom * scale,
        )
    }
}

pub(crate) struct ShapedLine {
    pub(crate) pitch: f32,
    pub(crate) runs: Vec<Shaped>,
    pub(crate) trailing: Vec<(usize, f32)>,
}

fn advances_of(info: &VisitorInfo) -> (Vec<f32>, Vec<f32>) {
    let xs: Vec<f32> = info.positions().iter().map(|point| point.x).collect();
    let end = info.advance_x() - info.origin().x;
    let ends = xs.iter().skip(1).copied().chain([end]);
    let advances = xs.iter().zip(ends).map(|(x, end)| end - x).collect();
    (xs, advances)
}

fn trailing_widths(line: &str, covered: usize, paragraph: &Paragraph) -> Vec<(usize, f32)> {
    line.char_indices()
        .filter(|(start, _)| *start >= covered)
        .map(|(start, character)| {
            let from = utf16_len(&line[..start]);
            let to = from + character.len_utf16();
            let width = paragraph
                .get_rects_for_range(from..to, RectHeightStyle::Tight, RectWidthStyle::Tight)
                .iter()
                .map(|text_box| text_box.rect.width())
                .sum();
            (start, width)
        })
        .collect()
}

pub(crate) fn shape_line(
    line: &str,
    spans: &[(usize, &TextStyle)],
    default: &TextStyle,
    collection: &FontCollection,
) -> ShapedLine {
    let mut paragraph_style = ParagraphStyle::new();
    paragraph_style.set_text_style(default);
    let mut builder = ParagraphBuilder::new(&paragraph_style, collection.clone());
    let mut start = 0;
    for (end, style) in spans {
        builder.push_style(style);
        builder.add_text(&line[start..*end]);
        builder.pop();
        start = *end;
    }
    let mut paragraph = builder.build();
    paragraph.layout(f32::MAX);
    let mut runs = Vec::new();
    paragraph.visit(|_, info| {
        if let Some(info) = info {
            let (xs, advances) = advances_of(info);
            runs.push(Shaped {
                font: info.font().clone(),
                glyphs: info.glyphs().to_vec(),
                starts: info.utf8_starts().to_vec(),
                xs,
                ys: info.positions().iter().map(|point| point.y).collect(),
                advances,
                left: info.origin().x,
                right: info.advance_x(),
            });
        }
    });
    let covered = runs
        .iter()
        .flat_map(|run| run.starts.iter().take(run.glyphs.len()))
        .map(|start| *start as usize)
        .max()
        .map_or(0, |start| {
            line[start..]
                .char_indices()
                .skip(1)
                .find(|(_, character)| character.is_whitespace())
                .map_or(line.len(), |(length, _)| start + length)
        });
    let trailing = trailing_widths(line, covered, &paragraph);
    ShapedLine {
        pitch: paragraph.height(),
        runs,
        trailing,
    }
}

pub(crate) struct LineCursor<'a> {
    pub(crate) line: &'a str,
    line_start: usize,
    utf16_at: Vec<usize>,
    character_starts: Vec<usize>,
}

impl<'a> LineCursor<'a> {
    pub(crate) fn new(line: &'a str, line_start: usize) -> Self {
        let mut utf16_at = vec![0; line.len() + 1];
        for (start, character) in line.char_indices() {
            let end = start + character.len_utf8();
            utf16_at[end] = utf16_at[start] + character.len_utf16();
        }
        let character_starts = line
            .grapheme_indices(true)
            .map(|(start, _)| line_start + utf16_at[start])
            .collect();
        Self {
            line,
            line_start,
            utf16_at,
            character_starts,
        }
    }

    pub(crate) fn character_starts(&self) -> &[usize] {
        &self.character_starts
    }

    pub(crate) fn is_character_start(&self, start: usize) -> bool {
        self.character_starts
            .binary_search(&self.index_of(start))
            .is_ok()
    }

    pub(crate) fn index_of(&self, start: usize) -> usize {
        self.line_start + self.utf16_at[start]
    }
}

fn is_line_break(character: char) -> bool {
    matches!(
        character,
        '\n' | '\r' | '\u{b}' | '\u{c}' | '\u{85}' | '\u{2028}' | '\u{2029}'
    )
}

pub(crate) fn hard_lines(text: &str) -> Vec<(&str, usize)> {
    let mut lines = Vec::new();
    let (mut start, mut start_index, mut index) = (0, 0, 0);
    let mut characters = text.char_indices().peekable();
    while let Some((at, character)) = characters.next() {
        index += character.len_utf16();
        if !is_line_break(character) {
            continue;
        }
        lines.push((&text[start..at], start_index));
        let follows = character == '\r' && characters.next_if(|next| next.1 == '\n').is_some();
        index += usize::from(follows);
        start = at + character.len_utf8() + usize::from(follows);
        start_index = index;
    }
    lines.push((&text[start..], start_index));
    lines
}

pub(crate) fn utf16_len(text: &str) -> usize {
    text.encode_utf16().count()
}

fn paint_blobs(canvas: &Canvas, blobs: &[TextBlob], origin: Point, paint: &Paint) {
    for blob in blobs {
        canvas.draw_text_blob(blob, origin, paint);
    }
}

fn fill_paint(color: Color) -> Paint {
    let mut paint = Paint::default();
    paint.set_anti_alias(true);
    paint.set_color(color);
    paint
}

pub(crate) fn paint(canvas: &Canvas, blobs: &[TextBlob], origin: Point, spec: &TextSpec) {
    if let Some(shadow) = spec.shadow {
        let mut paint = fill_paint(shadow.color);
        paint.set_mask_filter(MaskFilter::blur(
            BlurStyle::Normal,
            shadow.blur_sigma,
            false,
        ));
        paint_blobs(canvas, blobs, origin + Point::from(shadow.offset), &paint);
    }
    paint_blobs(canvas, blobs, origin, &fill_paint(spec.color));
}
