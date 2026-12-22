use std::collections::HashMap;

use skia_safe::{
    GlyphId, RSXform, TextBlob,
    textlayout::{FontCollection, TextStyle},
};

use crate::{
    geometry::{Geometry, split_by_characters},
    line_break::{Blank, Justify, Room, Unit, blank_side, break_lines},
    orientation::{Orientations, is_rotated_mark},
    shaping::{LineCursor, Shaped, hard_lines, shape_line},
    text::TextSpec,
    vertical::{BASELINE_FROM_TOP, Placer, Step},
};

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

struct VerticalForms<'a> {
    upright: &'a TextStyle,
    sideways: &'a TextStyle,
    collection: &'a FontCollection,
    known: HashMap<String, bool>,
}

impl VerticalForms<'_> {
    fn has(&mut self, grapheme: &str) -> bool {
        if let Some(known) = self.known.get(grapheme) {
            return *known;
        }
        let has_form =
            self.first_glyph(grapheme, self.upright) != self.first_glyph(grapheme, self.sideways);
        self.known.insert(grapheme.to_owned(), has_form);
        has_form
    }

    fn first_glyph(&self, grapheme: &str, style: &TextStyle) -> Option<GlyphId> {
        let spans = [(grapheme.len(), style)];
        let shaped = shape_line(grapheme, &spans, style, self.collection);
        shaped.runs.first()?.glyphs.first().copied()
    }
}

fn blank_of(run: &Shaped, glyph: usize, character: Option<char>) -> Option<(Blank, f32)> {
    let side = blank_side(character?)?;
    let em = run.font.size();
    let bounds = run.bounds_of(glyph);
    let baseline = em * BASELINE_FROM_TOP;
    let (before, after) = (baseline + bounds.top, em - baseline - bounds.bottom);
    Some((side, side.room(before, after, em)))
}

fn cells_of(
    run: &Shaped,
    line: &str,
    orientations: &Orientations,
    has_base: &mut bool,
) -> Vec<Option<Cell>> {
    let mut widths = vec![0.; run.glyphs.len()];
    run.font.get_widths(&run.glyphs, &mut widths);
    (0..run.glyphs.len())
        .map(|glyph| {
            let start = run.starts[glyph] as usize;
            let character = line[start..].chars().next();
            let is_zero_width =
                run.advances[glyph].abs() < 0.01 && !character.is_some_and(char::is_whitespace);
            if *has_base && is_zero_width {
                return None;
            }
            *has_base = true;
            let grapheme = orientations.grapheme_at(start);
            let is_attached_mark =
                start != grapheme.start && character.is_some_and(is_rotated_mark);
            let is_sideways = is_attached_mark || grapheme.is_sideways;
            Some(Cell {
                start,
                width: widths[glyph],
                is_sideways,
                blank: (!is_sideways)
                    .then(|| blank_of(run, glyph, character))
                    .flatten(),
            })
        })
        .collect()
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
        justify: Justify::of(spec.align),
        align: spec.align_share(),
        spacing: spec.letter_spacing,
    };
    let broken = break_lines(&units, room);
    let mut steps = Vec::new();
    for (index, column) in broken.ranges.iter().enumerate() {
        let places = broken.places_of(&units, column.clone(), room);
        steps.extend(places.into_iter().enumerate().map(|(offset, place)| Step {
            starts_column: index > 0 && offset == 0,
            place,
        }));
    }
    steps
}

fn place_cell(
    placer: &mut Placer,
    cell: &Cell,
    cursor: &LineCursor,
    steps: &mut impl Iterator<Item = Step>,
) -> RSXform {
    placer.place(
        cell.width,
        cell.is_sideways,
        cursor.index_of(cell.start),
        steps.next().unwrap_or_default(),
    )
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
            let place = place_cell(placer, cell, cursor, steps);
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
    let mut vertical_forms = VerticalForms {
        upright: &upright,
        sideways: &sideways,
        collection,
        known: HashMap::new(),
    };
    let mut placer = Placer::new(em, spec.frame.0, spec.frame.1 * spec.align_share());
    let mut blobs = Vec::new();
    for (line, line_start) in hard_lines(&spec.text) {
        let first_cell = placer.geometry.cells.len();
        let orientations = Orientations::of(line, |grapheme| vertical_forms.has(grapheme));
        let spans: Vec<(usize, &TextStyle)> = orientations
            .spans()
            .into_iter()
            .map(|(end, is_sideways)| (end, if is_sideways { &sideways } else { &upright }))
            .collect();
        let shaped = shape_line(line, &spans, &upright, collection);
        placer.start_line(
            line_start,
            spec.line_height.map_or(shaped.pitch, |height| em * height),
        );
        let cursor = LineCursor::new(line, line_start);
        let mut has_base = false;
        let run_cells: Vec<Vec<Option<Cell>>> = shaped
            .runs
            .iter()
            .map(|run| cells_of(run, line, &orientations, &mut has_base))
            .collect();
        let trailing: Vec<Cell> = shaped
            .trailing
            .iter()
            .map(|(start, width)| Cell {
                start: *start,
                width: *width,
                is_sideways: orientations.grapheme_at(*start).is_sideways,
                blank: None,
            })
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
            place_cell(&mut placer, cell, &cursor, &mut steps);
        }
        placer.end_line(cursor.index_of(line.len()));
        split_by_characters(
            &mut placer.geometry.cells,
            first_cell,
            cursor.character_starts(),
        );
    }
    (blobs, placer.geometry)
}
