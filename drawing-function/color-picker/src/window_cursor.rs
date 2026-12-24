use std::{cell::RefCell, collections::HashMap, rc::Rc};

use freya::{prelude::*, winit::window::CustomCursor};

use crate::{
    cursor_picture::{CursorPicture, CursorUnit},
    eyedropper_cursor::{EyedropperCursor, eyedropper_cursor_picture},
};

/// A cursor with a picture of its own, which the window shows.
#[derive(Clone)]
pub struct WindowCursor {
    draw: fn(u16) -> CursorPicture,
    made: Rc<RefCell<HashMap<u16, CustomCursor>>>,
}

impl WindowCursor {
    /// Returns the cursor of the picture that `draw` returns for the side of the square.
    #[must_use]
    pub fn new(draw: fn(u16) -> CursorPicture) -> Self {
        Self {
            draw,
            made: Rc::default(),
        }
    }

    /// Shows the cursor in the window of the component that calls it.
    ///
    /// The window keeps it until the cursor of the OS that the screen asks for changes.
    ///
    /// # Panics
    ///
    /// The window panics if the picture is not a square of RGBA pixels.
    pub fn show(&self) {
        let id = Platform::window_id();
        let Self { draw, made } = self.clone();
        drop(Platform::get().post_callback(move |context| {
            let Some(app) = context.windows.get(&id) else {
                return;
            };
            let unit = if cfg!(target_os = "macos") {
                CursorUnit::Point
            } else {
                CursorUnit::Pixel
            };
            let side = CursorPicture::side_at(app.window().scale_factor(), unit);
            let cursor = made
                .borrow_mut()
                .entry(side)
                .or_insert_with(|| {
                    let CursorPicture { pixels, hot_spot } = draw(side);
                    let source =
                        CustomCursor::from_rgba(pixels, side, side, hot_spot.0, hot_spot.1)
                            .expect("the picture of the cursor is a square of RGBA pixels");
                    context.active_event_loop.create_custom_cursor(source)
                })
                .clone();
            app.window().set_cursor(cursor);
        }));
    }
}

impl EyedropperCursor {
    /// Returns the eyedropper cursor that the window shows.
    #[must_use]
    pub fn of_window() -> Self {
        let cursor = WindowCursor::new(eyedropper_cursor_picture);
        Self::new(move || cursor.show())
    }
}
