use std::ops::Range;

use skia_safe::{
    Font, FontHinting, Point, Rect, TextBlob, TextBlobBuilder,
    textlayout::{FontCollection, TextStyle},
};
use sss_zine_document::TextAlign;

use crate::{
    geometry::{Cell, Geometry, Line, split_by_characters},
    line_break::{
        Blank, Room, Stretch, Unit, blank_side, break_lines, breaks_between, is_held_by_kinsoku,
        is_ideograph, is_kept_together, spread,
    },
    shaping::{LineCursor, Shaped, hard_lines, shape_line},
    text::TextSpec,
};

const WRAP_SLACK: f32 = 1.;

struct Piece {
    text: Range<usize>,
    x: f32,
    advance: f32,
    run: Option<usize>,
    glyphs: Range<usize>,
    is_space: bool,
    is_ideograph: bool,
}

fn glyph_pieces(runs: &[Shaped]) -> Vec<Piece> {
    let mut pieces = Vec::new();
    for (index, run) in runs.iter().enumerate() {
        let mut first = 0;
        while first < run.glyphs.len() {
            let start = run.starts[first];
            let count = run.starts[first..run.glyphs.len()]
                .iter()
                .take_while(|other| **other == start)
                .count();
            pieces.push(Piece {
                text: start as usize..start as usize,
                x: run.left + run.xs[first],
                advance: 0.,
                run: Some(index),
                glyphs: first..first + count,
                is_space: false,
                is_ideograph: false,
            });
            first += count;
        }
    }
    pieces
}

fn pieces_of(line: &str, runs: &[Shaped], trailing: &[(usize, f32)]) -> Vec<Piece> {
    let mut pieces = glyph_pieces(runs);
    let mut right = runs.iter().map(|run| run.right).fold(0., f32::max);
    let ends: Vec<f32> = pieces
        .iter()
        .skip(1)
        .map(|piece| piece.x)
        .chain([right])
        .collect();
    for (piece, end) in pieces.iter_mut().zip(ends) {
        piece.advance = end - piece.x;
    }
    for (start, width) in trailing {
        pieces.push(Piece {
            text: *start..*start,
            x: right,
            advance: *width,
            run: None,
            glyphs: 0..0,
            is_space: false,
            is_ideograph: false,
        });
        right += width;
    }
    let mut starts: Vec<usize> = pieces.iter().map(|piece| piece.text.start).collect();
    starts.push(line.len());
    starts.sort_unstable();
    for piece in &mut pieces {
        let start = piece.text.start;
        piece.text.end = starts
            .get(starts.partition_point(|other| *other <= start))
            .copied()
            .unwrap_or(line.len());
        let text = &line[piece.text.clone()];
        piece.is_space = !text.is_empty() && text.chars().all(char::is_whitespace);
        piece.is_ideograph = text.chars().next().is_some_and(is_ideograph);
    }
    pieces
}

fn blank_of(piece: &Piece, line: &str, runs: &[Shaped]) -> Option<(Blank, f32)> {
    let mut characters = line[piece.text.clone()].chars();
    let side = blank_side(characters.next()?)?;
    let run = &runs[piece.run?];
    if characters.next().is_some() || piece.glyphs.len() != 1 {
        return None;
    }
    let mut bounds = [Rect::default()];
    run.font
        .get_bounds(&run.glyphs[piece.glyphs.clone()], &mut bounds, None);
    let (before, after) = (bounds[0].left, piece.advance - bounds[0].right);
    Some((side, side.room(before, after, run.font.size())))
}

fn unit_of(piece: &Piece, line: &str, runs: &[Shaped], spacing: f32) -> Unit {
    let mut earlier = line[..piece.text.start].chars().rev();
    let previous = earlier.next();
    let before = earlier.next();
    let next = line[piece.text.start..].chars().next();
    let neighbors = previous.zip(next);
    let breaks_before =
        neighbors.is_some_and(|(previous, next)| breaks_between(before, previous, next));
    Unit {
        extent: piece.advance + spacing,
        step: piece.advance + spacing,
        is_space: piece.is_space,
        breaks_before,
        sticks_before: !breaks_before
            && neighbors.is_some_and(|(previous, next)| {
                !next.is_whitespace() && is_kept_together(previous, next)
            }),
        is_held_by_kinsoku: neighbors
            .is_some_and(|(previous, next)| is_held_by_kinsoku(previous, next)),
        blank: blank_of(piece, line, runs),
        stretch: Stretch::between(previous, next),
    }
}

