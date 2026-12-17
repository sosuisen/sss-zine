use freya::{prelude::*, torin::prelude::Point2D};
use sss_zine_core::{Hsv, RgbColor, RgbaColor};

use crate::{rgb::color_of, shown_text::use_shown_text, text_editor::is_field_key};

pub(crate) const PANEL: &str = "色を選ぶパネル";
const SQUARE: &str = "彩度と明度";
const HUE: &str = "色相";
const HEX: &str = "HEX";
const HUE_END: f32 = 359.99;
const WIDTH: f32 = 260.;
const SQUARE_HEIGHT: f32 = 140.;
const BAR_HEIGHT: f32 = 14.;
const SWATCH: (f32, f32) = (40., 24.);
const THUMB: f32 = 12.;
const THUMB_EDGE: (u8, u8, u8) = (60, 60, 60);
const FIELD_NAME_GAP: f32 = 4.;
const BORDER: (u8, u8, u8) = (200, 200, 200);
const LABEL_WIDTH: f32 = 32.;
const FIELD_WIDTH: f32 = 56.;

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

const MIXED: usize = 3;
const HEX_FIELD: usize = 6;
const OPACITY_FIELD: usize = 7;
const OPACITY: &str = "A";
const CHECKER: [(u8, u8, u8); 2] = [(255, 255, 255), (204, 204, 204)];

#[derive(Clone, Copy, PartialEq)]
pub(crate) struct ColorFocuses([AccessibilityId; 8]);

impl ColorFocuses {
    fn new() -> Self {
        Self(std::array::from_fn(|_| use_a11y()))
    }

    pub(crate) fn provide() -> Self {
        let focuses = Self::new();
        use_provide_context(move || focuses);
        focuses
    }

    fn use_shared() -> Self {
        let own = Self::new();
        use_try_consume::<Self>().unwrap_or(own)
    }

    pub(crate) fn is_any_focused(self) -> bool {
        self.0.iter().any(|focus| focus.is_focused())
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

    fn mix(&self, rgb: RgbColor) {
        let mut hsv = self.hsv;
        hsv.set(Hsv::of(rgb));
        let alpha = self.known.peek().alpha;
        self.choose(PanelColor { rgb, alpha });
    }

    fn typed(&self, color: PanelColor) {
        let (mut hsv, mut known) = (self.hsv, self.known);
        hsv.set(Hsv::of(color.rgb));
        known.set(color);
        self.on_change.call(color);
    }

    fn show(&self, color: PanelColor) {
        let mut known = self.known;
        known.set(color);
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
            on_change: self.on_change.clone(),
        };
        let focuses = ColorFocuses::use_shared();
        let mut preview = use_state(|| None::<Area>);
        let size = use_state(|| None::<Size2D>);
        let areas = Areas {
            drag: use_state(Drag::default),
            square: use_state(Area::default),
            hue: use_state(Area::default),
        };
        let follower = picking.clone();
        use_side_effect_with_deps(&value, move |&value| follower.follow(value));
        let window = *Platform::get().current_window().root_size.read();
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
                    .maybe_child(value.alpha.map(|_| checker(SWATCH.0, SWATCH.1)))
                    .child(
                        rect()
                            .position(Position::new_absolute())
                            .expanded()
                            .corner_radius(4.)
                            .background(swatch_color(value)),
                    )
                    .on_sized(move |event: Event<SizedEventData>| {
                        preview.set_if_modified(Some(event.area));
                    })
                    .on_press(move |_| open.toggle()),
            )
            .maybe_child(
                open().then(|| popup(picking, areas, focuses, (open, size), (preview(), place))),
            )
    }

    fn render_key(&self) -> DiffKey {
        self.key.clone().or(self.default_key())
    }
}

fn swatch_color(value: PanelColor) -> Color {
    color_of(value.rgb).with_a(value.alpha.unwrap_or(u8::MAX))
}

