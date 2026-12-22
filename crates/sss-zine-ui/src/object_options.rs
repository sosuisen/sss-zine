use freya::prelude::*;
use sss_zine_document::ObjectId;

pub(crate) const FIRST_PLACE_GAP: f32 = 8.;

#[derive(Clone, Copy, PartialEq)]
pub(crate) struct ObjectOptions {
    closed: State<bool>,
    corner: State<Option<(f32, f32)>>,
    grab: State<Option<(f32, f32)>>,
}

impl ObjectOptions {
    pub(crate) fn new() -> Self {
        Self {
            closed: use_state(|| false),
            corner: use_state(|| None),
            grab: use_state(|| None),
        }
    }

    pub(crate) fn measure_corner(mut self, right: f32, top: f32) {
        self.corner.set_if_modified(Some((right, top)));
    }

    pub(crate) fn first_place(self, width: f32) -> (f32, f32) {
        let (right, top) = self.corner.read().unwrap_or_else(|| {
            let window = *Platform::get().current_window().root_size.read();
            (window.width, 0.)
        });
        (right - FIRST_PLACE_GAP - width, top + FIRST_PLACE_GAP)
    }

    pub(crate) fn use_open_at_each_selection(self, selected: Option<ObjectId>) {
        use_side_effect_with_deps(&selected, move |_| self.open());
    }

    pub(crate) fn grab(mut self, offset: (f32, f32)) {
        self.grab.set(Some(offset));
    }

    pub(crate) fn grabbed(self) -> Option<(f32, f32)> {
        *self.grab.peek()
    }

    pub(crate) fn release(mut self) {
        self.grab.set_if_modified(None);
    }

    pub(crate) fn is_open(self) -> bool {
        !*self.closed.read()
    }

    pub(crate) fn open(mut self) {
        self.closed.set_if_modified(false);
    }

    pub(crate) fn close(mut self) {
        self.closed.set_if_modified(true);
    }
}