fn gap_starts(pieces: &[Piece]) -> Vec<usize> {
    (1..pieces.len())
        .filter(|index| {
            let (previous, next) = (&pieces[index - 1], &pieces[*index]);
            match (previous.is_space, next.is_space) {
                (false, true) => true,
                (false, false) => previous.is_ideograph || next.is_ideograph,
                _ => false,
            }
        })
        .collect()
}

fn shown_count(pieces: &[Piece]) -> usize {
    pieces
        .iter()
        .rposition(|piece| !piece.is_space)
        .map_or(0, |last| last + 1)
}

#[derive(Clone, Copy)]
struct Extent {
    ascent: f32,
    descent: f32,
}

impl Extent {
    fn of(font: &Font, line_height: Option<f32>) -> Self {
        let (_, metrics) = font.metrics();
        let ascent = -metrics.ascent + metrics.leading / 2.;
        let descent = metrics.descent + metrics.leading / 2.;
        let scale = line_height
            .filter(|_| ascent + descent > 0.)
            .map_or(1., |height| height * font.size() / (ascent + descent));
        Self {
            ascent: ascent * scale,
            descent: descent * scale,
        }
    }

    fn max(self, other: Self) -> Self {
        Self {
            ascent: self.ascent.max(other.ascent),
            descent: self.descent.max(other.descent),
        }
    }

    fn height(self) -> f32 {
        (self.ascent + self.descent).round()
    }

    fn baseline(self) -> f32 {
        (self.ascent + 0.5).floor()
    }
}

fn default_font(spec: &TextSpec, style: &TextStyle, collection: &FontCollection) -> Font {
    let typeface = collection
        .clone()
        .find_typefaces(
            style.font_families().iter().collect::<Vec<_>>().as_slice(),
            style.font_style(),
        )
        .into_iter()
        .next();
    let mut font = typeface.map_or_else(Font::default, |typeface| Font::new(typeface, None));
    font.set_size(spec.font_size);
    font.set_subpixel(true);
    font.set_hinting(FontHinting::Slight);
    font
}

struct Builder<'a> {
    spec: &'a TextSpec,
    room: Room,
    empty: Extent,
    top: f32,
    blobs: Vec<TextBlob>,
    geometry: Geometry,
}