fn place_of(preview: Area, size: Size2D, window: Area) -> Area {
    Area::new(
        Point2D::new(preview.max_x(), preview.min_y())
            .min(window.max() - size.to_vector())
            .max(window.origin),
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
    focuses: ColorFocuses,
    (mut open, mut size): (State<bool>, State<Option<Size2D>>),
    (preview, place): (Option<Area>, Option<Area>),
) -> Rect {
    let offset = preview
        .zip(place)
        .map(|(preview, place)| place.origin - Point2D::new(preview.max_x(), preview.min_y()));
    let mut dragging = drag;
    let shown = *picking.known.read();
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
                        dragging.set_if_modified(Drag::None);
                    }
                })
                .child(square_area(picking.clone(), drag, square))
                .child(hue_bar(picking.clone(), drag, hue))
                .children(channel_rows(&picking, focuses))
                .child(HexField {
                    color: shown,
                    focus: focuses.0[HEX_FIELD],
                    on_typed: EventHandler::new(move |color| picking.typed(color)),
                }),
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
    let hue = ((at.x - area.min_x()) / area.width()).clamp(0., 1.) * HUE_END;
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
                )
                .child(thumb(
                    hsv.saturation() * size.width,
                    (1. - hsv.value()) * size.height,
                )),
        )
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
        .border(
            Border::new()
                .fill(THUMB_EDGE)
                .width(1.)
                .alignment(BorderAlignment::Outer),
        )
}

#[derive(Debug, Clone, Copy, PartialEq)]
enum Channel {
    Red,
    Green,
    Blue,
    Hue,
    Saturation,
    Value,
}

impl Channel {
    const ALL: [Self; 6] = [
        Self::Red,
        Self::Green,
        Self::Blue,
        Self::Hue,
        Self::Saturation,
        Self::Value,
    ];

    fn name(self) -> &'static str {
        match self {
            Self::Red => "R",
            Self::Green => "G",
            Self::Blue => "B",
            Self::Hue => "H",
            Self::Saturation => "S",
            Self::Value => "V",
        }
    }

    fn max(self) -> u32 {
        match self {
            Self::Red | Self::Green | Self::Blue => 255,
            Self::Hue => 360,
            Self::Saturation | Self::Value => 100,
        }
    }

    fn of(self, rgb: RgbColor, hsv: Hsv) -> u32 {
        let percent = |part: f32| (part * 100.).round() as u32;
        match self {
            Self::Red => u32::from(rgb.red()),
            Self::Green => u32::from(rgb.green()),
            Self::Blue => u32::from(rgb.blue()),
            Self::Hue => hsv.hue().round() as u32,
            Self::Saturation => percent(hsv.saturation()),
            Self::Value => percent(hsv.value()),
        }
    }

    fn colors(self, rgb: RgbColor) -> Vec<Color> {
        [self.with_rgb(rgb, 0), self.with_rgb(rgb, u8::MAX)]
            .map(color_of)
            .to_vec()
    }

    fn with_rgb(self, rgb: RgbColor, part: u8) -> RgbColor {
        let (red, green, blue) = (rgb.red(), rgb.green(), rgb.blue());
        match self {
            Self::Red => RgbColor::new(part, green, blue),
            Self::Green => RgbColor::new(red, part, blue),
            _ => RgbColor::new(red, green, part),
        }
    }

    fn apply(self, picking: &Picking, value: u32) {
        let hsv = *picking.hsv.peek();
        let percent = value as f32 / 100.;
        match self {
            Self::Red | Self::Green | Self::Blue => {
                let part = u8::try_from(value).unwrap_or(u8::MAX);
                let rgb = picking.known.peek().rgb;
                picking.mix(self.with_rgb(rgb, part));
            }
            Self::Hue => {
                let hue = (value as f32).min(HUE_END);
                picking.pick(Hsv::new(hue, hsv.saturation(), hsv.value()));
            }
            Self::Saturation => picking.pick(Hsv::new(hsv.hue(), percent, hsv.value())),
            Self::Value => picking.pick(Hsv::new(hsv.hue(), hsv.saturation(), percent)),
        }
    }
}

