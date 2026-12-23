use color_picker::{HoverLook, Hoverable, TextField};
use freya::prelude::*;

use crate::{
    SliderRange,
    popup::{Popup, use_popup},
};

const BUTTON_FONT_SIZE: f32 = 8.;

const BUTTON_WIDTH: f32 = 8.;
const BUTTON_HEIGHT: f32 = 16.;
const BUTTON_LEFT_PADDING: f32 = 1.;
const SLIDER_WIDTH: f32 = 160.;
const SLIDER_HEIGHT: f32 = 18.;
const GAP_BELOW_FIELD: f32 = 3.;
const TRACK_HEIGHT: f32 = 4.;
const THUMB: f32 = 10.;
const INSET: f32 = 10.;
const BOX_BORDERS: f32 = 2.;
const WINDOW_EDGE_GAP: f32 = 4.;

#[derive(Clone, Copy, PartialEq)]
struct Row {
    left: f32,
    top: f32,
    bottom: f32,
}

impl Row {
    fn box_offset(self, window: (f32, f32)) -> (f32, f32) {
        let past_right = window.0 - WINDOW_EDGE_GAP - (self.left + SLIDER_WIDTH);
        let x = past_right
            .min(0.)
            .max(WINDOW_EDGE_GAP.min(self.left) - self.left);
        let height = SLIDER_HEIGHT + BOX_BORDERS;
        let fits_below = self.bottom + GAP_BELOW_FIELD + height <= window.1 - WINDOW_EDGE_GAP;
        let fits_above = self.top - GAP_BELOW_FIELD - height >= WINDOW_EDGE_GAP;
        let y = if fits_below || !fits_above {
            GAP_BELOW_FIELD
        } else {
            -(self.bottom - self.top + GAP_BELOW_FIELD + height)
        };
        (x, y)
    }
}

/// A number field: an input with a ▼ button that opens a slider just below the field.
///
/// The pointer opens the slider with the button, and the keyboard with Alt+↓ in the input.
/// Tab does not stop at the button.
/// The slider sends each value that it is moved to, by the pointer or by the keys.
/// Enter, Tab and Esc close it, and so does a press outside it.
/// Enter gives the focus back to the input when the keyboard opened the slider.
/// Esc and a press outside take the focus away from the field.
#[derive(PartialEq)]
pub struct NumberField {
    input: Input,
    input_id: AccessibilityId,
    on_pre_key_down: Option<Callback<Event<KeyboardEventData>, bool>>,
    name: String,
    button_name: String,
    range: SliderRange,
    value: f64,
    on_slide: EventHandler<f64>,
    on_step_ended: Option<EventHandler<()>>,
    enabled: bool,
    is_blocked: bool,
    own_undo: bool,
}

impl NumberField {
    /// Returns a field whose slider runs over `range` and sends each value to `on_slide`.
    ///
    /// The field gives `input_id` to `input`, in place of the id that `input` may have.
    /// Alt+↓ opens the slider while this input has the focus, and Enter on the slider gives the
    /// focus back to it.
    /// The thumb starts at the smallest value of `range`, and the field can be pressed.
    #[must_use]
    pub fn new(
        input: Input,
        input_id: AccessibilityId,
        range: SliderRange,
        on_slide: EventHandler<f64>,
    ) -> Self {
        Self {
            input,
            input_id,
            on_pre_key_down: None,
            name: String::new(),
            button_name: String::new(),
            value: range.min,
            range,
            on_slide,
            on_step_ended: None,
            enabled: true,
            is_blocked: false,
            own_undo: true,
        }
    }

    /// Returns the field with `name` as the name of its slider for assistive technology.
    #[must_use]
    pub fn name(mut self, name: impl Into<String>) -> Self {
        self.name = name.into();
        self
    }

    /// Returns the field with `name` as the name of its ▼ button for assistive technology.
    #[must_use]
    pub fn button_name(mut self, name: impl Into<String>) -> Self {
        self.button_name = name.into();
        self
    }

    /// Returns the field with its thumb at `value`.
    #[must_use]
    pub const fn value(mut self, value: f64) -> Self {
        self.value = value;
        self
    }

    /// Returns the field that hands each key of its input to `keys` before the input.
    ///
    /// It takes the place of [`Input::on_pre_key_down`], which the field sets itself.
    /// Without it, the input keeps the keys of a plain input.
    /// Alt+↓ does not reach `keys`.
    #[must_use]
    pub fn on_pre_key_down(
        mut self,
        keys: impl Fn(Event<KeyboardEventData>) -> bool + 'static,
    ) -> Self {
        self.on_pre_key_down = Some(Callback::new(keys));
        self
    }

