use freya::{prelude::*, torin::prelude::Point2D};
use sss_zine_core::{Hsv, RgbColor, RgbaColor};

use crate::{rgb::color_of, text_editor::is_field_key};

pub(crate) const PANEL: &str = "色を選ぶパネル";
const SQUARE: &str = "彩度と明度";
const HUE: &str = "色相";
const HEX: &str = "HEX";
const WIDTH: f32 = 260.;
const SQUARE_HEIGHT: f32 = 140.;
const BAR_HEIGHT: f32 = 14.;
const SWATCH: (f32, f32) = (40., 24.);
const THUMB: f32 = 12.;
const BORDER: (u8, u8, u8) = (200, 200, 200);

#[derive(Debug, Clone, Copy, PartialEq)]
pub(crate) struct PanelColor {
    pub(crate) rgb: RgbColor,
    pub(crate) alpha: Option<u8>,
}

impl PanelColor {
    pub(crate) fn opaque(rgb: RgbColor) -> Self {
        Self { rgb, alpha: None }
    }

    fn code(self) -> String {
        match self.alpha {
            Some(alpha) => RgbaColor::new(self.rgb, alpha).to_hex(),
            None => self.rgb.to_hex(),
        }
    }

    fn parse(text: &str, alpha: Option<u8>) -> Option<Self> {
        match alpha {
            Some(_) => RgbaColor::parse(text).ok().map(|color| Self {
                rgb: color.rgb(),
                alpha: Some(color.alpha()),
            }),
            None => RgbColor::parse(text).ok().map(Self::opaque),
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Default)]
enum Drag {
    #[default]
    None,
    Square,
    Hue,
}

#[derive(Clone)]
struct Picking {
    hsv: State<Hsv>,
    known: State<PanelColor>,
    hex: State<String>,
    on_change: EventHandler<PanelColor>,
}

impl Picking {
    fn pick(&self, hsv: Hsv) {
        let mut chosen = self.hsv;
        chosen.set(hsv);
        let color = PanelColor {
            rgb: hsv.to_rgb(),
            alpha: self.known.peek().alpha,
        };
        self.choose(color);
    }

    fn choose(&self, color: PanelColor) {
        self.show(color);
        self.on_change.call(color);
    }

    fn typed(&self, color: PanelColor) {
        let (mut hsv, mut known) = (self.hsv, self.known);
        hsv.set(Hsv::of(color.rgb));
        known.set(color);
        self.on_change.call(color);
    }

    fn show(&self, color: PanelColor) {
        let (mut known, mut hex) = (self.known, self.hex);
        known.set(color);
        hex.set(color.code());
    }

    fn follow(&self, color: PanelColor) {
        if *self.known.peek() != color {
            let mut hsv = self.hsv;
            hsv.set(Hsv::of(color.rgb));
            self.show(color);
        }
    }
}

#[derive(PartialEq)]
pub(crate) struct ColorPanel {
    value: PanelColor,
    on_change: EventHandler<PanelColor>,
    key: DiffKey,
}

impl ColorPanel {
    pub(crate) fn new(value: PanelColor, on_change: impl Into<EventHandler<PanelColor>>) -> Self {
        Self {
            value,
            on_change: on_change.into(),
            key: DiffKey::None,
        }
    }
}

impl KeyExt for ColorPanel {
    fn key_mut(&mut self) -> &mut DiffKey {
        &mut self.key
    }
}

impl Component for ColorPanel {
    fn render(&self) -> impl IntoElement {
        let value = self.value;
        let mut open = use_state(|| false);
        let picking = Picking {
            hsv: use_state(|| Hsv::of(value.rgb)),
            known: use_state(|| value),
            hex: use_state(|| value.code()),
            on_change: self.on_change.clone(),
        };
        let mut preview = use_state(|| None::<Area>);
        let size = use_state(|| None::<Size2D>);
        let areas = Areas {
            drag: use_state(Drag::default),
            square: use_state(Area::default),
            hue: use_state(Area::default),
        };
        let follower = picking.clone();
        use_side_effect_with_deps(&value, move |&value| follower.follow(value));
        let window = *Platform::get().current_window().root_size.peek();
        let place = preview()
            .zip(size())
            .map(|(preview, size)| place_of(preview, size, Area::from_size(window)));

        rect()
            .horizontal()
            .child(
                rect()
                    .width(Size::px(SWATCH.0))
                    .height(Size::px(SWATCH.1))
                    .corner_radius(4.)
                    .background(color_of(value.rgb))
                    .on_sized(move |event: Event<SizedEventData>| {
                        preview.set_if_modified(Some(event.area));
                    })
                    .on_press(move |_| open.toggle()),
            )
            .maybe_child(open().then(|| popup(picking, areas, (open, size), (preview(), place))))
    }

