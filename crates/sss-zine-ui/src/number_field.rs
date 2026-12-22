use freya::{i18n::t, prelude::*};

use crate::{
    dropdown::{Dropdown, Release, use_dropdown},
    language::without_isolation,
    size_field::SMALL_FONT_SIZE,
    theme::colors,
};

const BUTTON_WIDTH: f32 = 14.;
const BUTTON_LEFT_PADDING: f32 = 1.;
const MIN_SLIDER_WIDTH: f32 = 160.;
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
    right: f32,
    bottom: f32,
}

impl Row {
    fn box_offset(self, window: (f32, f32)) -> (f32, f32) {
        let width = self.box_width();
        let past_right = window.0 - WINDOW_EDGE_GAP - (self.left + width);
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

    fn box_width(self) -> f32 {
        (self.right - self.left).max(MIN_SLIDER_WIDTH)
    }
}

#[derive(Clone, Copy, PartialEq)]
pub(crate) struct SliderRange {
    pub(crate) min: i64,
    pub(crate) max: i64,
    pub(crate) step: f64,
}

impl SliderRange {
    pub(crate) const fn whole(min: i64, max: i64) -> Self {
        Self { min, max, step: 1. }
    }

    fn clamp(self, value: i64) -> i64 {
        value.clamp(self.min, self.max)
    }

    fn share(self, value: i64) -> f32 {
        (self.clamp(value) - self.min) as f32 / (self.max - self.min) as f32
    }

    fn moved(self, value: i64, key: &Key) -> Option<Option<i64>> {
        let (target, direction) = match key {
            Key::Named(NamedKey::ArrowRight | NamedKey::ArrowUp) => {
                (self.clamp(self.clamp(value) + 1), 1)
            }
            Key::Named(NamedKey::ArrowLeft | NamedKey::ArrowDown) => {
                (self.clamp(self.clamp(value) - 1), -1)
            }
            Key::Named(NamedKey::End) => (self.max, 1),
            Key::Named(NamedKey::Home) => (self.min, -1),
            _ => return None,
        };
        Some(((target - value).signum() == direction).then_some(target))
    }

    fn at(self, share: f32) -> i64 {
        self.min + (share.clamp(0., 1.) * (self.max - self.min) as f32).round() as i64
    }
}

#[derive(PartialEq)]
pub(crate) struct NumberField {
    pub(crate) input: Input,
    pub(crate) name: String,
    pub(crate) range: SliderRange,
    pub(crate) value: i64,
    pub(crate) on_slide: EventHandler<i64>,
    pub(crate) release: Release,
    pub(crate) enabled: bool,
    pub(crate) is_blocked: bool,
}

impl Component for NumberField {
    fn render(&self) -> impl IntoElement {
        let button = use_a11y();
        let dropdown = use_dropdown(button, 1, self.release, self.is_blocked || !self.enabled);
        let mut row = use_state(|| Row {
            left: 0.,
            top: 0.,
            right: 0.,
            bottom: 0.,
        });
        let window = *Platform::get().current_window().root_size.read();
        let (offset_x, offset_y) = row.read().box_offset((window.width, window.height));
        let colors = colors();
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
                            right: area.max_x(),
                            bottom: area.max_y(),
                        });
                    })
                    .child(self.input.clone())
                    .child(
                        dropdown
                            .button(
                                rect()
                                    .a11y_alt(button_name)
                                    .maybe(!self.enabled, |el| {
                                        el.a11y_builder(|node| node.set_disabled())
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
                            dropdown.list(rect().width(Size::px(row.read().box_width())).child(
                                SliderStrip {
                                    dropdown: dropdown.clone(),
                                    name: self.name.clone(),
                                    range: self.range,
                                    value: self.value,
                                    on_slide: self.on_slide.clone(),
                                },
                            )),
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
    value: i64,
    on_slide: EventHandler<i64>,
}

impl Component for SliderStrip {
    fn render(&self) -> impl IntoElement {
        let mut area = use_state(Area::default);
        let mut dragging = use_state(|| false);
        let colors = colors();
        let (range, value) = (self.range, self.value);
        let length = (area.read().width() - 2. * INSET).max(0.);
        let at = range.share(value) * length;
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
        let slide_to = move |x: f64| {
            let area = *area.peek();
            let length = area.width() - 2. * INSET;
            if length > 0. {
                on_slide.call(range.at((x as f32 - area.min_x() - INSET) / length));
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
                    node.set_numeric_value(range.clamp(value) as f64 * range.step);
                    node.set_min_numeric_value(range.min as f64 * range.step);
                    node.set_max_numeric_value(range.max as f64 * range.step);
                    node.set_numeric_value_step(range.step);
                })
                .width(Size::fill())
                .height(Size::px(SLIDER_HEIGHT))
                .on_sized(move |event: Event<SizedEventData>| area.set_if_modified(event.area))
                .on_pointer_down({
                    let slide_to = slide_to.clone();
                    move |event: Event<PointerEventData>| {
                        if !event.data().is_primary() {
                            return;
                        }
                        dragging.set(true);
                        slide_to(event.global_location().x);
                    }
                })
                .on_global_pointer_move(move |event: Event<PointerEventData>| {
                    if *dragging.peek() {
                        slide_to(event.global_location().x);
                    }
                })
                .on_global_pointer_up(move |_| dragging.set_if_modified(false))
                .child(bar(0., at, colors.active))
                .child(bar(at, length - at, colors.border))
                .child(thumb),
            move |key: &Key| {
                let Some(moved) = range.moved(value, key) else {
                    return false;
                };
                if let Some(target) = moved {
                    keyed.call(target);
                }
                true
            },
        )
    }
}
