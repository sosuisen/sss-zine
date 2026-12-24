use color_picker::pointed_button;
use freya::{i18n::t, prelude::*};
use sss_zine_core::{
    AddDrawingFailure, DrawFailure, DrawingFunction, Event as ModelEvent, Model,
    without_plugin_extension,
};
use sss_zine_dispatcher::{Dispatcher, Store};
use sss_zine_document::DrawingObject;

use crate::{
    FileDialogs, PressedInside, dialog_frame,
    drawing_options::text_in,
    floating_dialog::MENU_LAYER,
    focus_trap::use_modal_coming_up,
    icon_button::{Icon, IconButton, icon},
    random_number, send,
    theme::colors,
    top_overlay, use_open_menu,
};

const MARK_SIZE: f32 = 12.;
const MARK_ROOM: f32 = 24.;

#[derive(Clone, Copy, PartialEq)]
pub(crate) struct ShapeMenuState {
    is_open: State<bool>,
    chosen: State<Option<String>>,
}

impl ShapeMenuState {
    pub(crate) fn is_open(self) -> bool {
        *self.is_open.read()
    }
}

pub(crate) fn failed_plugin(chosen: State<Option<String>>, model: &Model) -> Option<String> {
    model.add_drawing_failure()?;
    chosen.read().clone()
}

pub(crate) fn use_shape_menu_state(chosen: State<Option<String>>) -> ShapeMenuState {
    ShapeMenuState {
        is_open: use_state(|| false),
        chosen,
    }
}

#[derive(PartialEq)]
pub(crate) struct AddShapeMenu {
    pub(crate) store: State<Store>,
    pub(crate) dispatcher: State<Dispatcher>,
    pub(crate) dialogs: State<FileDialogs>,
    pub(crate) state: ShapeMenuState,
    pub(crate) is_enabled: bool,
}

impl Component for AddShapeMenu {
    fn render(&self) -> impl IntoElement {
        let ShapeMenuState {
            mut is_open,
            chosen,
        } = self.state;
        use_open_menu(*is_open.read());
        use_modal_coming_up(move || is_open.set_if_modified(false));
        let inside = use_hook(PressedInside::default);
        let entries = {
            let store = self.store.read();
            let model = store.model();
            entries(model.drawing_functions(), model.language().tag())
        };
        let actions = Actions {
            store: self.store,
            dispatcher: self.dispatcher,
            dialogs: self.dialogs,
            is_open,
            chosen,
        };
        let failure_dialog = chosen.read().clone().and_then(|plugin| {
            let model = self.store.read();
            let failure = model.model().add_drawing_failure()?;
            let language = model.model().language().tag();
            let name = plugin_name(model.model(), &plugin);
            Some(failure_dialog(&name, failure, language, chosen))
        });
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
            .child(
                IconButton::new(Icon::AddShape, t!("add-shape"), move |_| {
                    is_open.toggle();
                })
                .enabled(self.is_enabled),
            )
            .maybe_child((*is_open.read()).then(|| items(entries, actions, &inside)))
            .maybe_child(failure_dialog)
    }
}

pub(crate) fn function_of<'a>(
    model: &'a Model,
    drawing: &DrawingObject,
) -> Option<&'a DrawingFunction> {
    model
        .drawing_functions()
        .iter()
        .find(|function| function.plugin == drawing.plugin())
}

pub(crate) fn drawing_name(model: &Model, drawing: &DrawingObject) -> String {
    plugin_name(model, drawing.plugin())
}

fn plugin_name(model: &Model, plugin: &str) -> String {
    let language = model.language().tag();
    model
        .drawing_functions()
        .iter()
        .find(|function| function.plugin == plugin)
        .map_or_else(
            || without_plugin_extension(plugin),
            |function| function.menu_name(language),
        )
        .to_owned()
}

enum Entry {
    Function { plugin: String, name: String },
    Folder(String, Vec<Entry>),
}

fn entries(functions: &[DrawingFunction], language: &str) -> Vec<Entry> {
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
        level.push(Entry::Function {
            plugin: function.plugin.clone(),
            name: function.menu_name(language).to_owned(),
        });
    }
    entries
}

#[derive(Clone, Copy)]
struct Actions {
    store: State<Store>,
    dispatcher: State<Dispatcher>,
    dialogs: State<FileDialogs>,
    is_open: State<bool>,
    chosen: State<Option<String>>,
}

