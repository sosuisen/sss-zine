use std::{cell::Cell, rc::Rc};

use freya::{prelude::*, torin::prelude::Point2D};

use crate::{
    Hsv,
    eyedropper::{PanelEyedropper, eyedropper_button},
    hex::{parse_hex, to_hex},
    history::{ColorHistory, HISTORY_LIMIT, history_rows},
    hover::{HoverLook, Hoverable},
    keys::is_field_key,
    open_panels::OpenColorPanels,
    shown_text::use_shown_text,
    text_field::TextField,
    texts::ColorPickerTexts,
};

const HEX: &str = "HEX";
const HUE_END: f32 = 359.99;
const WIDTH: f32 = 260.;
const FONT_SIZE: f32 = 16.;
const SQUARE_HEIGHT: f32 = 140.;
const BAR_HEIGHT: f32 = 14.;
const SWATCH: (f32, f32) = (40., 24.);
const THUMB: f32 = 12.;
const THUMB_EDGE: (u8, u8, u8) = (60, 60, 60);
const FIELD_NAME_GAP: f32 = 4.;
const LABEL_WIDTH: f32 = 32.;
const FIELD_WIDTH: f32 = 52.;

const MIXED: usize = 3;
const HEX_FIELD: usize = 6;

/// The focus places of the fields and the buttons of a color panel.
///
/// The panels below the component that provides it share them.
/// A panel without them has its own.
#[derive(Clone, Copy, PartialEq)]
pub struct ColorFocuses {
    fields: [AccessibilityId; 7],
    history: [AccessibilityId; HISTORY_LIMIT],
    eyedropper: AccessibilityId,
}

impl ColorFocuses {
    fn new() -> Self {
        Self {
            fields: std::array::from_fn(|_| use_a11y()),
            history: std::array::from_fn(|_| use_a11y()),
            eyedropper: use_a11y(),
        }
    }

    /// Returns new focus places, and puts them into the context of the component and of its
    /// children.
    pub fn provide() -> Self {
        let focuses = Self::new();
        use_provide_context(move || focuses);
        focuses
    }

    fn use_shared() -> Self {
        let own = Self::new();
        use_try_consume::<Self>().unwrap_or(own)
    }

    /// Returns whether a field or a button of the panel has the focus.
    pub fn is_any_focused(self) -> bool {
        self.fields
            .iter()
            .chain(&self.history)
            .chain([&self.eyedropper])
            .any(|focus| focus.is_focused())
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
    known: State<Color>,
    on_change: EventHandler<Color>,
    on_settle: EventHandler<()>,
    is_unsettled: Rc<Cell<bool>>,
    picked: Rc<Cell<Option<Color>>>,
    history: ColorHistory,
}

impl Picking {
    fn pick(&self, hsv: Hsv) {
        let mut chosen = self.hsv;
        chosen.set(hsv);
        self.choose(hsv.to_rgb());
    }

    fn choose(&self, color: Color) {
        self.show(color);
        self.picked.set(Some(color));
        self.is_unsettled.set(true);
        self.on_change.call(color);
    }

    fn settle(&self) {
        if self.is_unsettled.take() {
            self.on_settle.call(());
        }
    }

    fn close(&self) {
        self.settle();
        if let Some(color) = self.picked.take() {
            self.history.add(color);
        }
    }

    fn mix(&self, color: Color) {
        let mut hsv = self.hsv;
        hsv.set(Hsv::of(color));
        self.choose(color);
    }

    fn on_take(&self) -> EventHandler<Color> {
        let picking = self.clone();
        EventHandler::new(move |color| {
            picking.mix(color);
            picking.settle();
        })
    }

    fn on_leave(&self) -> EventHandler<()> {
        let picking = self.clone();
        EventHandler::new(move |()| picking.settle())
    }

    fn show(&self, color: Color) {
        let mut known = self.known;
        known.set(color);
    }

    fn follow(&self, color: Color) {
        if *self.known.peek() != color {
            let mut hsv = self.hsv;
            hsv.set(Hsv::of(color));
            self.show(color);
        }
    }
}

/// A swatch of a color. Pressing it opens and closes the panel that picks a color.
///
/// The panel opens to the right of the swatch, inside the window. Pressing outside the panel
/// and the swatch closes it. When the panel closes after a pick, the last picked color goes
/// into the [`ColorHistory`] of the context.
#[derive(PartialEq)]
pub struct ColorPanel {
    value: Color,
    texts: ColorPickerTexts,
    on_change: EventHandler<Color>,
    on_settle: EventHandler<()>,
    shows_eyedropper: bool,
    own_undo: bool,
    swatch: (f32, f32),
    key: DiffKey,
}

impl ColorPanel {
    /// Returns the swatch of `value`. The panel shows `texts`, and calls `on_change` with each
    /// picked color.
    pub fn new(
        value: Color,
        texts: ColorPickerTexts,
        on_change: impl Into<EventHandler<Color>>,
    ) -> Self {
        Self {
            value,
            texts,
            on_change: on_change.into(),
            on_settle: EventHandler::new(|()| {}),
            shows_eyedropper: true,
            own_undo: true,
            swatch: SWATCH,
            key: DiffKey::None,
        }
    }