    /// Returns the field that calls `on_step_ended` when a slide ends: when the pointer lets go
    /// of the slider, or when the slider closes, after at least one value was sent.
    #[must_use]
    pub fn on_step_ended(mut self, on_step_ended: EventHandler<()>) -> Self {
        self.on_step_ended = Some(on_step_ended);
        self
    }

    /// Returns the field whose ▼ button can be pressed only when `enabled` is true.
    #[must_use]
    pub const fn enabled(mut self, enabled: bool) -> Self {
        self.enabled = enabled;
        self
    }

    /// Returns the field whose slider stays closed while `blocked` is true, such as under a
    /// modal dialog.
    #[must_use]
    pub const fn blocked(mut self, blocked: bool) -> Self {
        self.is_blocked = blocked;
        self
    }

    /// Returns the field with its own undo when `own_undo` is true, as it is at the start.
    ///
    /// With its own undo, the field takes the undo and redo keys and takes back its own characters:
    /// Ctrl+Z, Ctrl+Y and Ctrl+Shift+Z, or the same with Cmd on macOS.
    /// Without it, the field does not take these keys. They go on to the window, and the caller
    /// handles them.
    #[must_use]
    pub const fn own_undo(mut self, own_undo: bool) -> Self {
        self.own_undo = own_undo;
        self
    }
}

fn plain_input_key(event: &Event<KeyboardEventData>) -> bool {
    match &event.key {
        Key::Named(NamedKey::Enter | NamedKey::Escape | NamedKey::Shift) => true,
        Key::Named(NamedKey::Tab) => false,
        _ => {
            event.stop_propagation();
            event.prevent_default();
            true
        }
    }
}

impl NumberField {
    fn input_with_keys(&self, popup: &Popup) -> Input {
        let (keys, popup) = (self.on_pre_key_down.clone(), popup.clone());
        self.input.clone().a11y_id(self.input_id).on_pre_key_down(
            move |event: Event<KeyboardEventData>| {
                if event.key == Key::Named(NamedKey::ArrowDown) && event.modifiers == Modifiers::ALT
                {
                    event.stop_propagation();
                    event.prevent_default();
                    popup.open_by_key();
                    return false;
                }
                match &keys {
                    Some(keys) => keys.call(event),
                    None => plain_input_key(&event),
                }
            },
        )
    }
}

impl Component for NumberField {
    fn render(&self) -> impl IntoElement {
        let popup = use_popup(self.input_id, self.is_blocked || !self.enabled);
        let mut row = use_state(|| Row {
            left: 0.,
            top: 0.,
            bottom: 0.,
        });
        let window = *Platform::get().current_window().root_size.read();
        let (offset_x, offset_y) = row.read().box_offset((window.width, window.height));
        let colors = get_theme_or_default().read().colors.clone();
        let (enabled, is_open) = (self.enabled, popup.is_open());
        let button_name = self.button_name.clone();
        let input = TextField::new(self.input_with_keys(&popup)).own_undo(self.own_undo);
        let (on_slide, on_release) =
            use_slide_steps(&self.on_slide, self.on_step_ended.clone(), is_open);
        rect()
            .child(
                rect()
                    .horizontal()
                    .cross_align(Alignment::End)
                    .on_sized(move |event: Event<SizedEventData>| {
                        let area = event.area;
                        row.set_if_modified(Row {
                            left: area.min_x(),
                            top: area.min_y(),
                            bottom: area.max_y(),
                        });
                    })
                    .child(input)
                    .child(
                        popup
                            .button(
                                rect()
                                    .a11y_alt(button_name)
                                    .a11y_builder(move |node| {
                                        if !enabled {
                                            node.set_disabled();
                                        }
                                        node.set_expanded(is_open);
                                    })
                                    .width(Size::px(BUTTON_WIDTH))
                                    .height(Size::px(BUTTON_HEIGHT))
                                    .padding((0., 0., 0., BUTTON_LEFT_PADDING))
                                    .main_align(Alignment::End)
                                    .color(if self.enabled {
                                        colors.text_secondary
                                    } else {
                                        colors.text_placeholder
                                    })
                                    .child(label().font_size(BUTTON_FONT_SIZE).text("▼")),
                                self.enabled,
                            )
                            .look(HoverLook::Text(colors.text_primary)),
                    ),
            )
            .maybe(popup.is_open(), |el| {
                el.child(
                    rect()
                        .width(Size::px(0.))
                        .height(Size::px(0.))
                        .offset_x(offset_x)
                        .offset_y(offset_y)
                        .child(popup.list(rect().width(Size::px(SLIDER_WIDTH)).child(
                            SliderStrip {
                                popup: popup.clone(),
                                name: self.name.clone(),
                                range: self.range,
                                value: self.value,
                                on_slide,
                                on_release,
                            },
                        ))),
                )
            })
    }
}

