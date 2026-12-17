use std::{cell::RefCell, rc::Rc};

use freya::prelude::*;
use skia_safe::{AlphaType, Canvas, ColorType, ImageInfo};
use sss_zine_core::RgbColor;

use crate::{
    floating_dialog::LAYER as DIALOG_LAYER,
    format_dialog::{DISABLED_TEXT_COLOR, IDLE_COLOR, SELECTED_COLOR},
    icon_button::{Icon, icon},
    location_of,
    mouse_focus::let_go_after_a_mouse_press,
};

const EYEDROPPER: &str = "スポイト";
const ICON_SIZE: f32 = 16.;
const EDGE: (u8, u8, u8) = (190, 190, 190);
const PICK_LAYER: i16 = DIALOG_LAYER - 1;

struct Session {
    user: usize,
    on_take: EventHandler<RgbColor>,
}

#[derive(Clone, Copy, PartialEq)]
pub(crate) struct Eyedropper {
    session: State<Option<Session>>,
    hovered: State<Option<RgbColor>>,
    sight: State<Sight>,
}

impl Eyedropper {
    pub(crate) fn new() -> Self {
        Self {
            session: use_state(|| None),
            hovered: use_state(|| None),
            sight: use_state(Sight::default),
        }
    }

    pub(crate) fn provide(self) -> Self {
        use_provide_context(move || self)
    }

    pub(crate) fn is_picking(self) -> bool {
        self.session.read().is_some()
    }

    fn take(mut self, color: RgbColor) {
        let session = self.session.write().take();
        self.hovered.set_if_modified(None);
        if let Some(session) = session {
            session.on_take.call(color);
        }
    }

    pub(crate) fn pick_layer(self, sheet: Option<Area>) -> Option<Rect> {
        let sight = self.sight.peek().clone();
        sight.forget();
        let (watcher, hoverer, taker) = (sight.clone(), sight.clone(), sight);
        let mut hovered = self.hovered;
        self.is_picking().then(|| {
            rect()
                .layer(PICK_LAYER)
                .position(Position::new_global().top(0.).left(0.))
                .width(Size::window_percent(100.))
                .height(Size::window_percent(100.))
                .cursor(CursorIcon::Crosshair)
                .background(RenderCallback::new(move |context| {
                    watcher.look(context, sheet);
                }))
                .on_pointer_move(move |event: Event<PointerEventData>| {
                    hovered.set_if_modified(hoverer.color_at(location_of(&event)));
                })
                .on_pointer_leave(move |_| hovered.set_if_modified(None))
                .on_pointer_down(move |event: Event<PointerEventData>| {
                    event.stop_propagation();
                    event.prevent_default();
                    if !event.is_primary() {
                        return;
                    }
                    if let Some(color) = taker.color_at(location_of(&event)) {
                        self.take(color);
                    }
                })
        })
    }
}

#[derive(Clone, Copy)]
pub(crate) struct PanelEyedropper {
    shared: Option<Eyedropper>,
    user: usize,
}

impl PanelEyedropper {
    pub(crate) fn use_for_panel() -> Self {
        Self {
            shared: use_try_consume::<Eyedropper>(),
            user: use_id::<Eyedropper>(),
        }
    }

    fn uses(self, session: &Option<Session>) -> bool {
        session
            .as_ref()
            .is_some_and(|session| session.user == self.user)
    }

    fn state(self) -> Option<bool> {
        self.shared.map(|shared| self.uses(&shared.session.read()))
    }

    fn is_on(self) -> bool {
        self.state() == Some(true)
    }

    pub(crate) fn shown(self, value: RgbColor) -> RgbColor {
        self.shared
            .filter(|_| self.is_on())
            .and_then(|shared| *shared.hovered.read())
            .unwrap_or(value)
    }

    pub(crate) fn toggle(self, on_take: EventHandler<RgbColor>) {
        if let Some(mut shared) = self.shared {
            let is_on = self.uses(&shared.session.peek());
            shared.session.set((!is_on).then_some(Session {
                user: self.user,
                on_take,
            }));
            shared.hovered.set_if_modified(None);
        }
    }

    pub(crate) fn stop(self) {
        let user = self
            .shared
            .filter(|shared| self.uses(&shared.session.peek()));
        if let Some(mut shared) = user {
            shared.session.set(None);
            shared.hovered.set_if_modified(None);
        }
    }
}

