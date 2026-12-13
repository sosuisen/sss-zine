use std::{rc::Rc, time::Instant};

/// The clock that the screen reads the time from.
///
/// The entry point hands [`Clock::system`] to [`root`](crate::root).
/// A test hands a clock that it moves by hand.
#[derive(Clone)]
pub struct Clock(Rc<dyn Fn() -> Instant>);

impl Clock {
    /// Returns the clock of the system.
    pub fn system() -> Self {
        Self::new(Instant::now)
    }

    /// Returns the clock that reads the time from `now`.
    pub fn new(now: impl Fn() -> Instant + 'static) -> Self {
        Self(Rc::new(now))
    }

    pub(crate) fn now(&self) -> Instant {
        (self.0)()
    }
}
