use freya::prelude::*;
use sss_zine_core::DrawingFunction;
use sss_zine_dispatcher::{Dispatcher, Store};

use crate::{
    FileDialogs, PressedInside,
    icon_button::{Icon, IconButton},
};

#[derive(PartialEq)]
pub(crate) struct AddShapeMenu {
    pub(crate) store: State<Store>,
    pub(crate) dispatcher: State<Dispatcher>,
    pub(crate) dialogs: State<FileDialogs>,
}

impl Component for AddShapeMenu {
    fn render(&self) -> impl IntoElement {
        let mut is_open = use_state(|| false);
        let inside = use_hook(PressedInside::default);
        let entries = entries(self.store.read().model().drawing_functions());
        rect()
            .on_global_pointer_down({
                let inside = inside.clone();
                move |_| {
                    if !inside.take() {
                        is_open.set(false);
                    }
                }
            })
            .on_mouse_down({
                let inside = inside.clone();
                move |_| inside.mark()
            })
            .child(IconButton::new(
                Icon::AddShape,
                "図形を追加",
                move |_| {
                    is_open.toggle();
                },
            ))
            .maybe_child((*is_open.read()).then(|| items(entries, is_open, inside)))
    }
}

enum Entry {
    Function(String),
    Folder(String, Vec<Entry>),
}

fn entries(functions: &[DrawingFunction]) -> Vec<Entry> {
    let mut entries = Vec::new();
    for function in functions {
        let mut level = &mut entries;
        let mut folders: Vec<&str> = function.plugin.split('/').collect();
        folders.pop();
        for folder in folders {
            let index = level
                .iter()
                .position(|entry| matches!(entry, Entry::Folder(name, _) if name == folder))
                .unwrap_or_else(|| {
                    level.push(Entry::Folder(folder.to_owned(), Vec::new()));
                    level.len() - 1
                });
            let Entry::Folder(_, inner) = &mut level[index] else {
                unreachable!("contract: the index points at a folder");
            };
            level = inner;
        }
        level.push(Entry::Function(function.menu_name().to_owned()));
    }
    entries
}

fn entry_element(entry: Entry, inside: &PressedInside) -> Element {
    let item = match entry {
        Entry::Function(name) => MenuItem::new().child(name).into_element(),
        Entry::Folder(name, entries) => SubMenu::new()
            .label(name)
            .children(
                entries
                    .into_iter()
                    .map(|entry| entry_element(entry, inside)),
            )
            .into_element(),
    };
    let inside = inside.clone();
    rect()
        .width(Size::fill_minimum())
        .on_mouse_down(move |_| inside.mark())
        .on_press(|event: Event<PressEventData>| event.stop_propagation())
        .child(item)
        .into_element()
}

fn items(entries: Vec<Entry>, mut is_open: State<bool>, inside: PressedInside) -> Rect {
    rect().width(Size::px(0.)).height(Size::px(0.)).child(
        rect().width(Size::window_percent(100.)).child(
            Menu::new()
                .on_escape(move |()| is_open.set(false))
                .children(
                    entries
                        .into_iter()
                        .map(|entry| entry_element(entry, &inside)),
                ),
        ),
    )
}
