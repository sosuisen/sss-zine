use skia_safe::RSXform;

use crate::geometry::{Axes, Cell, Geometry, Line};

pub(crate) const BASELINE_FROM_TOP: f32 = 0.88;

#[derive(Clone, Copy, Default)]
pub(crate) struct Step {
    pub(crate) starts_column: bool,
    pub(crate) is_trailing: bool,
    pub(crate) widening: f32,
    pub(crate) space_widening: f32,
    pub(crate) squeeze: f32,
    pub(crate) pulled_back: f32,
}

pub(crate) struct Placer {
    pub(crate) geometry: Geometry,
    spacing: f32,
    right: f32,
    height: f32,
    pitch: f32,
    down: f32,
    shown_end: f32,
    line_cells: usize,
    empty_start: f32,
}

impl Placer {
    pub(crate) fn new(
        em: f32,
        spacing: f32,
        (width, height): (f32, f32),
        empty_start: f32,
    ) -> Self {
        Self {
            geometry: Geometry {
                axes: Axes::Vertical,
                em,
                ..Geometry::default()
            },
            spacing,
            right: width,
            height,
            pitch: 0.,
            down: 0.,
            shown_end: 0.,
            line_cells: 0,
            empty_start,
        }
    }

    pub(crate) fn start_line(&mut self, first: usize, pitch: f32) {
        self.pitch = pitch;
        self.down = 0.;
        self.shown_end = 0.;
        self.line_cells = self.geometry.cells.len();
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
        let advance = if is_sideways { width } else { em } - step.squeeze + step.space_widening;
        if step.starts_column {
            self.right -= self.pitch;
            self.down = 0.;
            self.shown_end = 0.;
            self.push_column(start);
        }
        self.down += step.widening;
        let center = self.right - self.pitch / 2.;
        let top = self.down - step.pulled_back;
        let place = if is_sideways {
            let baseline = center - em * (BASELINE_FROM_TOP - 0.5);
            RSXform::new(0., 1., (baseline, top))
        } else {
            RSXform::new(1., 0., (center - width / 2., top + em * BASELINE_FROM_TOP))
        };
        let (mut from, mut to) = (self.down, self.down + advance);
        if step.is_trailing {
            let edge = self.shown_end.max(self.height) + em;
            (from, to) = (from.min(edge), to.min(edge));
        } else {
            self.shown_end = to;
        }
        self.geometry.cells.push(Cell {
            start,
            end: start,
            line: self.geometry.lines.len() - 1,
            from,
            to,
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
            let line = &mut self.geometry.lines[cell.line];
            line.last = line.last.max(cell.end);
        }
        let last = self.geometry.lines.len() - 1;
        let line = &mut self.geometry.lines[last];
        line.last = line.last.max(end);
        self.right -= self.pitch;
        self.down = 0.;
    }
}
