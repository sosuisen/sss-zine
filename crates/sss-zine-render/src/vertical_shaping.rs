use skia_safe::{
    RSXform, TextBlob,
    textlayout::{FontCollection, TextStyle},
};

use crate::{
    line_break::{Unit, break_lines, is_kept_together},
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

struct Cell {
    start: usize,
    width: f32,
    is_sideways: bool,
}

impl Cell {
    fn of(line: &str, start: usize, width: f32) -> Self {
        Self {
            start,
            width,
            is_sideways: line[start..].chars().next().is_some_and(is_sideways),
        }
    }
}

fn cells_of(run: &Shaped, line: &str, has_base: &mut bool) -> Vec<Option<Cell>> {
    let mut widths = vec![0.; run.glyphs.len()];
    run.font.get_widths(&run.glyphs, &mut widths);
    (0..run.glyphs.len())
        .map(|glyph| {
            let start = (run.starts[glyph] as usize).min(line.len());
            let character = line[start..].chars().next();
            let is_zero_width =
                run.advances[glyph].abs() < 0.01 && !character.is_some_and(char::is_whitespace);
            if *has_base && is_zero_width {
                return None;
            }
            *has_base = true;
            Some(Cell::of(line, start, widths[glyph]))
        })
        .collect()
}

fn column_starts(cells: &[&Cell], line: &str, spec: &TextSpec) -> Vec<bool> {
    let units: Vec<Unit> = cells
        .iter()
        .map(|cell| {
            let extent = if cell.is_sideways {
                cell.width
            } else {
                spec.font_size
            };
            let previous = line[..cell.start].chars().next_back();
            let next = line[cell.start..].chars().next();
            Unit {
                extent,
                step: extent + spec.letter_spacing,
                is_space: false,
                breaks_before: !previous
                    .zip(next)
                    .is_some_and(|(previous, next)| is_kept_together(previous, next)),
                sticks_before: false,
                blank: None,
            }
        })
        .collect();
    let mut starts = vec![false; cells.len()];
    for column in break_lines(&units, spec.frame.1).ranges.iter().skip(1) {
        starts[column.start] = true;
    }
    starts
}

fn place_run(
    run: &Shaped,
    cells: &[Option<Cell>],
    placer: &mut Placer,
    cursor: &LineCursor,
    base: &mut Option<Attached>,
    starts: &mut impl Iterator<Item = bool>,
) -> Option<TextBlob> {
    let places: Vec<RSXform> = cells
        .iter()
        .enumerate()
        .filter_map(|(glyph, cell)| {
            let x = run.xs[glyph];
            let Some(cell) = cell else {
                return base.as_ref().map(|attached| shifted(attached, x));
            };
            let place = placer.place(
                cell.width,
                cell.is_sideways,
                cursor.index_of(cell.start),
                starts.next().unwrap_or(false),
            );
            *base = Some(Attached { place, x });
            Some(place)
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
    let mut placer = Placer::new(em, spec.letter_spacing, spec.frame.0);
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
        let mut has_base = false;
        let run_cells: Vec<Vec<Option<Cell>>> = shaped
            .runs
            .iter()
            .map(|run| cells_of(run, line, &mut has_base))
            .collect();
        let trailing: Vec<Cell> = shaped
            .trailing
            .iter()
            .map(|(start, width)| Cell::of(line, *start, *width))
            .collect();
        let cells: Vec<&Cell> = run_cells
            .iter()
            .flatten()
            .flatten()
            .chain(&trailing)
            .collect();
        let mut starts = column_starts(&cells, line, spec).into_iter();
        let mut base = None;
        for (run, cells) in shaped.runs.iter().zip(&run_cells) {
            blobs.extend(place_run(
                run,
                cells,
                &mut placer,
                &cursor,
                &mut base,
                &mut starts,
            ));
        }
        for cell in &trailing {
            placer.place(
                cell.width,
                cell.is_sideways,
                cursor.index_of(cell.start),
                starts.next().unwrap_or(false),
            );
        }
        line_start += utf16_len(line);
        placer.end_line(line_start);
        line_start += 1;
    }
    (blobs, placer.geometry)
}