    /// Returns the swatch whose panel calls `on_settle` when the artist finished a change.
    ///
    /// A change is finished when the pointer that drags in the panel goes up, when a color of
    /// the history or the screen is taken, when a field loses the focus, and when the panel
    /// closes. `on_settle` is called once after the last `on_change` of the change.
    #[must_use]
    pub fn on_settle(self, on_settle: impl Into<EventHandler<()>>) -> Self {
        Self {
            on_settle: on_settle.into(),
            ..self
        }
    }

    /// Returns the swatch with the given width and height in pixels.
    #[must_use]
    pub fn swatch_size(self, swatch: (f32, f32)) -> Self {
        Self { swatch, ..self }
    }

    /// Returns the swatch whose panel has no eyedropper button.
    #[must_use]
    pub fn without_eyedropper(self) -> Self {
        Self {
            shows_eyedropper: false,
            ..self
        }
    }

    /// Returns the swatch whose fields work with its own undo when `own_undo` is true, as it is at the start.
    ///
    /// With its own undo, a field takes the undo and redo keys and takes back its own characters:
    /// Ctrl+Z, Ctrl+Y and Ctrl+Shift+Z, or the same with Cmd on macOS.
    /// Without it, a field does not take these keys. They go on to the window, and the caller
    /// handles them.
    #[must_use]
    pub fn own_undo(self, own_undo: bool) -> Self {
        Self { own_undo, ..self }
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
        OpenColorPanels::use_for_panel(open);
        let picking = Picking {
            hsv: use_state(|| Hsv::of(value)),
            known: use_state(|| value),
            on_change: self.on_change.clone(),
            on_settle: self.on_settle.clone(),
            is_unsettled: use_hook(|| Rc::new(Cell::new(false))),
            picked: use_hook(|| Rc::new(Cell::new(None))),
            history: use_consume::<ColorHistory>(),
        };
        let focuses = ColorFocuses::use_shared();
        let dropper = PanelEyedropper::use_for_panel();
        let mut preview = use_state(|| None::<Area>);
        let size = use_state(|| None::<Size2D>);
        let areas = Areas {
            drag: use_state(Drag::default),
            square: use_state(Area::default),
            hue: use_state(Area::default),
        };
        let follower = picking.clone();
        use_side_effect_with_deps(&value, move |&value| follower.follow(value));
        let (closer, leaver) = (picking.clone(), picking.clone());
        use_drop(move || {
            leaver.close();
            dropper.stop();
        });
        let window = *Platform::get().current_window().root_size.read();
        let place = preview()
            .zip(size())
            .map(|(preview, size)| place_of(preview, size, Area::from_size(window)));

        rect()
            .horizontal()
            .child(
                Hoverable::new(
                    rect()
                        .width(Size::px(self.swatch.0))
                        .height(Size::px(self.swatch.1))
                        .corner_radius(4.)
                        .background(dropper.shown(value))
                        .on_sized(move |event: Event<SizedEventData>| {
                            preview.set_if_modified(Some(event.area));
                        })
                        .on_press(move |_| {
                            closer.close();
                            dropper.stop();
                            open.toggle();
                        }),
                )
                .look(HoverLook::Edge),
            )
            .maybe_child(open().then(|| {
                popup(
                    picking,
                    (&self.texts, self.own_undo),
                    areas,
                    (focuses, dropper, self.shows_eyedropper),
                    (open, size),
                    (preview(), place),
                )
            }))
    }

