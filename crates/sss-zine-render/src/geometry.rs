type Edges = (f32, f32, f32, f32);

const UNDERLINE_BELOW_BASELINE: f32 = 0.1;

/// A place between two characters of a text, where the caret can be.
#[derive(Clone, Copy, Debug, PartialEq, Default)]
pub struct Caret {
    /// The place in the text, counted in UTF-16 code units.
    pub index: usize,
    /// Whether the caret is at the end of a line, and not at the start of the next line.
    ///
    /// It matters only where a line wraps. A line of a vertical text is a column.
    pub is_upstream: bool,
}

impl Caret {
    /// Makes a caret at `index` that is at the start of a line where a line wraps.
    pub fn at(index: usize) -> Self {
        Self {
            index,
            is_upstream: false,
        }
    }
}

#[derive(Clone, Copy, Debug)]
pub(crate) struct Cell {
    pub(crate) start: usize,
    pub(crate) end: usize,
    pub(crate) line: usize,
    pub(crate) from: f32,
    pub(crate) to: f32,
}

#[derive(Clone, Copy, Debug)]
pub(crate) struct Line {
    pub(crate) near: f32,
    pub(crate) far: f32,
    pub(crate) baseline: f32,
    pub(crate) bar: (f32, f32),
    pub(crate) origin: f32,
    pub(crate) first: usize,
    pub(crate) last: usize,
}

#[derive(Clone, Copy, Debug, PartialEq, Default)]
pub(crate) enum Axes {
    #[default]
    Horizontal,
    Vertical,
}

/// The boxes of the characters and of the lines of a laid out text.
///
/// The lengths are in pixels of the canvas, from the top left corner of the frame of the text.
/// The places in the text are counted in UTF-16 code units. A box is its left, top, right and
/// bottom edges.
///
/// The lines of a horizontal text go from the top, and its characters from the left. A line of
/// a vertical text is a column. The columns go from the right, and their characters from the
/// top.
#[derive(Clone, Default, Debug)]
pub struct Geometry {
    pub(crate) axes: Axes,
    pub(crate) em: f32,
    pub(crate) cells: Vec<Cell>,
    pub(crate) lines: Vec<Line>,
}

impl Geometry {
    /// Returns whether the text is vertical.
    pub fn is_vertical(&self) -> bool {
        self.axes == Axes::Vertical
    }

    /// Returns the font size that the text was laid out with.
    pub fn em(&self) -> f32 {
        self.em
    }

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

    /// Returns the edge where a line starts, its baseline, and the edge where it ends, for the
    /// tests.
    ///
    /// For a horizontal text, they are the top, the baseline and the bottom of the line. For a
    /// vertical text, they are the right edge, the center and the left edge of the column.
    ///
    /// # Panics
    ///
    /// Panics when the text has no such line.
    #[cfg(feature = "testing")]
    pub fn line_edges(&self, line: usize) -> (f32, f32, f32) {
        let line = self.lines[line];
        match self.axes {
            Axes::Horizontal => (line.near, line.baseline, line.far),
            Axes::Vertical => (-line.near, -line.baseline, -line.far),
        }
    }

    /// Returns the line that the caret is in.
    ///
    /// A caret before a character is in the line of that character. A caret at the end of a
    /// line is in the line of the character before it.
    pub fn line_of(&self, caret: Caret) -> usize {
        let next_to = |cell: &&Cell| {
            if caret.is_upstream {
                cell.end == caret.index
            } else {
                cell.start == caret.index
            }
        };
        if let Some(cell) = self.cells.iter().find(next_to) {
            return cell.line;
        }
        let mut holding = self
            .lines
            .iter()
            .enumerate()
            .filter(|(_, line)| line.first <= caret.index && caret.index <= line.last)
            .map(|(index, _)| index);
        let found = if caret.is_upstream {
            holding.next()
        } else {
            holding.next_back()
        };
        found.unwrap_or_else(|| {
            self.lines
                .iter()
                .rposition(|line| line.first <= caret.index)
                .unwrap_or(0)
        })
    }

    /// Returns how far the caret is along its line.
    ///
    /// It is the distance from the left edge of the frame for a horizontal text, and from the
    /// top of the frame for a vertical text.
    pub fn caret_offset(&self, caret: Caret) -> f32 {
        let line = self.line_of(caret);
        if let Some(cell) = self.cells_of(line).find(|cell| cell.start == caret.index) {
            return cell.from;
        }
        self.cells_of(line)
            .filter(|cell| cell.end <= caret.index)
            .map(|cell| cell.to)
            .reduce(f32::max)
            .unwrap_or_else(|| self.lines.get(line).map_or(0., |line| line.origin))
    }

    /// Returns the bar of the caret, as a box without a thickness.
    ///
    /// The bar of a horizontal text stands from the top to the bottom of the line. The bar of
    /// a vertical text lies across the column, as wide as the font size.
    ///
    /// Returns [`None`] when the text has no line.
    pub fn caret_bar(&self, caret: Caret) -> Option<Edges> {
        let line = self.lines.get(self.line_of(caret))?;
        let offset = self.caret_offset(caret);
        Some(self.edges((offset, offset), line.bar))
    }

    /// Returns the place of the caret in a line that is nearest to the distance `offset`.
    ///
    /// `offset` is a distance along the line, as [`caret_offset`](Self::caret_offset) gives.
    ///
    /// # Panics
    ///
    /// Panics when the text has no such line.
    pub fn index_in(&self, line: usize, offset: f32) -> Caret {
        self.cells_of(line)
            .find(|cell| offset < f32::midpoint(cell.from, cell.to))
            .map_or(
                Caret {
                    index: self.lines[line].last,
                    is_upstream: true,
                },
                |cell| Caret::at(cell.start),
            )
    }

