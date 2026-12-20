use skia_safe::{
    RSXform, TextBlob,
    textlayout::{FontCollection, TextStyle},
};

use crate::{
    shaping::{LineCursor, Shaped, shape_line, utf16_len},
    text::TextSpec,
    vertical::{Geometry, Placer},
};

fn is_sideways(character: char) -> bool {
    matches!(character, '\0'..='\u{10FF}')
}

fn spans_of<'a>(
    line: &str,
    (upright, sideways): (&'a TextStyle, &'a TextStyle),
) -> Vec<(usize, &'a TextStyle)> {
    let mut spans = Vec::new();
    let mut start = 0;
    while let Some(first) = line[start..].chars().next() {
        let kind = is_sideways(first);
        let end = line[start..]
            .find(|character| is_sideways(character) != kind)
            .map_or(line.len(), |length| start + length);
        spans.push((end, if kind { sideways } else { upright }));
        start = end;
    }
    spans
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
        let shaped = shape_line(
            line,
            &spans_of(line, (&upright, &sideways)),
            &upright,
            collection,
        );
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