    fn render_key(&self) -> DiffKey {
        self.key.clone().or(self.default_key())
    }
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
    (texts, own_undo): (&ColorPickerTexts, bool),
    Areas { drag, square, hue }: Areas,
    (focuses, dropper, shows_eyedropper): (ColorFocuses, PanelEyedropper, bool),
    (mut open, mut size): (State<bool>, State<Option<Size2D>>),
    (preview, place): (Option<Area>, Option<Area>),
) -> Rect {
    let offset = preview
        .zip(place)
        .map(|(preview, place)| place.origin - Point2D::new(preview.max_x(), preview.min_y()));
    let mut dragging = drag;
    let shown = *picking.known.read();
    let closer = picking.clone();
    let releaser = picking.clone();
    let taker = picking.on_take();
    let history = history_rows(
        &picking.history.colors(),
        &focuses.history,
        &taker,
        (&texts.history, &texts.history_color),
    );
    let eyedropper_name = texts.eyedropper.clone();
    let colors = get_theme_or_default().read().colors.clone();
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
                .a11y_alt(texts.panel.clone())
                .width(Size::px(WIDTH))
                .font_size(FONT_SIZE)
                .padding(8.)
                .spacing(8.)
                .corner_radius(6.)
                .background(colors.surface_tertiary)
                .color(colors.text_primary)
                .border(
                    Border::new()
                        .fill(colors.border)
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
                .on_global_pointer_up(move |_| {
                    dragging.set_if_modified(Drag::None);
                    releaser.settle();
                })
                .on_global_pointer_down(move |event: Event<PointerEventData>| {
                    let at = event.global_location().to_f32();
                    let is_outside =
                        |area: Option<Area>| area.is_none_or(|area| !area.contains(at));
                    if is_outside(place) && is_outside(preview) {
                        open.set(false);
                        dragging.set_if_modified(Drag::None);
                        closer.close();
                        dropper.stop();
                    }
                })
                .on_global_key_down(move |event: Event<KeyboardEventData>| {
                    if event.key == Key::Named(NamedKey::Escape) {
                        dropper.stop();
                    }
                })
                .child(square_area(
                    picking.clone(),
                    texts.saturation_and_value.clone(),
                    (drag, square),
                ))
                .child(hue_bar(picking.clone(), texts.hue.clone(), (drag, hue)))
                .children(channel_rows(&picking, focuses, &texts.sliders, own_undo))
                .child(hex_row(
                    HexField {
                        color: shown,
                        focus: focuses.fields[HEX_FIELD],
                        own_undo,
                        on_leave: picking.on_leave(),
                        on_typed: EventHandler::new(move |color| picking.mix(color)),
                    },
                    shows_eyedropper.then(|| {
                        eyedropper_button(
                            dropper,
                            (focuses.eyedropper, eyedropper_name),
                            move || dropper.toggle(taker.clone()),
                        )
                    }),
                ))
                .maybe_child(history),
        )
}

fn hex_row(field: HexField, eyedropper: Option<impl IntoElement>) -> Rect {
    rect()
        .horizontal()
        .width(Size::fill())
        .content(Content::Flex)
        .cross_align(Alignment::Center)
        .spacing(8.)
        .child(rect().width(Size::flex(1.)).child(field))
        .maybe_child(eyedropper)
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

fn square_area(
    picking: Picking,
    name: String,
    (drag, mut area): (State<Drag>, State<Area>),
) -> Hoverable {
    let hsv = *picking.hsv.read();
    let size = area.read().size;
    let pure = Hsv::new(hsv.hue(), 1., 1.).to_rgb();
    Hoverable::new(
        rect()
            .a11y_role(AccessibilityRole::Group)
            .a11y_alt(name)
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
            ),
    )
    .look(HoverLook::Edge)
}

fn hue_bar(
    picking: Picking,
    name: String,
    (drag, mut area): (State<Drag>, State<Area>),
) -> Hoverable {
    let hue = picking.hsv.read().hue();
    let width = area.read().width();
    let gradient = (0_u8..=6).fold(LinearGradient::new().angle(-90.), |gradient, step| {
        let step = f32::from(step);
        let color = Hsv::new(step * 60., 1., 1.).to_rgb();
        gradient.stop((color, step * 100. / 6.))
    });
    Hoverable::new(
        rect()
            .a11y_role(AccessibilityRole::Group)
            .a11y_alt(name)
            .width(Size::fill())
            .height(Size::px(BAR_HEIGHT))
            .corner_radius(4.)
            .background(gradient)
            .on_sized(move |event: Event<SizedEventData>| area.set_if_modified(event.area))
            .on_pointer_down(start_drag(drag, Drag::Hue, move |at| {
                pick_hue(&picking, *area.peek(), at);
            }))
            .child(thumb(hue / 360. * width, BAR_HEIGHT / 2.)),
    )
    .look(HoverLook::Edge)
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

    fn of(self, rgb: Color, hsv: Hsv) -> u32 {
        let percent = |part: f32| (part * 100.).round() as u32;
        match self {
            Self::Red => u32::from(rgb.r()),
            Self::Green => u32::from(rgb.g()),
            Self::Blue => u32::from(rgb.b()),
            Self::Hue => hsv.hue().round() as u32,
            Self::Saturation => percent(hsv.saturation()),
            Self::Value => percent(hsv.value()),
        }
    }

    fn colors(self, rgb: Color) -> Vec<Color> {
        vec![self.with_rgb(rgb, 0), self.with_rgb(rgb, u8::MAX)]
    }

    fn with_rgb(self, rgb: Color, part: u8) -> Color {
        let (red, green, blue) = (rgb.r(), rgb.g(), rgb.b());
        match self {
            Self::Red => Color::from_rgb(part, green, blue),
            Self::Green => Color::from_rgb(red, part, blue),
            _ => Color::from_rgb(red, green, part),
        }
    }

    fn apply(self, picking: &Picking, value: u32) {
        let hsv = *picking.hsv.peek();
        let percent = value as f32 / 100.;
        match self {
            Self::Red | Self::Green | Self::Blue => {
                let part = u8::try_from(value).unwrap_or(u8::MAX);
                let rgb = *picking.known.peek();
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

fn channel_rows(
    picking: &Picking,
    focuses: ColorFocuses,
    sliders: &[String; 3],
    own_undo: bool,
) -> Vec<Element> {
    let hsv = *picking.hsv.read();
    let rgb = *picking.known.read();
    let field = |channel: Channel, focus: AccessibilityId| {
        let on_leave = picking.on_leave();
        let picking = picking.clone();
        ChannelField {
            name: channel.name(),
            max: channel.max(),
            focus,
            own_undo,
            value: channel.of(rgb, hsv),
            on_set: EventHandler::from(move |value| channel.apply(&picking, value)),
            on_leave,
        }
    };
    let fields = Channel::ALL.into_iter().zip(focuses.fields);
    let mixed = fields
        .clone()
        .take(MIXED)
        .zip(sliders)
        .map(|((channel, focus), slider)| {
            ChannelRow {
                field: field(channel, focus),
                slider: slider.clone(),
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
    std::iter::once(tones).chain(mixed).collect()
}

fn use_leave(focus: AccessibilityId, on_leave: EventHandler<()>) {
    let is_focused = use_focus(focus)().is_focused();
    use_side_effect_with_deps(&is_focused, move |is_focused| {
        if !*is_focused {
            on_leave.call(());
        }
    });
}

#[derive(PartialEq, Clone)]
struct ChannelField {
    name: &'static str,
    max: u32,
    focus: AccessibilityId,
    own_undo: bool,
    value: u32,
    on_set: EventHandler<u32>,
    on_leave: EventHandler<()>,
}

impl Component for ChannelField {
    fn render(&self) -> impl IntoElement {
        let focus = self.focus;
        let mut text = use_shown_text(self.value.to_string(), focus);
        use_leave(focus, self.on_leave.clone());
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
                TextField::new(
                    Input::new(setter)
                        .a11y_id(focus)
                        .on_pre_key_down(is_field_key)
                        .on_submit(move |_| focus.request_unfocus())
                        .width(Size::fill()),
                )
                .own_undo(self.own_undo),
            )
    }
}

#[derive(PartialEq)]
struct ChannelRow {
    field: ChannelField,
    slider: String,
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
                Hoverable::new(
                    rect()
                        .a11y_role(AccessibilityRole::Slider)
                        .a11y_alt(self.slider.clone())
                        .width(Size::flex(1.))
                        .height(Size::px(BAR_HEIGHT))
                        .corner_radius(4.)
                        .on_sized(move |event: Event<SizedEventData>| {
                            area.set_if_modified(event.area)
                        })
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
                        .child(
                            rect()
                                .position(Position::new_absolute())
                                .expanded()
                                .corner_radius(4.)
                                .background(gradient)
                                .child(thumb(thumb_at, BAR_HEIGHT / 2.)),
                        ),
                )
                .look(HoverLook::Edge),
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
    color: Color,
    focus: AccessibilityId,
    own_undo: bool,
    on_typed: EventHandler<Color>,
    on_leave: EventHandler<()>,
}

impl Component for HexField {
    fn render(&self) -> impl IntoElement {
        let focus = self.focus;
        let mut text = use_shown_text(to_hex(self.color), focus);
        use_leave(focus, self.on_leave.clone());
        let on_typed = self.on_typed.clone();
        let setter = WritableSetter::new(text, move |entered: String| {
            if *text.peek() == entered {
                return;
            }
            if let Some(color) = parse_hex(&entered) {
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
                        TextField::new(
                            Input::new(setter)
                                .a11y_id(focus)
                                .on_pre_key_down(is_field_key)
                                .on_submit(move |_| focus.request_unfocus())
                                .width(Size::fill()),
                        )
                        .own_undo(self.own_undo),
                    ),
            )
    }
}
