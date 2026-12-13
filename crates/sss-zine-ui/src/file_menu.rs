use freya::prelude::*;
use sss_zine_core::{Event as ModelEvent, Leave};
use sss_zine_dispatcher::{Dispatcher, Store};

use crate::{FileDialogs, NewSheet, PressedInside, press_save, send};

const FILE: &str = "ファイル";
const BAR_TEXT: (u8, u8, u8) = (255, 255, 255);
const BAR_HOVER: (u8, u8, u8) = (70, 70, 70);
const DISABLED_COLOR: (u8, u8, u8) = (160, 160, 160);

#[derive(Clone, Copy, PartialEq)]
enum Item {
    New,
    Open,
    Save,
    SaveAs,
    Quit,
}

const ITEMS: [Item; 5] = [Item::New, Item::Open, Item::Save, Item::SaveAs, Item::Quit];

impl Item {
    fn text(self) -> &'static str {
        match self {
            Self::New => "新規...",
            Self::Open => "開く...",
            Self::Save => "保存",
            Self::SaveAs => "別名で保存...",
            Self::Quit => "終了",
        }
    }
}

#[derive(PartialEq)]
pub(crate) struct FileMenu {
    pub(crate) store: State<Store>,
    pub(crate) dispatcher: State<Dispatcher>,
    pub(crate) dialogs: State<FileDialogs>,
    pub(crate) new_sheet: NewSheet,
    pub(crate) is_open: State<bool>,
}

impl Component for FileMenu {
    fn render(&self) -> impl IntoElement {
        let mut is_open = self.is_open;
        let inside = use_hook(PressedInside::default);
        let has_unsaved_changes = self.store.read().model().has_unsaved_changes();
        let actions = Actions {
            store: self.store,
            dispatcher: self.dispatcher,
            dialogs: self.dialogs,
            new_sheet: self.new_sheet,
            is_open,
        };

        rect()
            .width(Size::fill())
            .horizontal()
            .padding((2., 8.))
            .background((40, 40, 40))
            .color((255, 255, 255))
            .on_global_pointer_down({
                let inside = inside.clone();
                move |_| {
                    if !inside.take() {
                        is_open.set(false);
                    }
                }
            })
            .child(
                rect()
                    .on_mouse_down({
                        let inside = inside.clone();
                        move |_| inside.mark()
                    })
                    .child(
                        Button::new()
                            .flat()
                            .theme_colors(
                                ButtonColorsThemePartial::default()
                                    .color(BAR_TEXT)
                                    .hover_background(BAR_HOVER),
                            )
                            .on_press(move |_| is_open.toggle())
                            .child(FILE),
                    )
                    .maybe_child(
                        (*is_open.read()).then(|| items(actions, has_unsaved_changes, inside)),
                    ),
            )
    }
}

#[derive(Clone, Copy)]
struct Actions {
    store: State<Store>,
    dispatcher: State<Dispatcher>,
    dialogs: State<FileDialogs>,
    new_sheet: NewSheet,
    is_open: State<bool>,
}

impl Actions {
    fn press(mut self, item: Item) {
        if !*self.is_open.peek() {
            return;
        }
        self.is_open.set(false);
        match item {
            Item::New => self.new_sheet.open(),
            Item::Open => send(
                self.store,
                self.dispatcher,
                self.dialogs,
                ModelEvent::LeaveRequested(Leave::Open),
            ),
            Item::Save => press_save(self.store, self.dispatcher, self.dialogs),
            Item::SaveAs => {
                send(
                    self.store,
                    self.dispatcher,
                    self.dialogs,
                    ModelEvent::SaveAsPressed,
                );
            }
            Item::Quit => send(
                self.store,
                self.dispatcher,
                self.dialogs,
                ModelEvent::LeaveRequested(Leave::Quit),
            ),
        }
    }
}

fn items(actions: Actions, has_unsaved_changes: bool, inside: PressedInside) -> Rect {
    let mut is_open = actions.is_open;
    rect().width(Size::px(0.)).height(Size::px(0.)).child(
        rect().width(Size::window_percent(100.)).child(
            rect().on_mouse_down(move |_| inside.mark()).child(
                Menu::new()
                    .on_escape(move |()| is_open.set(false))
                    .children(ITEMS.map(|item| {
                        if item == Item::Save && !has_unsaved_changes {
                            disabled_item(item)
                        } else {
                            MenuItem::new()
                                .on_press(move |_| actions.press(item))
                                .child(item.text())
                                .into_element()
                        }
                    })),
            ),
        ),
    )
}

fn disabled_item(item: Item) -> Element {
    rect()
        .a11y_role(AccessibilityRole::MenuItem)
        .a11y_enabled(false)
        .min_width(Size::px(105.))
        .width(Size::fill_minimum())
        .padding((8., 14.))
        .color(DISABLED_COLOR)
        .child(item.text())
        .into_element()
}
