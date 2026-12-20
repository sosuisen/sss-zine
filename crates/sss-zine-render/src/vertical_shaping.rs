use skia_safe::{
    BlurStyle, Canvas, Font, GlyphId, MaskFilter, Paint, Point, RSXform, TextBlob,
    textlayout::{
        FontCollection, Paragraph, ParagraphBuilder, ParagraphStyle, RectHeightStyle,
        RectWidthStyle, TextStyle, paragraph::VisitorInfo,
    },
};

use crate::{
    text::TextSpec,
    vertical::{Geometry, Placer},
};

fn is_sideways(character: char) -> bool {
    matches!(character, '\0'..='\u{10FF}')
}

struct Shaped {
    font: Font,
    glyphs: Vec<GlyphId>,
    starts: Vec<u32>,
    xs: Vec<f32>,
    advances: Vec<f32>,
}

struct ShapedLine {
    pitch: f32,
    runs: Vec<Shaped>,
    trailing: Vec<(usize, f32)>,
}

fn advances_of(info: &VisitorInfo) -> (Vec<f32>, Vec<f32>) {
    let xs: Vec<f32> = info.positions().iter().map(|point| point.x).collect();
    let first = xs.first().copied().unwrap_or(0.);
    let ends = xs.iter().skip(1).copied().chain([first + info.advance_x()]);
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

fn shape_line(
    line: &str,
    (upright, sideways): (&TextStyle, &TextStyle),
    collection: &FontCollection,
) -> ShapedLine {
    let mut paragraph_style = ParagraphStyle::new();
    paragraph_style.set_text_style(upright);
    let mut builder = ParagraphBuilder::new(&paragraph_style, collection.clone());
    let mut rest = line;
    while let Some(first) = rest.chars().next() {
        let kind = is_sideways(first);
        let end = rest
            .find(|character| is_sideways(character) != kind)
            .unwrap_or(rest.len());
        builder.push_style(if kind { sideways } else { upright });
        builder.add_text(&rest[..end]);
        builder.pop();
        rest = &rest[end..];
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
                advances,
            });
        }
    });
    let covered = runs
        .iter()
        .flat_map(|run| run.starts.iter().take(run.glyphs.len()))
        .map(|start| {
            let start = *start as usize;
            start + line[start..].chars().next().map_or(0, char::len_utf8)
        })
        .max()
        .unwrap_or(0);
    let trailing = trailing_widths(line, covered, &paragraph);
    ShapedLine {
        pitch: paragraph.height(),
        runs,
        trailing,
    }
}

struct Attached {
    place: RSXform,
    x: f32,
}

fn shifted(base: &Attached, x: f32) -> RSXform {
    let offset = x - base.x;
    RSXform::new(
        base.place.scos,
        base.place.ssin,
        (
            base.place.tx + offset * base.place.scos,
            base.place.ty + offset * base.place.ssin,
        ),
    )
}

struct LineCursor<'a> {
    line: &'a str,
    line_start: usize,
    utf16_at: Vec<usize>,
}

impl<'a> LineCursor<'a> {
    fn new(line: &'a str, line_start: usize) -> Self {
        let mut utf16_at = vec![0; line.len() + 1];
        for (start, character) in line.char_indices() {
            let end = start + character.len_utf8();
            utf16_at[end] = utf16_at[start] + character.len_utf16();
        }
        Self {
            line,
            line_start,
            utf16_at,
        }
    }

    fn index_of(&self, start: usize) -> usize {
        self.line_start + self.utf16_at[start]
    }
}

fn place_run(
    run: &Shaped,
    placer: &mut Placer,
    cursor: &LineCursor,
    base: &mut Option<Attached>,
) -> Option<TextBlob> {
    let mut widths = vec![0.; run.glyphs.len()];
    run.font.get_widths(&run.glyphs, &mut widths);
    let places: Vec<RSXform> = (0..run.glyphs.len())
        .map(|glyph| {
            let start = (run.starts[glyph] as usize).min(cursor.line.len());
            let x = run.xs[glyph];
            let character = cursor.line[start..].chars().next();
            let is_zero_width =
                run.advances[glyph].abs() < 0.01 && !character.is_some_and(char::is_whitespace);
            if let Some(attached) = base.as_ref().filter(|_| is_zero_width) {
                return shifted(attached, x);
            }
            let index = cursor.index_of(start);
            let place = placer.place(widths[glyph], character.is_some_and(is_sideways), index);
            *base = Some(Attached { place, x });
            place
        })
        .collect();
    TextBlob::from_rsxform(run.glyphs.as_slice(), places.as_slice(), &run.font)
}

pub(crate) fn lay_out(
    spec: &TextSpec,
    collection: &FontCollection,
    fallback_families: &[String],
) -> (Vec<TextBlob>, Geometry) {
    let em = spec.font_size;
    let sideways = spec.text_style(fallback_families);
    let mut upright = sideways.clone();
    upright.add_font_feature("vert", 1);
    let mut placer = Placer::new(em, spec.letter_spacing, spec.frame);
    let mut blobs = Vec::new();
    let mut line_start = 0;
    for line in spec.text.split('\n') {
        let shaped = shape_line(line, (&upright, &sideways), collection);
        placer.start_line(
            line_start,
            spec.line_height.map_or(shaped.pitch, |height| em * height),
        );
        let cursor = LineCursor::new(line, line_start);
        let mut base = None;
        for run in &shaped.runs {
            blobs.extend(place_run(run, &mut placer, &cursor, &mut base));
        }
        for (start, width) in shaped.trailing {
            let character = line[start..].chars().next();
            let index = cursor.index_of(start);
            placer.place(width, character.is_some_and(is_sideways), index);
        }
        line_start += utf16_len(line);
        placer.end_line(line_start);
        line_start += 1;
    }
    (blobs, placer.geometry)
}

fn utf16_len(text: &str) -> usize {
    text.encode_utf16().count()
}

fn paint_blobs(canvas: &Canvas, blobs: &[TextBlob], origin: Point, paint: &Paint) {
    for blob in blobs {
        canvas.draw_text_blob(blob, origin, paint);
    }
}

fn fill_paint(color: skia_safe::Color) -> Paint {
    let mut paint = Paint::default();
    paint.set_anti_alias(true);
    paint.set_color(color);
    paint
}

pub(crate) fn paint(canvas: &Canvas, blobs: &[TextBlob], origin: Point, spec: &TextSpec) {
    if let Some(shadow) = spec.shadow {
        let mut paint = fill_paint(shadow.color);
        if shadow.blur_sigma > 0. {
            paint.set_mask_filter(MaskFilter::blur(
                BlurStyle::Normal,
                shadow.blur_sigma,
                false,
            ));
        }
        paint_blobs(canvas, blobs, origin + Point::from(shadow.offset), &paint);
    }
    paint_blobs(canvas, blobs, origin, &fill_paint(spec.color));
}
