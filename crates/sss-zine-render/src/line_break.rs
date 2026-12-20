use std::ops::Range;

#[derive(Clone, Copy, Debug, PartialEq)]
pub(crate) struct Unit {
    pub(crate) extent: f32,
}

pub(crate) fn break_lines(units: &[Unit], limit: f32) -> Vec<Range<usize>> {
    let mut lines = Vec::new();
    let mut start = 0;
    while start < units.len() {
        let end = line_end(units, start, limit);
        lines.push(start..end);
        start = end;
    }
    if lines.is_empty() {
        lines.push(0..0);
    }
    lines
}

fn line_end(units: &[Unit], start: usize, limit: f32) -> usize {
    let mut used = 0.;
    for (index, unit) in units.iter().enumerate().skip(start) {
        if index > start && used + unit.extent > limit {
            return index;
        }
        used += unit.extent;
    }
    units.len()
}