    /// Returns the place of the caret that is nearest to a point.
    ///
    /// A point before the first line is in the first line, and a point after the last line is
    /// in the last line.
    ///
    /// # Panics
    ///
    /// Panics when the text has no line.
    pub fn index_at(&self, (x, y): (f32, f32)) -> Caret {
        let (offset, across) = match self.axes {
            Axes::Horizontal => (x, y),
            Axes::Vertical => (y, -x),
        };
        let line = self
            .lines
            .iter()
            .position(|line| across < line.far)
            .unwrap_or(self.lines.len().saturating_sub(1));
        self.index_in(line, offset)
    }

    /// Returns the boxes that cover the characters between two places, one box for each line.
    ///
    /// A line without a chosen character has no box.
    pub fn selection_boxes(&self, ends: (usize, usize)) -> Vec<Edges> {
        let (from, to) = (ends.0.min(ends.1), ends.0.max(ends.1));
        self.lines
            .iter()
            .enumerate()
            .filter_map(|(index, line)| {
                let chosen: Vec<&Cell> = self
                    .cells_of(index)
                    .filter(|cell| cell.start >= from && cell.end <= to)
                    .collect();
                let start = chosen.iter().map(|cell| cell.from).reduce(f32::min)?;
                let end = chosen.iter().map(|cell| cell.to).reduce(f32::max)?;
                Some(self.edges((start, end), (line.near, line.far)))
            })
            .collect()
    }

    /// Returns the box of each character between two places, for the tests.
    ///
    /// Along the line, a box goes from where the character starts to where its advance ends,
    /// without the space between the characters. Across the line, a box of a horizontal text
    /// goes from the top to the bottom of the line, and a box of a vertical text is as wide as
    /// the font size.
    #[cfg(feature = "testing")]
    pub fn cell_boxes(&self, ends: (usize, usize)) -> Vec<Edges> {
        let (from, to) = (ends.0.min(ends.1), ends.0.max(ends.1));
        self.cells
            .iter()
            .filter(|cell| cell.start >= from && cell.end <= to)
            .filter_map(|cell| {
                let line = self.lines.get(cell.line)?;
                Some(self.edges((cell.from, cell.to), line.bar))
            })
            .collect()
    }

    /// Returns the line under each character between two places, as a box without a thickness.
    ///
    /// The line of a horizontal text runs a little below the baseline, from the left to the
    /// right of the character. The line of a vertical text runs along the right edge of the
    /// character, from its top to its bottom.
    pub fn underlines(&self, ends: (usize, usize)) -> Vec<Edges> {
        let (from, to) = (ends.0.min(ends.1), ends.0.max(ends.1));
        self.cells
            .iter()
            .filter(|cell| cell.start >= from && cell.end <= to)
            .filter_map(|cell| {
                let line = self.lines.get(cell.line)?;
                let across = match self.axes {
                    Axes::Horizontal => line.baseline + self.em * UNDERLINE_BELOW_BASELINE,
                    Axes::Vertical => line.bar.0,
                };
                Some(self.edges((cell.from, cell.to), (across, across)))
            })
            .collect()
    }

    pub(crate) fn extent(&self) -> f32 {
        self.lines.last().map_or(0., |line| line.far)
    }
}

impl Geometry {
    fn cells_of(&self, line: usize) -> impl Iterator<Item = &Cell> {
        let start = self.cells.partition_point(|cell| cell.line < line);
        let end = self.cells.partition_point(|cell| cell.line <= line);
        self.cells[start..end].iter()
    }

    fn edges(&self, along: (f32, f32), across: (f32, f32)) -> Edges {
        match self.axes {
            Axes::Horizontal => (along.0, across.0, along.1, across.1),
            Axes::Vertical => (-across.1, along.0, -across.0, along.1),
        }
    }
}

fn parts_of(cell: Cell, starts: &[usize]) -> Vec<Cell> {
    let first = starts.partition_point(|start| *start <= cell.start);
    let inside = &starts[first..starts.partition_point(|start| *start < cell.end)];
    let count = inside.len() + 1;
    let step = (cell.to - cell.from) / count as f32;
    let bounds: Vec<usize> = [cell.start]
        .into_iter()
        .chain(inside.iter().copied())
        .chain([cell.end])
        .collect();
    bounds
        .windows(2)
        .enumerate()
        .map(|(index, ends)| Cell {
            start: ends[0],
            end: ends[1],
            from: cell.from + step * index as f32,
            to: cell.from + step * (index + 1) as f32,
            ..cell
        })
        .collect()
}

fn joined(cells: Vec<Cell>) -> Vec<Cell> {
    let mut joined: Vec<Cell> = Vec::with_capacity(cells.len());
    for cell in cells {
        match joined.last_mut() {
            Some(last) if last.start == cell.start && last.line == cell.line => {
                last.end = cell.end;
                last.from = last.from.min(cell.from);
                last.to = last.to.max(cell.to);
            }
            _ => joined.push(cell),
        }
    }
    joined
}

pub(crate) fn split_by_characters(cells: &mut Vec<Cell>, first: usize, starts: &[usize]) {
    let tail = joined(cells.split_off(first));
    for cell in tail {
        let holds_a_start = starts.partition_point(|start| *start < cell.start)
            < starts.partition_point(|start| *start < cell.end);
        let previous = cells[first..]
            .last_mut()
            .filter(|previous| previous.line == cell.line);
        match previous {
            Some(previous) if !holds_a_start => {
                previous.end = previous.end.max(cell.end);
                previous.from = previous.from.min(cell.from);
                previous.to = previous.to.max(cell.to);
            }
            _ => cells.extend(parts_of(cell, starts)),
        }
    }
}
