//! The places of the characters of a vertical text.

use skia_safe::RSXform;

pub(crate) const BASELINE_FROM_TOP: f32 = 0.88;

#[derive(Clone, Copy, Debug, PartialEq)]
struct Cell {
    start: usize,
    end: usize,
    column: usize,
    top: f32,
    bottom: f32,
}

/// A place between two characters of a vertical text, where the caret can be.
#[derive(Clone, Copy, Debug, PartialEq, Default)]
pub struct Caret {
    /// The place in the text, counted in UTF-16 code units.
    pub index: usize,
    /// Whether the caret is at the end of a column, and not at the top of the next column.
    ///
    /// It matters only where a line wraps into a new column.
    pub is_upstream: bool,
}

impl Caret {
    /// Makes a caret at `index` that is at the top of a column where a line wraps.
    pub fn at(index: usize) -> Self {
        Self {
            index,
            is_upstream: false,
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq)]
struct Column {
    left: f32,
    right: f32,
    first: usize,
    last: usize,
}

impl Column {
    fn center(self) -> f32 {
        (self.left + self.right) / 2.
    }
}

/// The boxes of the characters and of the columns of a laid out vertical text.
///
/// The lengths are in pixels of the canvas, from the top left corner of the frame of the text.
/// The places in the text are counted in UTF-16 code units. The columns go from the right.
#[derive(Clone, Default, Debug)]
pub struct Geometry {
    em: f32,
    cells: Vec<Cell>,
    columns: Vec<Column>,
}

impl Geometry {
    /// Returns the font size that the text was laid out with.
    pub fn em(&self) -> f32 {
        self.em
    }

    /// Returns the number of the columns.
    pub fn column_count(&self) -> usize {
        self.columns.len()
    }

    /// Returns the first and the last place of the caret in a column.
    ///
    /// # Panics
    ///
    /// Panics when the text has no such column.
    pub fn column_ends(&self, column: usize) -> (usize, usize) {
        let column = self.columns[column];
        (column.first, column.last)
    }

    /// Returns the column that the caret is in.
    pub fn column_of(&self, caret: Caret) -> usize {
        let mut holding = self
            .columns
            .iter()
            .enumerate()
            .filter(|(_, column)| column.first <= caret.index && caret.index <= column.last)
            .map(|(index, _)| index);
        let found = if caret.is_upstream {
            holding.next()
        } else {
            holding.next_back()
        };
        found.unwrap_or(0)
    }

    /// Returns the distance of the caret from the top of the frame.
    pub fn caret_y(&self, caret: Caret) -> f32 {
        let column = self.column_of(caret);
        let mut cells = self.cells_of(column);
        if let Some(cell) = cells.find(|cell| cell.start == caret.index) {
            return cell.top;
        }
        self.cells_of(column)
            .filter(|cell| cell.end <= caret.index)
            .map(|cell| cell.bottom)
            .fold(0., f32::max)
    }

    /// Returns the left end, the right end and the height of the bar of the caret.
    ///
    /// Returns [`None`] when the text has no column.
    pub fn caret_bar(&self, caret: Caret) -> Option<(f32, f32, f32)> {
        let column = self.columns.get(self.column_of(caret))?;
        let center = column.center();
        Some((
            center - self.em / 2.,
            center + self.em / 2.,
            self.caret_y(caret),
        ))
    }

    /// Returns the left edge of the characters of the column that the caret is in.
    ///
    /// Returns [`None`] when the text has no column.
    pub fn caret_column_left(&self, caret: Caret) -> Option<f32> {
        self.columns
            .get(self.column_of(caret))
            .map(|column| column.center() - self.em / 2.)
    }

    /// Returns the place of the caret in a column that is nearest to the height `y`.
    ///
    /// # Panics
    ///
    /// Panics when the text has no such column.
    pub fn index_in(&self, column: usize, y: f32) -> Caret {
        self.cells_of(column)
            .find(|cell| y < (cell.top + cell.bottom) / 2.)
            .map_or(
                Caret {
                    index: self.columns[column].last,
                    is_upstream: true,
                },
                |cell| Caret::at(cell.start),
            )
    }

    /// Returns the place of the caret that is nearest to a point.
    ///
    /// # Panics
    ///
    /// Panics when the text has no column.
    pub fn index_at(&self, (x, y): (f32, f32)) -> Caret {
        let column = self
            .columns
            .iter()
            .position(|column| x >= column.left)
            .unwrap_or(self.columns.len().saturating_sub(1));
        self.index_in(column, y)
    }