impl Actions {
    fn choose(mut self, plugin: String) {
        self.is_open.set(false);
        self.chosen.set(Some(plugin.clone()));
        send(
            self.store,
            self.dispatcher,
            self.dialogs,
            ModelEvent::DrawingFunctionChosen {
                plugin,
                random: random_number(),
            },
        );
    }
}

fn folder_label(name: String) -> Rect {
    rect()
        .horizontal()
        .child(name)
        .child(rect().width(Size::px(MARK_ROOM)))
}

fn folder_mark(name: &str) -> Rect {
    let padding = MenuItem::new().get_padding();
    rect()
        .position(
            Position::new_absolute()
                .top(padding.top())
                .right(padding.right()),
        )
        .horizontal()
        .cross_align(Alignment::Center)
        .interactive(false)
        .child(
            rect().width(Size::px(0.)).overflow(Overflow::Clip).child(
                label()
                    .width(Size::px(0.))
                    .max_lines(1)
                    .color(Color::TRANSPARENT)
                    .text(name.to_owned()),
            ),
        )
        .child(
            icon(Icon::Submenu, MARK_SIZE)
                .theme_color()
                .a11y_alt(t!("opens-a-submenu")),
        )
}

fn entry_element(entry: Entry, actions: Actions, inside: &PressedInside) -> Element {
    let mark = match &entry {
        Entry::Folder(name, _) => Some(folder_mark(name)),
        Entry::Function { .. } => None,
    };
    let item = match entry {
        Entry::Function { plugin, name } => MenuItem::new()
            .on_press(move |_| actions.choose(plugin.clone()))
            .child(name)
            .into_element(),
        Entry::Folder(name, entries) => SubMenu::new()
            .label(folder_label(name))
            .children(
                entries
                    .into_iter()
                    .map(|entry| entry_element(entry, actions, inside)),
            )
            .into_element(),
    };
    let inside = inside.clone();
    rect()
        .width(Size::fill_minimum())
        .content(Content::fit())
        .cursor(CursorIcon::Default)
        .on_mouse_down(move |_| inside.mark())
        .on_press(|event: Event<PressEventData>| event.stop_propagation())
        .child(item)
        .maybe_child(mark)
        .into_element()
}

fn no_functions() -> Rect {
    rect()
        .padding((8., 14.))
        .color(colors().text_placeholder)
        .child(t!("no-functions"))
}

fn items(entries: Vec<Entry>, actions: Actions, inside: &PressedInside) -> Rect {
    let mut is_open = actions.is_open;
    rect().width(Size::px(0.)).height(Size::px(0.)).child(
        rect().width(Size::window_percent(100.)).child(
            rect().layer(MENU_LAYER).cursor(CursorIcon::Default).child(
                Menu::new()
                    .on_escape(move |()| is_open.set(false))
                    .maybe_child(entries.is_empty().then(no_functions))
                    .children(
                        entries
                            .into_iter()
                            .map(|entry| entry_element(entry, actions, inside)),
                    ),
            ),
        ),
    )
}

fn failure_dialog(
    name: &str,
    failure: &AddDrawingFailure,
    language: &str,
    mut chosen: State<Option<String>>,
) -> Rect {
    let messages: Vec<String> =
        match failure {
            AddDrawingFailure::Unusable => vec![t!("plugin-unusable")],
            AddDrawingFailure::Draw(DrawFailure::Failed) => vec![t!("shape-not-drawn")],
            AddDrawingFailure::Draw(DrawFailure::Invalid(errors)) => {
                std::iter::once(t!("shape-not-drawn"))
                    .chain(errors.iter().map(|error| {
                        format!("{}: {}", error.name, text_in(&error.message, language))
                    }))
                    .collect()
            }
        };
    top_overlay(
        dialog_frame()
            .child(label().font_weight(FontWeight::BOLD).text(name.to_owned()))
            .children(
                messages
                    .into_iter()
                    .map(|message| label().text(message).into_element()),
            )
            .child(
                pointed_button()
                    .filled()
                    .on_press(move |_| chosen.set(None))
                    .child(t!("ok")),
            ),
    )
    .on_global_key_down(move |event: Event<KeyboardEventData>| {
        if event.key == Key::Named(NamedKey::Escape) {
            chosen.set(None);
        }
    })
}