    fn render_key(&self) -> DiffKey {
        self.key.clone().or(self.default_key())
    }
}

fn place_of(preview: Area, size: Size2D, window: Area) -> Area {
    let wanted = Area::new(Point2D::new(preview.max_x(), preview.min_y()), size);
    let origin = if wanted.max_x() > window.max_x() && preview.min_x() >= size.width {
        Point2D::new(preview.min_x() - size.width, wanted.min_y())
    } else {
        wanted.origin
    };
    Area::new(
        origin.clamp(window.origin, window.max() - size.to_vector()),
        size,
    )
}

#[derive(Clone, Copy)]
struct Areas {
    drag: State<Drag>,
    square: State<Area>,
    hue: State<Area>,
}

fn popup(
    picking: Picking,
    Areas { drag, square, hue }: Areas,
    (mut open, mut size): (State<bool>, State<Option<Size2D>>),
    (preview, place): (Option<Area>, Option<Area>),
) -> Rect {
    let offset = preview
        .zip(place)
        .map(|(preview, place)| place.origin - Point2D::new(preview.max_x(), preview.min_y()));
    let mut dragging = drag;
    rect()
        .layer(Layer::Overlay)
        .width(Size::px(0.))
        .height(Size::px(0.))
        .offset_x(offset.map_or(0., |offset| offset.x))
        .offset_y(offset.map_or(0., |offset| offset.y))
        .opacity(if offset.is_some() { 1. } else { 0. })
        .child(
            rect()
                .a11y_role(AccessibilityRole::Group)
                .a11y_alt(PANEL)
                .width(Size::px(WIDTH))
                .padding(8.)
                .spacing(8.)
                .corner_radius(6.)
                .background((255, 255, 255))
                .border(
                    Border::new()
                        .fill(BORDER)
                        .width(1.)
                        .alignment(BorderAlignment::Inner),
                )
                .shadow(Shadow::new().x(0.).y(2.).blur(8.).color((0, 0, 0, 0.1)))
                .on_sized(move |event: Event<SizedEventData>| {
                    size.set_if_modified(Some(event.area.size));
                })
                .on_global_pointer_move({
                    let picking = picking.clone();
                    move |event: Event<PointerEventData>| {
                        let at = event.global_location();
                        match *drag.peek() {
                            Drag::Square => pick_square(&picking, *square.peek(), at),
                            Drag::Hue => pick_hue(&picking, *hue.peek(), at),
                            Drag::None => {}
                        }
                    }
                })
                .on_global_pointer_up(move |_| dragging.set_if_modified(Drag::None))
                .on_global_pointer_down(move |event: Event<PointerEventData>| {
                    let at = event.global_location().to_f32();
                    let is_outside =
                        |area: Option<Area>| area.is_none_or(|area| !area.contains(at));
                    if is_outside(place) && is_outside(preview) {
                        open.set(false);
                    }
                })
                .child(square_area(picking.clone(), drag, square))
                .child(hue_bar(picking.clone(), drag, hue))
                .child(hex_field(picking)),
        )
}

fn pick_square(picking: &Picking, area: Area, at: CursorPoint) {
    let at = at.to_f32();
    let hsv = *picking.hsv.peek();
    let saturation = (at.x - area.min_x()) / area.width();
    let value = 1. - (at.y - area.min_y()) / area.height();
    picking.pick(Hsv::new(hsv.hue(), saturation, value));
}

fn pick_hue(picking: &Picking, area: Area, at: CursorPoint) {
    let at = at.to_f32();
    let hsv = *picking.hsv.peek();
    let hue = ((at.x - area.min_x()) / area.width()).clamp(0., 1.) * 359.99;
    picking.pick(Hsv::new(hue, hsv.saturation(), hsv.value()));
}

fn start_drag(
    mut drag: State<Drag>,
    target: Drag,
    pick: impl Fn(CursorPoint) + 'static,
) -> impl FnMut(Event<PointerEventData>) + 'static {
    move |event: Event<PointerEventData>| {
        if !event.data().is_primary() {
            return;
        }
        drag.set(target);
        pick(event.global_location());
        event.stop_propagation();
        event.prevent_default();
    }
}