fn channel_rows(picking: &Picking, focuses: ColorFocuses) -> Vec<Element> {
    let hsv = *picking.hsv.read();
    let PanelColor { rgb, alpha } = *picking.known.read();
    let opacity = alpha.map(|alpha| {
        let picking = picking.clone();
        ChannelRow {
            checkered: true,
            colors: vec![color_of(rgb).with_a(0), color_of(rgb)],
            field: ChannelField {
                name: OPACITY,
                max: 100,
                focus: focuses.0[OPACITY_FIELD],
                value: (f32::from(alpha) * 100. / 255.).round() as u32,
                on_set: EventHandler::from(move |percent: u32| {
                    let alpha = (percent as f32 * 255. / 100.).round() as u8;
                    let rgb = picking.known.peek().rgb;
                    picking.choose(PanelColor {
                        rgb,
                        alpha: Some(alpha),
                    });
                }),
            },
        }
    });
    let field = |channel: Channel, focus: AccessibilityId| {
        let picking = picking.clone();
        ChannelField {
            name: channel.name(),
            max: channel.max(),
            focus,
            value: channel.of(rgb, hsv),
            on_set: EventHandler::from(move |value| channel.apply(&picking, value)),
        }
    };
    let fields = Channel::ALL.into_iter().zip(focuses.0);
    let mixed = fields.clone().take(MIXED).map(|(channel, focus)| {
        ChannelRow {
            field: field(channel, focus),
            checkered: false,
            colors: channel.colors(rgb),
        }
        .into_element()
    });
    let toned = fields.skip(MIXED).map(|(channel, focus)| {
        rect()
            .horizontal()
            .width(Size::flex(1.))
            .cross_align(Alignment::Center)
            .spacing(FIELD_NAME_GAP)
            .child(channel.name())
            .child(rect().width(Size::fill()).child(field(channel, focus)))
            .into_element()
    });
    let tones = rect()
        .horizontal()
        .width(Size::fill())
        .content(Content::Flex)
        .spacing(8.)
        .children(toned)
        .into_element();
    std::iter::once(tones)
        .chain(mixed)
        .chain(opacity.map(IntoElement::into_element))
        .collect()
}

fn checker(width: f32, height: f32) -> Rect {
    let cell = height / 2.;
    let count = (width / cell).ceil() as usize;
    let row = |first: usize| {
        rect().horizontal().children((0..count).map(|index| {
            rect()
                .width(Size::px(cell))
                .height(Size::px(cell))
                .background(CHECKER[(index + first) % 2])
                .into_element()
        }))
    };
    rect()
        .position(Position::new_absolute())
        .width(Size::px(width))
        .height(Size::px(height))
        .overflow(Overflow::Clip)
        .corner_radius(4.)
        .child(row(0))
        .child(row(1))
}

#[derive(PartialEq, Clone)]
struct ChannelField {
    name: &'static str,
    max: u32,
    focus: AccessibilityId,
    value: u32,
    on_set: EventHandler<u32>,
}

impl Component for ChannelField {
    fn render(&self) -> impl IntoElement {
        let focus = self.focus;
        let mut text = use_shown_text(self.value.to_string(), focus);
        let max = self.max;
        let typed = self.on_set.clone();
        let setter = WritableSetter::new(text, move |entered: String| {
            if *text.peek() == entered {
                return;
            }
            if let Some(value) = entered.trim().parse().ok().filter(|value| *value <= max) {
                typed.call(value);
            }
            text.set(entered);
        });
        rect()
            .a11y_role(AccessibilityRole::Group)
            .a11y_alt(self.name)
            .width(Size::fill())
            .child(
                Input::new(setter)
                    .a11y_id(focus)
                    .on_pre_key_down(is_field_key)
                    .on_submit(move |_| focus.request_unfocus())
                    .width(Size::fill()),
            )
    }
}