#[derive(PartialEq)]
struct SliderStrip {
    popup: Popup,
    name: String,
    range: SliderRange,
    value: f64,
    on_slide: EventHandler<f64>,
    on_release: EventHandler<()>,
}

fn use_slide_steps(
    on_slide: &EventHandler<f64>,
    on_step_ended: Option<EventHandler<()>>,
    is_open: bool,
) -> (EventHandler<f64>, EventHandler<()>) {
    let mut has_slid = use_state(|| false);
    let slid = on_slide.clone();
    let on_slide = EventHandler::new(move |value| {
        has_slid.set(true);
        slid.call(value);
    });
    let on_release = EventHandler::new(move |()| {
        if *has_slid.peek() {
            has_slid.set(false);
            if let Some(on_step_ended) = &on_step_ended {
                on_step_ended.call(());
            }
        }
    });
    let on_close = on_release.clone();
    use_side_effect_with_deps(&is_open, move |is_open| {
        if !*is_open {
            on_close.call(());
        }
    });
    (on_slide, on_release)
}

impl Component for SliderStrip {
    fn render(&self) -> impl IntoElement {
        let mut area = use_state(Area::default);
        let mut dragging = use_state(|| false);
        let mut sent = use_state(|| None::<f64>);
        let colors = get_theme_or_default().read().colors.clone();
        let range = self.range;
        let value = if *sent.read() == Some(range.min) && self.value == range.max {
            range.min
        } else {
            self.value
        };
        let length = (area.read().width() - 2. * INSET).max(0.);
        let at = range.share(value) as f32 * length;
        let bar = |left: f32, width: f32, color: Color| {
            rect()
                .position(
                    Position::new_absolute()
                        .left(INSET + left)
                        .top((SLIDER_HEIGHT - TRACK_HEIGHT) / 2.),
                )
                .width(Size::px(width))
                .height(Size::px(TRACK_HEIGHT))
                .corner_radius(TRACK_HEIGHT / 2.)
                .background(color)
        };
        let keyed = self.on_slide.clone();
        let on_slide = self.on_slide.clone();
        let mut slide_to = move |x: f64, always: bool| {
            let area = *area.peek();
            let length = area.width() - 2. * INSET;
            let slid = range.at((x - f64::from(area.min_x() + INSET)) / f64::from(length));
            if always || *sent.peek() != Some(slid) {
                sent.set(Some(slid));
                on_slide.call(slid);
            }
        };
        let thumb = rect()
            .position(
                Position::new_absolute()
                    .left(INSET + at - THUMB / 2.)
                    .top((SLIDER_HEIGHT - THUMB) / 2.),
            )
            .width(Size::px(THUMB))
            .height(Size::px(THUMB))
            .corner_radius(THUMB / 2.)
            .background(colors.text_primary)
            .layer(Layer::Relative(1));
        Hoverable::new(
            self.popup.control(
                rect()
                    .a11y_role(AccessibilityRole::Slider)
                    .a11y_alt(self.name.clone())
                    .a11y_builder(move |node| {
                        node.set_numeric_value(range.clamp(value));
                        node.set_min_numeric_value(range.min);
                        node.set_max_numeric_value(range.max);
                        node.set_numeric_value_step(range.step);
                    })
                    .width(Size::fill())
                    .height(Size::px(SLIDER_HEIGHT))
                    .on_sized(move |event: Event<SizedEventData>| area.set_if_modified(event.area))
                    .on_pointer_down({
                        let mut slide_to = slide_to.clone();
                        move |event: Event<PointerEventData>| {
                            if !event.data().is_primary() {
                                return;
                            }
                            dragging.set(true);
                            slide_to(event.global_location().x, true);
                        }
                    })
                    .on_global_pointer_move(move |event: Event<PointerEventData>| {
                        if *dragging.peek() {
                            slide_to(event.global_location().x, false);
                        }
                    })
                    .on_global_pointer_up({
                        let on_release = self.on_release.clone();
                        move |_| {
                            if *dragging.peek() {
                                dragging.set(false);
                                on_release.call(());
                            }
                        }
                    })
                    .child(bar(0., at, crate::FILL_COLOR))
                    .child(bar(at, length - at, colors.border))
                    .child(thumb),
                move |key: &Key| {
                    let Some(moved) = range.moved(value, key) else {
                        return false;
                    };
                    if let Some(target) = moved {
                        let mut sent = sent;
                        sent.set(Some(target));
                        keyed.call(target);
                    }
                    true
                },
            ),
        )
        .look(HoverLook::Edge)
    }
}
