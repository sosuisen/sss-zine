use freya::{i18n::t, prelude::*};
use sss_zine_core::TextSelectedEvent;
use sss_zine_dispatcher::{Dispatcher, Store};
use sss_zine_document::ObjectId;

use crate::{
    FontFamilies,
    dropdown::{Dropdown, Release, Scroll, use_dropdown},
    sample_width::line_sample_space,
    text_target::TextTarget,
    theme::colors,
};

const MENU_WIDTH: f32 = 160.;
const MENU_PADDING: f32 = 1.;
const LIST_WIDTH: f32 = 280.;
pub(crate) const ROW_HEIGHT: f32 = 32.;
const MAX_LIST_HEIGHT: f32 = 400.;
const WINDOW_EDGE_GAP: f32 = 4.;
const LIST_ABOVE_GAP: f32 = 2.;

#[derive(PartialEq)]
pub(crate) struct FontFamilyMenu {
    pub(crate) id: ObjectId,
    pub(crate) font_family: Option<String>,
    pub(crate) families: State<FontFamilies>,
    pub(crate) focus: AccessibilityId,
    pub(crate) is_modal: bool,
    pub(crate) store: State<Store>,
    pub(crate) dispatcher: State<Dispatcher>,
}

impl Component for FontFamilyMenu {
    fn render(&self) -> impl IntoElement {
        let length = self.families.read().names().len() + 1;
        let scroll = use_scroll_controller(ScrollConfig::default);
        let list_offset = use_state(|| (0., 0.));
        let mut button_span = use_state(|| None::<(f32, f32)>);
        let line = use_state(|| 0.);
        let window_height = Platform::get().current_window().root_size.read().height;
        let room = ListRoom {
            button_span: *button_span.read(),
            window_height,
        }
        .place((length as f32 * ROW_HEIGHT).min(MAX_LIST_HEIGHT));
        let dropdown = use_dropdown(self.focus, length, Release::Unfocus, self.is_modal)
            .scrolled(Scroll {
                controller: scroll,
                row_height: ROW_HEIGHT,
                viewport: room.0,
            })
            .chosen(match self.font_family.as_deref() {
                None => Some(0),
                Some(chosen) => self
                    .families
                    .read()
                    .names()
                    .iter()
                    .position(|name| name == chosen)
                    .map(|index| index + 1),
            });
        let target = TextTarget {
            id: self.id,
            store: self.store,
            dispatcher: self.dispatcher,
        };
        rect()
            .horizontal()
            .cross_align(Alignment::Center)
            .spacing(8.)
            .child(label().text(t!("font")))
            .child(
                rect()
                    .on_sized(move |event: Event<SizedEventData>| {
                        button_span.set_if_modified(Some((event.area.min_y(), event.area.max_y())));
                    })
                    .child(line_sample_space(line))
                    .child(menu_button(
                        self.font_family.as_deref(),
                        *line.read(),
                        &dropdown,
                    ))
                    .maybe(dropdown.is_open(), |el| {
                        el.child(font_list(
                            self.families,
                            (target, dropdown.clone(), scroll),
                            list_offset,
                            room,
                        ))
                    }),
            )
    }
}

fn menu_button(family: Option<&str>, line: f32, dropdown: &Dropdown) -> Rect {
    let shown = family.map_or_else(|| t!("default-font"), str::to_owned);
    let colors = colors();
    dropdown.button(
        rect()
            .a11y_alt(shown.clone())
            .width(Size::px(MENU_WIDTH))
            .padding((MENU_PADDING, 10.))
            .height(Size::px(line + 2. * MENU_PADDING))
            .main_align(Alignment::Center)
            .corner_radius(4.)
            .background(colors.surface_tertiary)
            .child(
                label()
                    .max_lines(1)
                    .text_overflow(TextOverflow::Ellipsis)
                    .text(shown),
            ),
        true,
        Some(
            Border::new()
                .fill(colors.border)
                .width(1.)
                .alignment(BorderAlignment::Inner),
        ),
    )
}

#[derive(Clone, Copy)]
pub(crate) struct ListRoom {
    pub(crate) button_span: Option<(f32, f32)>,
    pub(crate) window_height: f32,
}

impl ListRoom {
    pub(crate) fn place(self, wanted: f32) -> (f32, f32) {
        let Some((top, bottom)) = self.button_span else {
            return (wanted, 0.);
        };
        let below = self.window_height - bottom - WINDOW_EDGE_GAP;
        let above = top - WINDOW_EDGE_GAP;
        if below >= wanted || below >= above {
            (wanted.min(below).max(ROW_HEIGHT), 0.)
        } else {
            let height = wanted.min(above).max(ROW_HEIGHT);
            (height, -(height + bottom - top + LIST_ABOVE_GAP))
        }
    }
}

fn font_list(
    families: State<FontFamilies>,
    (target, dropdown, scroll): (TextTarget, Dropdown, ScrollController),
    mut offset: State<(f32, f32)>,
    (height, shift): (f32, f32),
) -> Rect {
    let length = families.read().names().len() + 1;
    let (offset_x, offset_y) = *offset.read();
    let display_scale = Platform::get().current_window().scale_factor;
    let anchor = rect()
        .width(Size::px(0.))
        .height(Size::px(0.))
        .offset_x(offset_x)
        .offset_y(offset_y + shift)
        .on_sized(move |event: Event<SizedEventData>| {
            let scale = *display_scale.peek() as f32;
            let to_whole_pixel = |value: f32| (value * scale).ceil() / scale - value;
            offset.set_if_modified((
                to_whole_pixel(event.area.min_x()),
                to_whole_pixel(event.area.min_y()),
            ));
        });
    anchor.child(
        dropdown
            .list(rect().width(Size::px(LIST_WIDTH)).height(Size::px(height)))
            .child(
                VirtualScrollView::new_with_data_controlled(
                    (families, dropdown.clone()),
                    move |item, data| {
                        let (families, dropdown) = data;
                        let family = item
                            .index
                            .checked_sub(1)
                            .map(|index| families.read().names()[index].clone());
                        font_row(item.index, family, target, dropdown)
                    },
                    scroll,
                )
                .scroll_with_arrows(false)
                .length(length)
                .item_size(ROW_HEIGHT),
            ),
    )
}

fn font_row(
    index: usize,
    family: Option<String>,
    target: TextTarget,
    dropdown: &Dropdown,
) -> Element {
    let name = family.clone().unwrap_or_else(|| t!("default-font"));
    let row = rect()
        .key(index)
        .width(Size::fill())
        .height(Size::px(ROW_HEIGHT))
        .padding((0., 10.))
        .main_align(Alignment::Center)
        .child(
            label()
                .a11y_role(AccessibilityRole::ListBoxOption)
                .max_lines(1)
                .text_overflow(TextOverflow::Ellipsis)
                .map(family.clone(), |el, family| el.font_family(family))
                .text(name.clone()),
        );
    dropdown
        .row(index, (row, name), move || {
            target.send(TextSelectedEvent::FontFamilyChanged(family.clone()));
        })
        .into_element()
}
