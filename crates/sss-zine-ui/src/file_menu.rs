use std::cell::Cell;
use std::rc::Rc;

use freya::prelude::*;
use sss_zine_core::Event as ModelEvent;
use sss_zine_dispatcher::{Dispatcher, Store};

use crate::{AppExit, FileDialogs, press_save, send};

const FILE: &str = "ファイル";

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
    pub(crate) creating: State<bool>,
    pub(crate) exit: State<AppExit>,
}

impl Component for FileMenu {
    fn render(&self) -> impl IntoElement {
        let mut is_open = use_state(|| false);
        let inside = use_hook(PressedInside::default);
        let has_unsaved_changes = self.store.read().model().has_unsaved_changes();
        let actions = Actions {
            store: self.store,
            dispatcher: self.dispatcher,
            dialogs: self.dialogs,
            creating: self.creating,
            exit: self.exit,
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
    creating: State<bool>,
    exit: State<AppExit>,
    is_open: State<bool>,
}

impl Actions {
    fn press(mut self, item: Item) {
        if !*self.is_open.peek() {
            return;
        }
        self.is_open.set(false);
        match item {
            Item::New => self.creating.set(true),
            Item::Open => send(
                self.store,
                self.dispatcher,
                self.dialogs,
                ModelEvent::OpenPressed,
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
            Item::Quit => self.exit.peek().exit(),
        }
    }
}

fn items(actions: Actions, has_unsaved_changes: bool, inside: PressedInside) -> Rect {
    let mut is_open = actions.is_open;
    rect().width(Size::px(0.)).height(Size::px(0.)).child(
        rect().on_mouse_down(move |_| inside.mark()).child(
            Menu::new()
                .on_escape(move |()| is_open.set(false))
                .children(ITEMS.map(|item| {
                    Button::new()
                        .flat()
                        .expanded()
                        .enabled(item != Item::Save || has_unsaved_changes)
                        .on_press(move |_| actions.press(item))
                        .child(item.text())
                        .into_element()
                })),
        ),
    )
}

#[derive(Clone, Default)]
pub(crate) struct PressedInside(Rc<Cell<bool>>);

impl PressedInside {
    pub(crate) fn mark(&self) {
        self.0.set(true);
    }

    pub(crate) fn take(&self) -> bool {
        self.0.replace(false)
    }
}