#[derive(PartialEq)]
struct ChannelRow {
    field: ChannelField,
    checkered: bool,
    colors: Vec<Color>,
}

impl Component for ChannelRow {
    fn render(&self) -> impl IntoElement {
        let mut dragging = use_state(|| false);
        let mut area = use_state(Area::default);
        let (name, max) = (self.field.name, self.field.max);
        let on_set = self.field.on_set.clone();
        let set_at = move |at: CursorPoint| {
            let area = *area.peek();
            let part = ((at.to_f32().x - area.min_x()) / area.width()).clamp(0., 1.);
            on_set.call((part * max as f32).round() as u32);
        };
        let last = (self.colors.len() - 1) as f32;
        let gradient = self.colors.iter().enumerate().fold(
            LinearGradient::new().angle(-90.),
            |gradient, (index, color)| gradient.stop((*color, index as f32 * 100. / last)),
        );
        let width = area.read().width();
        let thumb_at = self.field.value as f32 / max as f32 * width;
        rect()
            .horizontal()
            .width(Size::fill())
            .content(Content::Flex)
            .cross_align(Alignment::Center)
            .spacing(8.)
            .child(label().width(Size::px(LABEL_WIDTH)).text(name))
            .child(
                rect()
                    .a11y_role(AccessibilityRole::Slider)
                    .a11y_alt(format!("{name}のスライダー"))
                    .width(Size::flex(1.))
                    .height(Size::px(BAR_HEIGHT))
                    .on_sized(move |event: Event<SizedEventData>| area.set_if_modified(event.area))
                    .on_pointer_down({
                        let set_at = set_at.clone();
                        move |event: Event<PointerEventData>| {
                            if !event.data().is_primary() {
                                return;
                            }
                            dragging.set(true);
                            set_at(event.global_location());
                            event.stop_propagation();
                            event.prevent_default();
                        }
                    })
                    .on_global_pointer_move(move |event: Event<PointerEventData>| {
                        if *dragging.peek() {
                            set_at(event.global_location());
                        }
                    })
                    .on_global_pointer_up(move |_| dragging.set_if_modified(false))
                    .maybe_child(self.checkered.then(|| checker(width, BAR_HEIGHT)))
                    .child(
                        rect()
                            .position(Position::new_absolute())
                            .expanded()
                            .corner_radius(4.)
                            .background(gradient)
                            .child(thumb(thumb_at, BAR_HEIGHT / 2.)),
                    ),
            )
            .child(
                rect()
                    .width(Size::px(FIELD_WIDTH))
                    .child(self.field.clone()),
            )
    }
}

#[derive(PartialEq)]
struct HexField {
    color: PanelColor,
    focus: AccessibilityId,
    on_typed: EventHandler<PanelColor>,
}

impl Component for HexField {
    fn render(&self) -> impl IntoElement {
        let focus = self.focus;
        let mut text = use_shown_text(self.color.code(), focus);
        let alpha = self.color.alpha;
        let on_typed = self.on_typed.clone();
        let setter = WritableSetter::new(text, move |entered: String| {
            if *text.peek() == entered {
                return;
            }
            if let Some(color) = PanelColor::parse(&entered, alpha) {
                on_typed.call(color);
            }
            text.set(entered);
        });
        rect()
            .horizontal()
            .cross_align(Alignment::Center)
            .spacing(8.)
            .child(label().width(Size::px(LABEL_WIDTH)).text(HEX))
            .child(
                rect()
                    .a11y_role(AccessibilityRole::Group)
                    .a11y_alt(HEX)
                    .width(Size::fill())
                    .child(
                        Input::new(setter)
                            .a11y_id(focus)
                            .on_pre_key_down(is_field_key)
                            .on_submit(move |_| focus.request_unfocus())
                            .width(Size::fill()),
                    ),
            )
    }
}
