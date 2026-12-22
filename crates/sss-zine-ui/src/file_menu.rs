use freya::{i18n::t, prelude::*};
use sss_zine_dispatcher::{Dispatcher, Store};

use crate::{
    FileDialogs, MenuCommand, NewSheet, PressedInside, press_menu_item, theme::colors,
    use_open_menu,
};

const BAR_TEXT: (u8, u8, u8) = (255, 255, 255);
const BAR_HOVER: (u8, u8, u8) = (70, 70, 70);
const SAVE_SHORTCUT: &str = "Ctrl+S";

const ITEMS: [MenuCommand; 7] = [
    MenuCommand::New,
    MenuCommand::Open,
    MenuCommand::Save,
    MenuCommand::SaveAs,
    MenuCommand::AppSettings,
    MenuCommand::About,
    MenuCommand::Quit,
];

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
        use_open_menu(*is_open.read());
        let inside = use_hook(PressedInside::default);
        let disabled = {
            let store = self.store.read();
            let model = store.model();
            [
                (!model.has_unsaved_changes()).then_some(MenuCommand::Save),
                model.sheet().is_none().then_some(MenuCommand::SaveAs),
            ]
        };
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
                            .child(t!("file")),
                    )
                    .maybe_child((*is_open.read()).then(|| items(actions, disabled, inside))),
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
    fn press(mut self, item: MenuCommand) {
        if !*self.is_open.peek() {
            return;
        }
        self.is_open.set(false);
        if item == MenuCommand::New {
            self.new_sheet.open();
        } else {
            press_menu_item(self.store, self.dispatcher, self.dialogs, item);
        }
    }
}

fn items(actions: Actions, disabled: [Option<MenuCommand>; 2], inside: PressedInside) -> Rect {
    let mut is_open = actions.is_open;
    rect().width(Size::px(0.)).height(Size::px(0.)).child(
        rect().width(Size::window_percent(100.)).child(
            rect().on_mouse_down(move |_| inside.mark()).child(
                Menu::new()
                    .on_escape(move |()| is_open.set(false))
                    .children(ITEMS.map(|item| {
                        if disabled.contains(&Some(item)) {
                            disabled_item(item)
                        } else {
                            MenuItem::new()
                                .on_press(move |_| actions.press(item))
                                .child(item_text(item))
                                .into_element()
                        }
                    })),
            ),
        ),
    )
}

fn disabled_item(item: MenuCommand) -> Element {
    rect()
        .a11y_role(AccessibilityRole::MenuItem)
        .a11y_enabled(false)
        .min_width(Size::px(105.))
        .width(Size::fill_minimum())
        .padding((8., 14.))
        .color(colors().text_placeholder)
        .child(item_text(item))
        .into_element()
}

fn item_text(item: MenuCommand) -> Rect {
    let shortcut = (item == MenuCommand::Save).then_some(SAVE_SHORTCUT);
    rect()
        .horizontal()
        .spacing(24.)
        .a11y_builder({
            let text = item.translated();
            move |node| node.set_value(text)
        })
        .child(item.translated())
        .maybe_child(shortcut)
}