#[derive(Clone, Default)]
struct Sight(Rc<RefCell<Option<Seen>>>);

impl Sight {
    fn forget(&self) {
        self.0.borrow_mut().take();
    }

    fn look(&self, context: &mut FillRenderContext, sheet: Option<Area>) {
        let RenderTarget::Background { canvas, .. } = &context.target else {
            return;
        };
        let scale = context.scale_factor as f32;
        let mut kept = self.0.borrow_mut();
        if kept.as_ref().is_none_or(|seen| seen.scale != scale) {
            *kept = sheet.and_then(|sheet| Seen::read(canvas, sheet, scale));
        }
    }

    fn color_at(&self, at: (f32, f32)) -> Option<RgbColor> {
        self.0.borrow().as_ref()?.color_at(at)
    }
}

struct Seen {
    left: i32,
    top: i32,
    width: i32,
    height: i32,
    scale: f32,
    pixels: Vec<u8>,
}

impl Seen {
    fn read(canvas: &Canvas, area: Area, scale: f32) -> Option<Self> {
        #[cfg(feature = "testing")]
        counts::SHEET_READS.set(counts::SHEET_READS.get() + 1);
        let area = area.scale(scale, scale).round_in().to_i32();
        let (width, height) = (area.width(), area.height());
        let row = usize::try_from(width).ok()? * 4;
        let mut pixels = vec![0; row * usize::try_from(height).ok()?];
        let info = ImageInfo::new(
            (width, height),
            ColorType::RGBA8888,
            AlphaType::Unpremul,
            None,
        );
        canvas
            .read_pixels(&info, &mut pixels, row, (area.min_x(), area.min_y()))
            .then_some(Self {
                left: area.min_x(),
                top: area.min_y(),
                width,
                height,
                scale,
                pixels,
            })
    }

    fn color_at(&self, at: (f32, f32)) -> Option<RgbColor> {
        let x = (at.0 * self.scale).floor() as i32 - self.left;
        let y = (at.1 * self.scale).floor() as i32 - self.top;
        if !(0..self.width).contains(&x) || !(0..self.height).contains(&y) {
            return None;
        }
        let start = usize::try_from((y * self.width + x) * 4).ok()?;
        let pixel = self.pixels.get(start..start + 3)?;
        Some(RgbColor::new(pixel[0], pixel[1], pixel[2]))
    }
}

pub(crate) fn eyedropper_button(
    dropper: PanelEyedropper,
    focus: AccessibilityId,
    on_press: impl Fn() + 'static,
) -> TooltipContainer {
    let state = dropper.state();
    let is_enabled = state.is_some();
    let is_on = state == Some(true);
    let (background, color) = match state {
        None => (IDLE_COLOR, DISABLED_TEXT_COLOR),
        Some(true) => (SELECTED_COLOR, (255, 255, 255)),
        Some(false) => (IDLE_COLOR, (0, 0, 0)),
    };
    TooltipContainer::new(Tooltip::new_text(EYEDROPPER)).child(
        rect()
            .a11y_id(focus)
            .a11y_role(AccessibilityRole::Button)
            .a11y_alt(EYEDROPPER)
            .a11y_enabled(is_enabled)
            .a11y_focusable(is_enabled)
            .a11y_builder(move |node| node.set_toggled(is_on.into()))
            .padding(4.)
            .corner_radius(4.)
            .background(background)
            .border(
                Border::new()
                    .fill(if focus.is_focused() {
                        SELECTED_COLOR
                    } else {
                        EDGE
                    })
                    .width(1.)
                    .alignment(BorderAlignment::Inner),
            )
            .maybe(is_enabled, |el| {
                el.on_press(move |event: Event<PressEventData>| {
                    let_go_after_a_mouse_press(&event);
                    on_press();
                })
            })
            .child(icon(Icon::Eyedropper, ICON_SIZE).color(color)),
    )
}

#[cfg(feature = "testing")]
mod counts {
    use std::cell::Cell;

    thread_local! {
        pub(super) static SHEET_READS: Cell<usize> = const { Cell::new(0) };
    }

    /// Returns how many times the eyedroppers on this thread have read the pixels of the sheet
    /// back from the screen.
    pub fn sheet_reads() -> usize {
        SHEET_READS.get()
    }
}

#[cfg(feature = "testing")]
pub use counts::sheet_reads;
