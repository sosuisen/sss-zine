use color_picker::{HoverLook, Hoverable, lighter};
use freya::{i18n::t, prelude::*};
use sss_zine_core::SelectedEvent;
use sss_zine_dispatcher::{Dispatcher, Store};
use sss_zine_document::BlendMode;

use crate::{
    dropdown::{Dropdown, Release, use_dropdown},
    font_family_menu::{ListRoom, ROW_HEIGHT},
    sample_width::{hidden_label, line_sample_space, widest_sample_space},
};

const SIDE_PADDING: f32 = 10.;
const MENU_PADDING: f32 = 4.;
const ENABLED_BACKGROUND: (u8, u8, u8) = (90, 90, 90);
const DISABLED_BACKGROUND: (u8, u8, u8) = (70, 70, 70);
const DISABLED_COLOR: (u8, u8, u8) = (130, 130, 130);

pub(crate) fn blend_name(blend: BlendMode) -> String {
    match blend {
        BlendMode::Normal => t!("blend-normal"),
        BlendMode::Multiply => t!("blend-multiply"),
        BlendMode::Screen => t!("blend-screen"),
    }
}

#[derive(PartialEq)]
pub(crate) struct BlendMenu {
    pub(crate) selected: Option<BlendMode>,
    pub(crate) focus: AccessibilityId,
    pub(crate) is_modal: bool,
    pub(crate) store: State<Store>,
    pub(crate) dispatcher: State<Dispatcher>,
}

impl Component for BlendMenu {
    fn render(&self) -> impl IntoElement {
        let selected = self.selected;
        let dropdown = use_dropdown(
            self.focus,
            BlendMode::ALL.len(),
            Release::Unfocus,
            self.is_modal,
        )
        .chosen(
            selected
                .and_then(|selected| BlendMode::ALL.iter().position(|blend| *blend == selected)),
        );
        let mut button_span = use_state(|| None::<(f32, f32)>);
        let width = use_state(|| 0.);
        let line = use_state(|| 0.);
        let names = BlendMode::ALL.map(|blend| hidden_label(blend_name(blend)).into_element());
        let window_height = Platform::get().current_window().root_size.read().height;
        let chooser = Chooser {
            store: self.store,
            dispatcher: self.dispatcher,
        };
        rect()
            .on_sized(move |event: Event<SizedEventData>| {
                button_span.set_if_modified(Some((event.area.min_y(), event.area.max_y())));
            })
            .child(widest_sample_space(width, SIDE_PADDING, names))
            .child(line_sample_space(line))
            .child(menu_button(
                selected,
                (*width.read(), *line.read()),
                &dropdown,
            ))
            .maybe(dropdown.is_open(), |el| {
                el.maybe_child(selected.map(|_| {
                    blend_list(
                        *width.read(),
                        chooser,
                        &dropdown,
                        ListRoom {
                            button_span: *button_span.read(),
                            window_height,
                        },
                    )
                }))
            })
    }
}

#[derive(Clone, Copy)]
struct Chooser {
    store: State<Store>,
    dispatcher: State<Dispatcher>,
}

impl Chooser {
    fn choose(mut self, blend: BlendMode) {
        if let Some(mut selected) = self.dispatcher.peek().selected(&mut self.store.write()) {
            selected.dispatch(SelectedEvent::BlendChanged(blend));
        }
    }
}

fn menu_button(
    selected: Option<BlendMode>,
    (width, line): (f32, f32),
    dropdown: &Dropdown,
) -> Hoverable {
    let shown = selected.map(blend_name).unwrap_or_default();
    let is_enabled = selected.is_some();
    dropdown
        .button(
            rect()
                .a11y_enabled(is_enabled)
                .a11y_alt(shown.clone())
                .width(Size::px(width))
                .padding((MENU_PADDING, SIDE_PADDING))
                .height(Size::px(line + 2. * MENU_PADDING))
                .main_align(Alignment::Center)
                .background(if is_enabled {
                    ENABLED_BACKGROUND
                } else {
                    DISABLED_BACKGROUND
                })
                .color(if is_enabled {
                    (255, 255, 255)
                } else {
                    DISABLED_COLOR
                })
                .child(label().max_lines(1).text(shown)),
            is_enabled,
            None,
        )
        .look(HoverLook::Background(lighter(ENABLED_BACKGROUND)))
}

fn blend_list(width: f32, chooser: Chooser, dropdown: &Dropdown, room: ListRoom) -> Rect {
    let (height, shift) = room.place(BlendMode::ALL.len() as f32 * ROW_HEIGHT);
    rect()
        .width(Size::px(0.))
        .height(Size::px(0.))
        .offset_y(shift)
        .child(
            dropdown
                .list(rect().width(Size::px(width)).height(Size::px(height)))
                .children(
                    BlendMode::ALL
                        .iter()
                        .enumerate()
                        .map(|(index, &blend)| blend_row(index, blend, chooser, dropdown)),
                ),
        )
}

fn blend_row(index: usize, blend: BlendMode, chooser: Chooser, dropdown: &Dropdown) -> Element {
    let row = rect()
        .width(Size::fill())
        .height(Size::px(ROW_HEIGHT))
        .padding((0., SIDE_PADDING))
        .main_align(Alignment::Center)
        .child(label().max_lines(1).text(blend_name(blend)));
    dropdown
        .row(index, (row, blend_name(blend)), move || {
            chooser.choose(blend)
        })
        .into_element()
}