fn square_area(picking: Picking, drag: State<Drag>, mut area: State<Area>) -> Rect {
    let hsv = *picking.hsv.read();
    let size = area.read().size;
    let pure = color_of(Hsv::new(hsv.hue(), 1., 1.).to_rgb());
    rect()
        .a11y_role(AccessibilityRole::Group)
        .a11y_alt(SQUARE)
        .width(Size::fill())
        .height(Size::px(SQUARE_HEIGHT))
        .corner_radius(4.)
        .background(
            LinearGradient::new()
                .angle(-90.)
                .stop(((255, 255, 255), 0.))
                .stop((pure, 100.)),
        )
        .on_sized(move |event: Event<SizedEventData>| area.set_if_modified(event.area))
        .on_pointer_down(start_drag(drag, Drag::Square, move |at| {
            pick_square(&picking, *area.peek(), at);
        }))
        .child(
            rect()
                .position(Position::new_absolute())
                .expanded()
                .corner_radius(4.)
                .background(
                    LinearGradient::new()
                        .stop(((255, 255, 255, 0.), 0.))
                        .stop(((0, 0, 0), 100.)),
                ),
        )
        .child(thumb(
            hsv.saturation() * size.width,
            (1. - hsv.value()) * size.height,
        ))
}

fn hue_bar(picking: Picking, drag: State<Drag>, mut area: State<Area>) -> Rect {
    let hue = picking.hsv.read().hue();
    let width = area.read().width();
    let gradient = (0_u8..=6).fold(LinearGradient::new().angle(-90.), |gradient, step| {
        let step = f32::from(step);
        let color = color_of(Hsv::new(step * 60., 1., 1.).to_rgb());
        gradient.stop((color, step * 100. / 6.))
    });
    rect()
        .a11y_role(AccessibilityRole::Group)
        .a11y_alt(HUE)
        .width(Size::fill())
        .height(Size::px(BAR_HEIGHT))
        .corner_radius(4.)
        .background(gradient)
        .on_sized(move |event: Event<SizedEventData>| area.set_if_modified(event.area))
        .on_pointer_down(start_drag(drag, Drag::Hue, move |at| {
            pick_hue(&picking, *area.peek(), at);
        }))
        .child(thumb(hue / 360. * width, BAR_HEIGHT / 2.))
}

fn thumb(x: f32, y: f32) -> Rect {
    rect()
        .position(
            Position::new_absolute()
                .left(x - THUMB / 2.)
                .top(y - THUMB / 2.),
        )
        .width(Size::px(THUMB))
        .height(Size::px(THUMB))
        .corner_radius(THUMB / 2.)
        .border(
            Border::new()
                .fill((255, 255, 255))
                .width(2.)
                .alignment(BorderAlignment::Inner),
        )
        .shadow(Shadow::new().blur(2.).color((0, 0, 0, 0.5)))
}

fn hex_field(picking: Picking) -> Rect {
    let mut hex = picking.hex;
    let alpha = picking.known.peek().alpha;
    let setter = WritableSetter::new(hex, move |text: String| {
        if *hex.peek() == text {
            return;
        }
        let parsed = PanelColor::parse(&text, alpha);
        hex.set(text);
        if let Some(color) = parsed {
            picking.typed(color);
        }
    });
    rect()
        .horizontal()
        .cross_align(Alignment::Center)
        .spacing(8.)
        .child(label().width(Size::px(32.)).text(HEX))
        .child(
            rect()
                .a11y_role(AccessibilityRole::Group)
                .a11y_alt(HEX)
                .width(Size::fill())
                .child(
                    Input::new(setter)
                        .on_pre_key_down(is_field_key)
                        .width(Size::fill()),
                ),
        )
}
