//! The places of the characters of a horizontal text.

use std::ops::Range;

use skia_safe::{
    Font, FontHinting, Point, Rect, TextBlob, TextBlobBuilder,
    textlayout::{FontCollection, TextStyle},
};
use sss_zine_document::TextAlign;

use crate::{
    line_break::{
        Blank, Unit, blank_side, break_lines, breaks_between, is_ideograph, is_kept_together,
    },
    shaping::{LineCursor, Shaped, shape_line, utf16_len},
    text::TextSpec,
};

const WRAP_SLACK: f32 = 1.;

#[derive(Clone, Copy, Debug, PartialEq)]
struct Cell {
    start: usize,
    end: usize,
    line: usize,
    left: f32,
    right: f32,
}

#[derive(Clone, Copy, Debug, PartialEq)]
struct Line {
    top: f32,
    baseline: f32,
    bottom: f32,
    first: usize,
    last: usize,
}

/// The boxes of the characters and of the lines of a laid out horizontal text.
///
/// The lengths are in pixels of the canvas, from the top left corner of the frame of the text.
/// The places in the text are counted in UTF-16 code units. The lines go from the top.
#[derive(Clone, Default, Debug)]
pub struct Geometry {
    cells: Vec<Cell>,
    lines: Vec<Line>,
}

impl Geometry {
    /// Returns the number of the lines.
    pub fn line_count(&self) -> usize {
        self.lines.len()
    }

    /// Returns the first and the last place of the caret in a line.
    ///
    /// # Panics
    ///
    /// Panics when the text has no such line.
    pub fn line_ends(&self, line: usize) -> (usize, usize) {
        let line = self.lines[line];
        (line.first, line.last)
    }

    /// Returns the top, the baseline and the bottom of a line.
    ///
    /// # Panics
    ///
    /// Panics when the text has no such line.
    pub fn line_edges(&self, line: usize) -> (f32, f32, f32) {
        let line = self.lines[line];
        (line.top, line.baseline, line.bottom)
    }

    /// Returns the left, top, right and bottom edges of each character between two places.
    ///
    /// The left and the right edges are where the character starts and where its advance
    /// ends, without the space between the characters. The top and the bottom edges are
    /// those of the line.
    pub fn cell_boxes(&self, ends: (usize, usize)) -> Vec<(f32, f32, f32, f32)> {
        let (from, to) = (ends.0.min(ends.1), ends.0.max(ends.1));
        self.cells
            .iter()
            .filter(|cell| cell.start >= from && cell.end <= to && cell.start < cell.end)
            .filter_map(|cell| {
                let line = self.lines.get(cell.line)?;
                Some((cell.left, line.top, cell.right, line.bottom))
            })
            .collect()
    }

    pub(crate) fn height(&self) -> f32 {
        self.lines.last().map_or(0., |line| line.bottom)
    }
}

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
            .iter()
            .copied()
            .find(|other| *other > start)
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
    let room = match side {
        Blank::Leading => before,
        Blank::Trailing => after,
        Blank::BothSides => before.min(after) * 2.,
    };
    Some((side, room.clamp(0., run.font.size() / 2.)))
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
        blank: blank_of(piece, line, runs),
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
    limit: f32,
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
        let broken = break_lines(&units, self.limit);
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
            let lefts = self.lefts_of(pieces, squeezes, is_wrapped);
            let line = self.geometry.lines.len();
            for ((piece, left), squeeze) in pieces.iter().zip(&lefts).zip(squeezes) {
                self.geometry.cells.push(Cell {
                    start: cursor.index_of(piece.text.start),
                    end: cursor.index_of(piece.text.end),
                    line,
                    left: *left,
                    right: left + piece.advance - squeeze,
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
            self.geometry.lines.push(Line {
                top: self.top,
                baseline: self.top + extent.baseline(),
                bottom: self.top + extent.height(),
                first: cursor.index_of(first),
                last: cursor.index_of(last),
            });
            self.top += extent.height();
        }
    }

    fn lefts_of(&self, pieces: &[Piece], squeezes: &[f32], is_wrapped: bool) -> Vec<f32> {
        let spacing = self.spec.letter_spacing;
        let Some(origin) = pieces.first().map(|piece| piece.x) else {
            return Vec::new();
        };
        let shown = pieces
            .iter()
            .rposition(|piece| !piece.is_space)
            .map_or(0, |last| last + 1);
        let width: f32 = pieces[..shown]
            .iter()
            .zip(squeezes)
            .map(|(piece, squeeze)| piece.advance + spacing - squeeze)
            .sum();
        let room = (self.limit - width).max(0.);
        let gaps = gap_starts(&pieces[..shown]);
        let (shift, widening) = match self.spec.align {
            TextAlign::Center => (room / 2., 0.),
            TextAlign::Right => (room, 0.),
            TextAlign::Justify if is_wrapped && !gaps.is_empty() => (0., room / gaps.len() as f32),
            _ => (0., 0.),
        };
        let shift = shift + spacing / 2.;
        let mut widened = 0.;
        pieces
            .iter()
            .zip(squeezes)
            .enumerate()
            .map(|(index, (piece, squeeze))| {
                if gaps.contains(&index) {
                    widened += widening;
                }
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
        limit: spec.frame.0 + WRAP_SLACK,
        empty: Extent::of(&default_font(spec, &style, collection), spec.line_height),
        top: 0.,
        blobs: Vec::new(),
        geometry: Geometry::default(),
    };
    let mut line_start = 0;
    for line in spec.text.split('\n') {
        let shaped = shape_line(line, &[(line.len(), &style)], &style, collection);
        let pieces = pieces_of(line, &shaped.runs, &shaped.trailing);
        builder.add_paragraph(&shaped.runs, &pieces, &LineCursor::new(line, line_start));
        line_start += utf16_len(line) + 1;
    }
    (builder.blobs, builder.geometry)
}
