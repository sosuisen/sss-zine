use freya::prelude::*;

const PAGES: f64 = 10.;
const PLACES: usize = 9;

/// The values that a slider runs over.
///
/// The slider runs from `min` at its left end to `max` at its right end.
/// Its positions in between are `min` plus a multiple of `step`, so `max` is one even when it is
/// not such a multiple.
///
/// `min` and `max` must be finite with `min` below `max`, and `step` must be above 0.
/// Otherwise, the thumb and the keys of the slider have no sensible position.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct SliderRange {
    /// The value at the left end.
    pub min: f64,
    /// The value at the right end.
    pub max: f64,
    /// The distance between two positions next to each other.
    pub step: f64,
}

impl SliderRange {
    /// Returns the range from `min` to `max` in steps of 1.
    #[must_use]
    pub const fn whole(min: i64, max: i64) -> Self {
        Self {
            min: min as f64,
            max: max as f64,
            step: 1.,
        }
    }

    pub(crate) fn clamp(self, value: f64) -> f64 {
        value.max(self.min).min(self.max)
    }

    pub(crate) fn share(self, value: f64) -> f64 {
        (self.clamp(value) - self.min) / (self.max - self.min)
    }

    pub(crate) fn last(self) -> f64 {
        ((self.max - self.min) / self.step).ceil()
    }

    pub(crate) fn position(self, index: f64) -> f64 {
        if index <= 0. {
            return self.min;
        }
        if index >= self.last() {
            return self.max;
        }
        let value = self.min + index * self.step;
        let tidy = format!("{value:.PLACES$}").parse::<f64>().unwrap_or(value) + 0.;
        self.clamp(tidy)
    }

    pub(crate) fn index_of(self, value: f64) -> f64 {
        (value - self.min) / self.step
    }

    pub(crate) fn tick_of(self, value: f64) -> Option<f64> {
        let near = self.index_of(value).round();
        (self.position(near) == value).then_some(near)
    }

    pub(crate) fn after(self, value: f64, positions: f64) -> f64 {
        let index = self
            .tick_of(value)
            .unwrap_or_else(|| self.index_of(value).floor());
        self.position(index + positions)
    }

    pub(crate) fn before(self, value: f64, positions: f64) -> f64 {
        let index = self
            .tick_of(value)
            .unwrap_or_else(|| self.index_of(value).ceil());
        self.position(index - positions)
    }

    pub(crate) fn page(self) -> f64 {
        (self.last() / PAGES).round().max(1.)
    }

    pub(crate) fn moved(self, value: f64, key: &Key) -> Option<Option<f64>> {
        let at = self.clamp(value);
        let (target, is_up) = match key {
            Key::Named(NamedKey::ArrowRight | NamedKey::ArrowUp) => (self.after(at, 1.), true),
            Key::Named(NamedKey::ArrowLeft | NamedKey::ArrowDown) => (self.before(at, 1.), false),
            Key::Named(NamedKey::PageUp) => (self.after(at, self.page()), true),
            Key::Named(NamedKey::PageDown) => (self.before(at, self.page()), false),
            Key::Named(NamedKey::End) => (self.max, true),
            Key::Named(NamedKey::Home) => (self.min, false),
            _ => return None,
        };
        let moves = if is_up {
            target > value
        } else {
            target < value
        };
        Some(moves.then_some(target))
    }

    pub(crate) fn at(self, share: f64) -> f64 {
        let share = if share.is_nan() {
            0.
        } else {
            share.clamp(0., 1.)
        };
        let wanted = self.min + share * (self.max - self.min);
        let near = self.position(self.index_of(wanted).round());
        if (self.max - wanted).abs() < (wanted - near).abs() {
            self.max
        } else {
            near
        }
    }
}
