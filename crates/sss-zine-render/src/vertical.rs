use skia_safe::RSXform;

use crate::{
    geometry::{Axes, Cell, Geometry, Line},
    line_break::Place,
};

pub(crate) const BASELINE_FROM_TOP: f32 = 0.88;

#[derive(Clone, Copy, Default)]
pub(crate) struct Step {
    pub(crate) starts_column: bool,
    pub(crate) place: Place,
}

pub(crate) struct Placer {
    pub(crate) geometry: Geometry,
    right: f32,
    pitch: f32,
    line_cells: usize,
    line_columns: usize,
    empty_start: f32,
}

impl Placer {
    pub(crate) fn new(em: f32, width: f32, empty_start: f32) -> Self {
        Self {
            geometry: Geometry {
                axes: Axes::Vertical,
                em,
                ..Geometry::default()
            },
            right: width,
            pitch: 0.,
            line_cells: 0,
            line_columns: 0,
            empty_start,
        }
    }

    pub(crate) fn start_line(&mut self, first: usize, pitch: f32) {
        self.pitch = pitch;
        self.line_cells = self.geometry.cells.len();
        self.line_columns = self.geometry.lines.len();
        self.push_column(first);
    }

    fn push_column(&mut self, first: usize) {
        let center = self.right - self.pitch / 2.;
        let half = self.geometry.em / 2.;
        self.geometry.lines.push(Line {
            near: -self.right,
            far: self.pitch - self.right,
            baseline: -center,
            bar: (-center - half, half - center),
            origin: self.empty_start,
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
        if step.starts_column {
            self.right -= self.pitch;
            self.push_column(start);
        }
        let center = self.right - self.pitch / 2.;
        let top = step.place.ink;
        let place = if is_sideways {
            let baseline = center - em * (BASELINE_FROM_TOP - 0.5);
            RSXform::new(0., 1., (baseline, top))
        } else {
            RSXform::new(1., 0., (center - width / 2., top + em * BASELINE_FROM_TOP))
        };
        self.geometry.cells.push(Cell {
            start,
            end: start,
            line: self.geometry.lines.len() - 1,
            from: step.place.from,
            to: step.place.to,
        });
        place
    }

    pub(crate) fn end_line(&mut self, end: usize) {
        let cells = &mut self.geometry.cells[self.line_cells..];
        let mut starts: Vec<usize> = cells.iter().map(|cell| cell.start).collect();
        starts.sort_unstable();
        for cell in cells.iter_mut() {
            cell.end = starts
                .get(starts.partition_point(|start| *start <= cell.start))
                .copied()
                .unwrap_or(end);
        }
        let columns = self.line_columns..self.geometry.lines.len();
        let mut is_held = vec![false; columns.len()];
        for cell in cells.iter() {
            let line = &mut self.geometry.lines[cell.line];
            let held = &mut is_held[cell.line - columns.start];
            if *held {
                line.first = line.first.min(cell.start);
                line.last = line.last.max(cell.end);
            } else {
                line.first = cell.start;
                line.last = cell.end;
                *held = true;
            }
        }
        if cells.is_empty() {
            let line = &mut self.geometry.lines[columns.start];
            line.last = end;
        }
        self.right -= self.pitch;
    }
}
