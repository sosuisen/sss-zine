use std::{
    cell::{Cell, RefCell},
    rc::{Rc, Weak},
};

use freya::prelude::*;

pub(crate) struct Slot {
    pub(crate) strip: AccessibilityId,
    pub(crate) is_open: Cell<bool>,
    pub(crate) wanted: State<Option<AccessibilityId>>,
}

type Slots = Rc<RefCell<Vec<Weak<Slot>>>>;

/// The sliders of a window, to tell whether one of them is open or has the focus.
///
/// The number fields find it in the context. Without one, the fields tell nobody.
#[derive(Clone, Copy, PartialEq)]
pub struct SliderHost(State<Slots>);

impl SliderHost {
    /// Returns a new list of sliders, put into the context of the component and of its children.
    ///
    /// Call it while the component renders, like other hooks.
    pub fn provide() -> Self {
        let slots = use_state(Slots::default);
        use_provide_context(move || Self(slots))
    }

    /// Returns whether a slider is open.
    ///
    /// Reading it does not render the component again when a slider opens or closes.
    pub fn is_any_open(self) -> bool {
        self.any(|slot| slot.is_open.get())
    }

    /// Returns whether the focus is on an open slider.
    pub fn holds_focus(self) -> bool {
        let focused = *Platform::get()
            .current_window()
            .focused_accessibility_id
            .peek();
        self.any(|slot| slot.strip == focused)
    }

    /// Returns whether a slider still waits for the focus that it asked for.
    ///
    /// Reading it renders the component again when that changes.
    pub fn is_pending(self) -> bool {
        self.any(|slot| slot.wanted.read().is_some())
    }

    fn any(self, test: impl Fn(&Slot) -> bool) -> bool {
        self.0
            .peek()
            .borrow()
            .iter()
            .filter_map(Weak::upgrade)
            .any(|slot| test(&slot))
    }

    pub(crate) fn use_for_slider(slot: Slot) -> Rc<Slot> {
        let shared = use_try_consume::<Self>();
        use_hook(move || {
            let slot = Rc::new(slot);
            if let Some(Self(slots)) = shared {
                let slots = slots.peek();
                let mut slots = slots.borrow_mut();
                slots.retain(|slot| slot.upgrade().is_some());
                slots.push(Rc::downgrade(&slot));
            }
            slot
        })
    }
}