    /// Returns the boxes that cover the characters between two places, one box for each column.
    ///
    /// A box is its left, top, right and bottom edges.
    pub fn selection_boxes(&self, ends: (usize, usize)) -> Vec<(f32, f32, f32, f32)> {
        let (from, to) = (ends.0.min(ends.1), ends.0.max(ends.1));
        self.columns
            .iter()
            .enumerate()
            .filter_map(|(index, column)| {
                let chosen: Vec<&Cell> = self
                    .cells_of(index)
                    .filter(|cell| cell.start >= from && cell.end <= to && cell.start < cell.end)
                    .collect();
                let top = chosen.iter().map(|cell| cell.top).reduce(f32::min)?;
                let bottom = chosen.iter().map(|cell| cell.bottom).reduce(f32::max)?;
                Some((column.left, top, column.right, bottom))
            })
            .collect()
    }

    /// Returns the right edge, the top and the bottom of each character between two places.
    pub fn cell_boxes(&self, ends: (usize, usize)) -> Vec<(f32, f32, f32)> {
        let (from, to) = (ends.0.min(ends.1), ends.0.max(ends.1));
        self.cells
            .iter()
            .filter(|cell| cell.start >= from && cell.end <= to && cell.start < cell.end)
            .filter_map(|cell| {
                let column = self.columns.get(cell.column)?;
                Some((column.center() + self.em / 2., cell.top, cell.bottom))
            })
            .collect()
    }
}

impl Geometry {
    fn cells_of(&self, column: usize) -> impl Iterator<Item = &Cell> {
        self.cells.iter().filter(move |cell| cell.column == column)
    }
}

#[derive(Clone, Copy, Default)]
pub(crate) struct Step {
    pub(crate) starts_column: bool,
    pub(crate) squeeze: f32,
    pub(crate) pulled_back: f32,
}

pub(crate) struct Placer {
    pub(crate) geometry: Geometry,
    spacing: f32,
    right: f32,
    pitch: f32,
    down: f32,
    line_cells: usize,
}

impl Placer {
    pub(crate) fn new(em: f32, spacing: f32, width: f32) -> Self {
        Self {
            geometry: Geometry {
                em,
                ..Geometry::default()
            },
            spacing,
            right: width,
            pitch: 0.,
            down: 0.,
            line_cells: 0,
        }
    }

    pub(crate) fn start_line(&mut self, first: usize, pitch: f32) {
        self.pitch = pitch;
        self.down = 0.;
        self.line_cells = self.geometry.cells.len();
        self.push_column(first);
    }

    fn push_column(&mut self, first: usize) {
        self.geometry.columns.push(Column {
            left: self.right - self.pitch,
            right: self.right,
            first,
            last: first,
        });
    }

    pub(crate) fn place(
        &mut self,
        width: f32,
        is_sideways: bool,
        start: usize,
        step: Step,
    ) -> RSXform {
        let em = self.geometry.em;
        let advance = if is_sideways { width } else { em } - step.squeeze;
        if step.starts_column {
            self.right -= self.pitch;
            self.down = 0.;
            self.push_column(start);
        }
        let center = self.right - self.pitch / 2.;
        let top = self.down - step.pulled_back;
        let place = if is_sideways {
            let baseline = center - em * (BASELINE_FROM_TOP - 0.5);
            RSXform::new(0., 1., (baseline, top))
        } else {
            RSXform::new(1., 0., (center - width / 2., top + em * BASELINE_FROM_TOP))
        };
        self.geometry.cells.push(Cell {
            start,
            end: start,
            column: self.geometry.columns.len() - 1,
            top: self.down,
            bottom: self.down + advance,
        });
        self.down += advance + self.spacing;
        place
    }

    pub(crate) fn end_line(&mut self, end: usize) {
        let cells = &mut self.geometry.cells[self.line_cells..];
        let mut next = end;
        for cell in cells.iter_mut().rev() {
            cell.end = next.max(cell.start);
            next = next.min(cell.start);
        }
        for cell in cells.iter() {
            let column = &mut self.geometry.columns[cell.column];
            column.last = column.last.max(cell.end);
        }
        let last = self.geometry.columns.len() - 1;
        let column = &mut self.geometry.columns[last];
        column.last = column.last.max(end);
        self.right -= self.pitch;
        self.down = 0.;
    }
}
