use skia_safe::RSXform;

const BASELINE_FROM_TOP: f32 = 0.88;

#[derive(Clone, Copy, Debug, PartialEq)]
pub(crate) struct Cell {
    pub(crate) start: usize,
    pub(crate) end: usize,
    pub(crate) column: usize,
    pub(crate) top: f32,
    pub(crate) bottom: f32,
}

#[derive(Clone, Copy, Debug, PartialEq, Default)]
pub(crate) struct Caret {
    pub(crate) index: usize,
    pub(crate) is_upstream: bool,
}

impl Caret {
    pub(crate) fn at(index: usize) -> Self {
        Self {
            index,
            is_upstream: false,
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub(crate) struct Column {
    pub(crate) left: f32,
    pub(crate) right: f32,
    pub(crate) first: usize,
    pub(crate) last: usize,
}

impl Column {
    fn center(self) -> f32 {
        (self.left + self.right) / 2.
    }
}

#[derive(Clone, Default, Debug)]
pub(crate) struct Geometry {
    pub(crate) em: f32,
    pub(crate) cells: Vec<Cell>,
    pub(crate) columns: Vec<Column>,
}

impl Geometry {
    fn cells_of(&self, column: usize) -> impl Iterator<Item = &Cell> {
        self.cells.iter().filter(move |cell| cell.column == column)
    }

    pub(crate) fn column_of(&self, caret: Caret) -> usize {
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

    pub(crate) fn caret_y(&self, caret: Caret) -> f32 {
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

    pub(crate) fn caret_bar(&self, caret: Caret) -> Option<(f32, f32, f32)> {
        let column = self.columns.get(self.column_of(caret))?;
        let center = column.center();
        Some((
            center - self.em / 2.,
            center + self.em / 2.,
            self.caret_y(caret),
        ))
    }

    pub(crate) fn caret_column_left(&self, caret: Caret) -> Option<f32> {
        self.columns
            .get(self.column_of(caret))
            .map(|column| column.center() - self.em / 2.)
    }

    pub(crate) fn index_in(&self, column: usize, y: f32) -> Caret {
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

    pub(crate) fn index_at(&self, (x, y): (f32, f32)) -> Caret {
        let column = self
            .columns
            .iter()
            .position(|column| x >= column.left)
            .unwrap_or(self.columns.len().saturating_sub(1));
        self.index_in(column, y)
    }

    pub(crate) fn selection_boxes(&self, ends: (usize, usize)) -> Vec<(f32, f32, f32, f32)> {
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

    pub(crate) fn cell_boxes(&self, ends: (usize, usize)) -> Vec<(f32, f32, f32)> {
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

pub(crate) struct Placer {
    pub(crate) geometry: Geometry,
    spacing: f32,
    height: f32,
    right: f32,
    pitch: f32,
    down: f32,
    line_cells: usize,
}

impl Placer {
    pub(crate) fn new(em: f32, spacing: f32, (width, height): (f32, f32)) -> Self {
        Self {
            geometry: Geometry {
                em,
                ..Geometry::default()
            },
            spacing,
            height,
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

    pub(crate) fn place(&mut self, width: f32, is_sideways: bool, start: usize) -> RSXform {
        let em = self.geometry.em;
        let advance = if is_sideways { width } else { em };
        if self.down > 0. && self.down + advance > self.height {
            self.right -= self.pitch;
            self.down = 0.;
            self.push_column(start);
        }
        let center = self.right - self.pitch / 2.;
        let place = if is_sideways {
            let baseline = center - em * (BASELINE_FROM_TOP - 0.5);
            RSXform::new(0., 1., (baseline, self.down))
        } else {
            RSXform::new(
                1.,
                0.,
                (center - width / 2., self.down + em * BASELINE_FROM_TOP),
            )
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
