use skia_safe::{
    RSXform, Rect, TextBlob,
    textlayout::{FontCollection, TextStyle},
};

use sss_zine_document::TextAlign;

use crate::{
    geometry::{Geometry, split_by_characters},
    line_break::{Blank, Room, Unit, blank_side, break_lines, extent_of},
    shaping::{LineCursor, Shaped, hard_lines, shape_line, utf16_len},
    text::TextSpec,
    vertical::{BASELINE_FROM_TOP, Placer, Step},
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
    blank: Option<(Blank, f32)>,
}

impl Cell {
    fn of(line: &str, start: usize, width: f32) -> Self {
        Self {
            start,
            width,
            is_sideways: line[start..].chars().next().is_some_and(is_sideways),
            blank: None,
        }
    }
}

fn blank_of(run: &Shaped, glyph: usize, character: Option<char>) -> Option<(Blank, f32)> {
    let side = blank_side(character?)?;
    let em = run.font.size();
    let mut bounds = [Rect::default()];
    run.font
        .get_bounds(&run.glyphs[glyph..=glyph], &mut bounds, None);
    let baseline = em * BASELINE_FROM_TOP;
    let (before, after) = (baseline + bounds[0].top, em - baseline - bounds[0].bottom);
    Some((side, side.room(before, after, em)))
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
            let cell = Cell::of(line, start, widths[glyph]);
            Some(Cell {
                blank: (!cell.is_sideways)
                    .then(|| blank_of(run, glyph, character))
                    .flatten(),
                ..cell
            })
        })
        .collect()
}

fn aligned_start(spec: &TextSpec, extent: f32) -> f32 {
    let room = (spec.frame.1 - extent).max(0.);
    match spec.align {
        TextAlign::Center => room / 2.,
        TextAlign::Right => room,
        TextAlign::Left | TextAlign::Justify => 0.,
    }
}

fn steps_of(cells: &[&Cell], cursor: &LineCursor, spec: &TextSpec) -> Vec<Step> {
    let line = cursor.line;
    let units: Vec<Unit> = cells
        .iter()
        .enumerate()
        .map(|(index, cell)| {
            let extent = if cell.is_sideways {
                cell.width
            } else {
                spec.font_size
            };
            let next = line[cell.start..].chars().next();
            Unit::new(
                &line[..cell.start],
                next,
                (
                    extent + spec.letter_spacing,
                    next.is_some_and(char::is_whitespace),
                ),
                cell.blank,
            )
            .joined_if(
                !cursor.is_character_start(cell.start)
                    || (index > 0 && cells[index - 1].start == cell.start),
            )
        })
        .collect();
    let room = Room {
        wrap: spec.frame.1,
        edge: spec.frame.1,
        em: spec.font_size,
        is_justified: spec.align == TextAlign::Justify,
    };
    let mut broken = break_lines(&units, room);
    for column in &broken.ranges {
        let extent = extent_of(&units[column.clone()], &broken.squeezes[column.clone()]);
        if let Some(first) = broken.widenings.get_mut(column.start) {
            *first += aligned_start(spec, extent) + spec.letter_spacing / 2.;
        }
    }
    let mut steps: Vec<Step> = units
        .iter()
        .zip(&broken.squeezes)
        .zip(&broken.widenings)
        .zip(&broken.space_widenings)
        .map(|(((unit, squeeze), widening), space_widening)| Step {
            starts_column: false,
            is_trailing: false,
            widening: *widening,
            space_widening: *space_widening,
            squeeze: *squeeze,
            pulled_back: unit
                .blank
                .map_or(0., |(blank, _)| blank.pulled_back(*squeeze)),
        })
        .collect();
    for column in broken.ranges.iter().skip(1) {
        steps[column.start].starts_column = true;
    }
    for column in &broken.ranges {
        let shown = units[column.clone()]
            .iter()
            .rposition(|unit| !unit.is_space)
            .map_or(column.start, |last| column.start + last + 1);
        for step in &mut steps[shown..column.end] {
            step.is_trailing = true;
        }
    }
    steps
}

fn place_run(
    run: &Shaped,
    cells: &[Option<Cell>],
    placer: &mut Placer,
    cursor: &LineCursor,
    base: &mut Option<Attached>,
    steps: &mut impl Iterator<Item = Step>,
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
                steps.next().unwrap_or_default(),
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
    let mut placer = Placer::new(em, spec.letter_spacing, spec.frame, aligned_start(spec, 0.));
    let mut blobs = Vec::new();
    for (line, line_start) in hard_lines(&spec.text) {
        let first_cell = placer.geometry.cells.len();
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
        let mut steps = steps_of(&cells, &cursor, spec).into_iter();
        let mut base = None;
        for (run, cells) in shaped.runs.iter().zip(&run_cells) {
            blobs.extend(place_run(
                run,
                cells,
                &mut placer,
                &cursor,
                &mut base,
                &mut steps,
            ));
        }
        for cell in &trailing {
            placer.place(
                cell.width,
                cell.is_sideways,
                cursor.index_of(cell.start),
                steps.next().unwrap_or_default(),
            );
        }
        placer.end_line(line_start + utf16_len(line));
        split_by_characters(
            &mut placer.geometry.cells,
            first_cell,
            cursor.character_starts(),
        );
    }
    (blobs, placer.geometry)
}