impl Builder<'_> {
    fn add_paragraph(&mut self, shaped: &[Shaped], pieces: &[Piece], cursor: &LineCursor) {
        let spacing = self.spec.letter_spacing;
        let extents: Vec<Extent> = shaped
            .iter()
            .map(|run| Extent::of(&run.font, self.spec.line_height))
            .collect();
        let units: Vec<Unit> = pieces
            .iter()
            .map(|piece| unit_of(piece, cursor.line, shaped, spacing))
            .collect();
        let broken = break_lines(&units, self.room);
        for range in broken.ranges {
            let is_wrapped = range.end < pieces.len();
            let squeezes = &broken.squeezes[range.clone()];
            let pieces = &pieces[range.clone()];
            let extent = pieces
                .iter()
                .filter_map(|piece| piece.run)
                .map(|run| extents[run])
                .reduce(Extent::max)
                .unwrap_or(self.empty);
            let first = pieces
                .first()
                .map_or(cursor.line.len(), |piece| piece.text.start);
            let last = pieces.last().map_or(first, |piece| piece.text.end);
            let widenings = &broken.widenings[range.clone()];
            let lefts = self.lefts_of(pieces, (squeezes, widenings), is_wrapped);
            let line = self.geometry.lines.len();
            let shown = shown_count(pieces);
            let rights: Vec<f32> = pieces
                .iter()
                .zip(&lefts)
                .zip(squeezes)
                .map(|((piece, left), squeeze)| left + piece.advance - squeeze)
                .collect();
            let shown_right = rights[..shown].last().copied().unwrap_or(0.);
            let edge = shown_right.max(self.room.wrap) + self.spec.font_size;
            for (index, piece) in pieces.iter().enumerate() {
                let (from, to) = if index < shown {
                    (lefts[index], rights[index])
                } else {
                    (lefts[index].min(edge), rights[index].min(edge))
                };
                self.geometry.cells.push(Cell {
                    start: cursor.index_of(piece.text.start),
                    end: cursor.index_of(piece.text.end),
                    line,
                    from,
                    to,
                });
            }
            let inks: Vec<f32> = lefts
                .iter()
                .zip(&units[range.clone()])
                .zip(squeezes)
                .map(|((left, unit), squeeze)| {
                    left - unit
                        .blank
                        .map_or(0., |(blank, _)| blank.pulled_back(*squeeze))
                })
                .collect();
            self.add_blobs(shaped, pieces, &inks, self.top + extent.baseline());
            let bottom = self.top + extent.height();
            self.geometry.lines.push(Line {
                near: self.top,
                far: bottom,
                baseline: self.top + extent.baseline(),
                bar: (self.top, bottom),
                origin: self.empty_line_origin(),
                first: cursor.index_of(first),
                last: cursor.index_of(last),
            });
            self.top += extent.height();
        }
    }

    fn empty_line_origin(&self) -> f32 {
        match self.spec.align {
            TextAlign::Center => self.room.edge / 2.,
            TextAlign::Right => self.room.edge,
            TextAlign::Left | TextAlign::Justify => 0.,
        }
    }

    fn lefts_of(
        &self,
        pieces: &[Piece],
        (squeezes, widenings): (&[f32], &[f32]),
        is_wrapped: bool,
    ) -> Vec<f32> {
        let spacing = self.spec.letter_spacing;
        let Some(origin) = pieces.first().map(|piece| piece.x) else {
            return Vec::new();
        };
        let shown = shown_count(pieces);
        let width: f32 = pieces[..shown]
            .iter()
            .zip(squeezes)
            .map(|(piece, squeeze)| piece.advance + spacing - squeeze)
            .sum();
        let pushed_out: f32 = widenings.iter().sum();
        let room = Some(self.room.edge - width - pushed_out)
            .filter(|room| *room >= self.room.edge - self.room.wrap)
            .unwrap_or(0.);
        let shift = match self.spec.align {
            TextAlign::Center => room / 2.,
            TextAlign::Right => room,
            TextAlign::Left | TextAlign::Justify => 0.,
        };
        let is_justified = self.spec.align == TextAlign::Justify && is_wrapped && pushed_out <= 0.;
        let justified = if is_justified {
            spread(room, (&[], 0.), &gap_starts(&pieces[..shown]), pieces.len())
        } else {
            vec![0.; pieces.len()]
        };
        let shift = shift + spacing / 2.;
        let mut widened = 0.;
        pieces
            .iter()
            .zip(squeezes)
            .enumerate()
            .map(|(index, (piece, squeeze))| {
                widened += widenings[index] + justified[index];
                let left = piece.x + widened - origin + shift + index as f32 * spacing;
                widened -= squeeze;
                left
            })
            .collect()
    }

    fn add_blobs(&mut self, shaped: &[Shaped], pieces: &[Piece], lefts: &[f32], baseline: f32) {
        let mut builder = TextBlobBuilder::new();
        let placed: Vec<(&Piece, f32)> = pieces.iter().zip(lefts.iter().copied()).collect();
        for group in placed.chunk_by(|one, other| one.0.run == other.0.run) {
            let Some(run) = group[0].0.run.map(|run| &shaped[run]) else {
                continue;
            };
            let count = group.iter().map(|(piece, _)| piece.glyphs.len()).sum();
            let (glyphs, points) = builder.alloc_run_pos(&run.font, count, None);
            let sources = group.iter().flat_map(|(piece, left)| {
                let shift = left - run.xs[piece.glyphs.start];
                piece.glyphs.clone().map(move |glyph| (glyph, shift))
            });
            for (index, (glyph, shift)) in sources.enumerate() {
                glyphs[index] = run.glyphs[glyph];
                points[index] = Point::new(run.xs[glyph] + shift, baseline + run.ys[glyph]);
            }
        }
        self.blobs.extend(builder.make());
    }
}

pub(crate) fn lay_out(
    spec: &TextSpec,
    collection: &FontCollection,
    fallback_families: &[String],
) -> (Vec<TextBlob>, Geometry) {
    let mut style = spec.text_style(fallback_families);
    if spec.letter_spacing > 0. {
        style.add_font_feature("liga", 0);
    }
    let mut builder = Builder {
        spec,
        room: Room {
            wrap: spec.frame.0 + WRAP_SLACK,
            edge: spec.frame.0,
            em: spec.font_size,
        },
        empty: Extent::of(&default_font(spec, &style, collection), spec.line_height),
        top: 0.,
        blobs: Vec::new(),
        geometry: Geometry {
            em: spec.font_size,
            ..Geometry::default()
        },
    };
    for (line, line_start) in hard_lines(&spec.text) {
        let shaped = shape_line(line, &[(line.len(), &style)], &style, collection);
        let pieces = pieces_of(line, &shaped.runs, &shaped.trailing);
        let cursor = LineCursor::new(line, line_start);
        let first_cell = builder.geometry.cells.len();
        builder.add_paragraph(&shaped.runs, &pieces, &cursor);
        split_by_characters(
            &mut builder.geometry.cells,
            first_cell,
            cursor.character_starts(),
        );
    }
    (builder.blobs, builder.geometry)
}
