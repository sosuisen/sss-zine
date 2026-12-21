use color_picker::let_go_after_a_mouse_press;
use freya::prelude::*;

const ICON_SIZE: f32 = 20.;
const BUTTON_PADDING: f32 = 6.;
pub(crate) const BUTTON_SIZE: f32 = ICON_SIZE + BUTTON_PADDING * 2.;
const DISABLED_COLOR: (u8, u8, u8) = (160, 160, 160);

#[derive(Clone, Copy, PartialEq)]
pub(crate) enum Icon {
    NewSheet,
    Open,
    Save,
    Export,
    AddText,
    AddVerticalText,
    AddShape,
    Deselect,
    Duplicate,
    Delete,
    Settings,
    Fit,
    Submenu,
    Close,
    Options,
    Visible,
    Hidden,
    Check,
    FlipHorizontally,
    FlipVertically,
    Shadow,
    Bold,
    Italic,
    AlignLeft,
    AlignCenter,
    AlignRight,
    AlignJustify,
    AlignJustifyAll,
    AlignTop,
    AlignMiddle,
    AlignBottom,
    AlignJustifyVertical,
    AlignJustifyAllVertical,
}

impl Icon {
    pub(crate) fn svg(self) -> &'static [u8] {
        match self {
            Self::Shadow => include_bytes!("../assets/icons/shadow.svg"),
            Self::Bold => include_bytes!("../assets/icons/bold.svg"),
            Self::Italic => include_bytes!("../assets/icons/italic.svg"),
            Self::AlignLeft => include_bytes!("../assets/icons/align-left.svg"),
            Self::AlignCenter => include_bytes!("../assets/icons/align-center.svg"),
            Self::AlignRight => include_bytes!("../assets/icons/align-right.svg"),
            Self::AlignJustify => include_bytes!("../assets/icons/align-justify.svg"),
            Self::AlignJustifyAll => include_bytes!("../assets/icons/align-justify-all.svg"),
            Self::AlignTop => include_bytes!("../assets/icons/align-left-vertical.svg"),
            Self::AlignMiddle => include_bytes!("../assets/icons/align-center-vertical.svg"),
            Self::AlignBottom => include_bytes!("../assets/icons/align-right-vertical.svg"),
            Self::AlignJustifyVertical => {
                include_bytes!("../assets/icons/align-justify-vertical.svg")
            }
            Self::AlignJustifyAllVertical => {
                include_bytes!("../assets/icons/align-justify-all-vertical.svg")
            }
            Self::NewSheet => include_bytes!("../assets/icons/file-plus.svg"),
            Self::Open => include_bytes!("../assets/icons/folder-open.svg"),
            Self::Save => include_bytes!("../assets/icons/save.svg"),
            Self::Export => include_bytes!("../assets/icons/image-down.svg"),
            Self::AddText => include_bytes!("../assets/icons/type.svg"),
            Self::AddVerticalText => include_bytes!("../assets/icons/type-vertical.svg"),
            Self::AddShape => include_bytes!("../assets/icons/shapes.svg"),
            Self::Deselect => include_bytes!("../assets/icons/square-dashed-x-corner.svg"),
            Self::Duplicate => include_bytes!("../assets/icons/copy.svg"),
            Self::Delete => include_bytes!("../assets/icons/trash-2.svg"),
            Self::Settings => include_bytes!("../assets/icons/settings.svg"),
            Self::Fit => include_bytes!("../assets/icons/maximize.svg"),
            Self::Submenu => include_bytes!("../assets/icons/triangle-right.svg"),
            Self::Close => include_bytes!("../assets/icons/x.svg"),
            Self::Options => include_bytes!("../assets/icons/sliders-horizontal.svg"),
            Self::Visible => include_bytes!("../assets/icons/eye.svg"),
            Self::Hidden => include_bytes!("../assets/icons/eye-off.svg"),
            Self::Check => include_bytes!("../assets/icons/check.svg"),
            Self::FlipHorizontally => include_bytes!("../assets/icons/flip-vertical-2.svg"),
            Self::FlipVertically => include_bytes!("../assets/icons/flip-horizontal-2.svg"),
        }
    }
}

pub(crate) fn icon(icon: Icon, size: f32) -> SvgViewer {
    SvgViewer::new(icon.svg())
        .width(Size::px(size))
        .height(Size::px(size))
}

#[derive(PartialEq)]
pub(crate) struct IconButton {
    icon: Icon,
    name: String,
    enabled: bool,
    name_side: AttachedPosition,
    on_press: EventHandler<Event<PressEventData>>,
}

impl IconButton {
    pub(crate) fn new(
        icon: Icon,
        name: impl Into<String>,
        on_press: impl Into<EventHandler<Event<PressEventData>>>,
    ) -> Self {
        Self {
            icon,
            name: name.into(),
            enabled: true,
            name_side: AttachedPosition::Bottom,
            on_press: on_press.into(),
        }
    }

    pub(crate) fn enabled(mut self, enabled: bool) -> Self {
        self.enabled = enabled;
        self
    }

    /// Sets the side of the button where its name is shown.
    ///
    /// A button at an edge of the window uses this to keep its name inside the window.
    pub(crate) fn name_side(mut self, side: AttachedPosition) -> Self {
        self.name_side = side;
        self
    }
}

impl Component for IconButton {
    fn render(&self) -> impl IntoElement {
        let name = self.name.clone();
        let color = (!self.enabled).then_some(Color::from(DISABLED_COLOR));
        TooltipContainer::new(Tooltip::new_text(name.clone()))
            .position(self.name_side)
            .child(
                Button::new()
                    .padding(Gaps::new_all(BUTTON_PADDING))
                    .enabled(self.enabled)
                    .on_press({
                        let on_press = self.on_press.clone();
                        move |event: Event<PressEventData>| {
                            let_go_after_a_mouse_press(&event);
                            on_press.call(event);
                        }
                    })
                    .child(
                        icon(self.icon, ICON_SIZE)
                            .a11y_alt(name.clone())
                            .a11y_builder(move |node| node.set_value(name))
                            .map(color, |el, color| el.color(color)),
                    ),
            )
    }
}
