use color_picker::TextField;
use freya::{i18n::t, prelude::*};

use crate::{
    dropdown::{Dropdown, Release, use_dropdown},
    language::without_isolation,
    size_field::SMALL_FONT_SIZE,
    theme::colors,
};

const BUTTON_WIDTH: f32 = 14.;
const BUTTON_LEFT_PADDING: f32 = 1.;
const SLIDER_WIDTH: f32 = 160.;
const SLIDER_HEIGHT: f32 = 18.;
const GAP_BELOW_FIELD: f32 = 3.;
const TRACK_HEIGHT: f32 = 4.;
const THUMB: f32 = 10.;
const INSET: f32 = 10.;
const BOX_BORDERS: f32 = 2.;
const WINDOW_EDGE_GAP: f32 = 4.;
const PAGES: f64 = 10.;
const PLACES: usize = 9;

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

#[derive(Clone, Copy, PartialEq)]
pub(crate) struct SliderRange {
    pub(crate) min: f64,
    pub(crate) max: f64,
    pub(crate) step: f64,
}

impl SliderRange {
    pub(crate) const fn whole(min: i64, max: i64) -> Self {
        Self {
            min: min as f64,
            max: max as f64,
            step: 1.,
        }
    }

    fn clamp(self, value: f64) -> f64 {
        value.max(self.min).min(self.max)
    }

    fn share(self, value: f64) -> f64 {
        (self.clamp(value) - self.min) / (self.max - self.min)
    }

    fn last(self) -> f64 {
        ((self.max - self.min) / self.step).ceil()
    }

    fn position(self, index: f64) -> f64 {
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

    fn index_of(self, value: f64) -> f64 {
        (value - self.min) / self.step
    }

    fn tick_of(self, value: f64) -> Option<f64> {
        let near = self.index_of(value).round();
        (self.position(near) == value).then_some(near)
    }

    fn after(self, value: f64, positions: f64) -> f64 {
        let index = self
            .tick_of(value)
            .unwrap_or_else(|| self.index_of(value).floor());
        self.position(index + positions)
    }

    fn before(self, value: f64, positions: f64) -> f64 {
        let index = self
            .tick_of(value)
            .unwrap_or_else(|| self.index_of(value).ceil());
        self.position(index - positions)
    }

    fn page(self) -> f64 {
        (self.last() / PAGES).round().max(1.)
    }

    fn moved(self, value: f64, key: &Key) -> Option<Option<f64>> {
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

    fn at(self, share: f64) -> f64 {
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

#[derive(PartialEq)]
pub(crate) struct NumberField {
    pub(crate) input: Input,
    pub(crate) name: String,
    pub(crate) range: SliderRange,
    pub(crate) value: f64,
    pub(crate) on_slide: EventHandler<f64>,
    pub(crate) on_step_ended: EventHandler<()>,
    pub(crate) release: Release,
    pub(crate) enabled: bool,
    pub(crate) is_blocked: bool,
}

impl Component for NumberField {
    fn render(&self) -> impl IntoElement {
        let button = use_a11y();
        let dropdown = use_dropdown(button, 1, self.release, self.is_blocked || !self.enabled);
        let mut has_slid = use_state(|| false);
        let (slid, step_ended) = (self.on_slide.clone(), self.on_step_ended.clone());
        let on_slide = EventHandler::new(move |value| {
            has_slid.set(true);
            slid.call(value);
        });
        let on_release = EventHandler::new(move |()| {
            if *has_slid.peek() {
                has_slid.set(false);
                step_ended.call(());
            }
        });
        let on_close = on_release.clone();
        use_side_effect_with_deps(&dropdown.is_open(), move |is_open| {
            if !*is_open {
                on_close.call(());
            }
        });
        let mut row = use_state(|| Row {
            left: 0.,
            top: 0.,
            bottom: 0.,
        });
        let window = *Platform::get().current_window().root_size.read();
        let (offset_x, offset_y) = row.read().box_offset((window.width, window.height));
        let colors = colors();
        let (enabled, is_open) = (self.enabled, dropdown.is_open());
        let button_name = without_isolation(t!("slider-of", name: self.name.clone()));
        rect()
            .child(
                rect()
                    .horizontal()
                    .cross_align(Alignment::Center)
                    .on_sized(move |event: Event<SizedEventData>| {
                        let area = event.area;
                        row.set_if_modified(Row {
                            left: area.min_x(),
                            top: area.min_y(),
                            bottom: area.max_y(),
                        });
                    })
                    .child(TextField::new(self.input.clone()))
                    .child(
                        dropdown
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
                                    .padding((0., 0., 0., BUTTON_LEFT_PADDING))
                                    .cross_align(Alignment::Center)
                                    .color(if self.enabled {
                                        colors.text_secondary
                                    } else {
                                        colors.text_placeholder
                                    })
                                    .child(label().font_size(SMALL_FONT_SIZE).text("▼")),
                                self.enabled,
                                None,
                            )
                            .a11y_role(AccessibilityRole::Button),
                    ),
            )
            .maybe(dropdown.is_open(), |el| {
                el.child(
                    rect()
                        .width(Size::px(0.))
                        .height(Size::px(0.))
                        .offset_x(offset_x)
                        .offset_y(offset_y)
                        .child(
                            dropdown
                                .list(rect().width(Size::px(SLIDER_WIDTH)).child(SliderStrip {
                                    dropdown: dropdown.clone(),
                                    name: self.name.clone(),
                                    range: self.range,
                                    value: self.value,
                                    on_slide,
                                    on_release,
                                }))
                                .a11y_role(AccessibilityRole::Pane),
                        ),
                )
            })
    }
}

#[derive(PartialEq)]
struct SliderStrip {
    dropdown: Dropdown,
    name: String,
    range: SliderRange,
    value: f64,
    on_slide: EventHandler<f64>,
    on_release: EventHandler<()>,
}

impl Component for SliderStrip {
    fn render(&self) -> impl IntoElement {
        let mut area = use_state(Area::default);
        let mut dragging = use_state(|| false);
        let mut sent = use_state(|| None::<f64>);
        let colors = colors();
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
        let on_release = self.on_release.clone();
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
        self.dropdown.control(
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
                .on_global_pointer_up(move |_| {
                    if *dragging.peek() {
                        dragging.set(false);
                        on_release.call(());
                    }
                })
                .child(bar(0., at, colors.active))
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
        )
    }
}
