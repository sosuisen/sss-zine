use freya::{i18n::t, prelude::*};
use sss_zine_dispatcher::{Dispatcher, Store};

use crate::{
    EditCommand, FileDialogs, MenuCommand, NewSheet, PressedInside, edit_steps::EditSteps,
    floating_dialog::MENU_LAYER, focus_trap::use_modal_coming_up, press_menu_item, theme::colors,
    use_open_bar_menu,
};

const BAR_TEXT: (u8, u8, u8) = (255, 255, 255);
const BAR_HOVER: (u8, u8, u8) = (70, 70, 70);

const FILE_ITEMS: [Item; 7] = [
    Item::File(MenuCommand::New),
    Item::File(MenuCommand::Open),
    Item::File(MenuCommand::Save),
    Item::File(MenuCommand::SaveAs),
    Item::File(MenuCommand::AppSettings),
    Item::File(MenuCommand::About),
    Item::File(MenuCommand::Quit),
];
const EDIT_ITEMS: [Item; 2] = [Item::Edit(EditCommand::Undo), Item::Edit(EditCommand::Redo)];

#[derive(Clone, Copy, PartialEq)]
pub(crate) enum BarMenu {
    File,
    Edit,
}

impl BarMenu {
    fn title(self) -> String {
        match self {
            Self::File => t!("file"),
            Self::Edit => t!("edit-menu"),
        }
    }

    fn items(self) -> &'static [Item] {
        match self {
            Self::File => &FILE_ITEMS,
            Self::Edit => &EDIT_ITEMS,
        }
    }
}

#[derive(Clone, Copy, PartialEq)]
enum Item {
    File(MenuCommand),
    Edit(EditCommand),
}

impl Item {
    fn text(self) -> String {
        match self {
            Self::File(command) => command.translated(),
            Self::Edit(EditCommand::Undo) => t!("menu-undo"),
            Self::Edit(EditCommand::Redo) => t!("menu-redo"),
        }
    }

    fn shortcut(self) -> Option<&'static str> {
        match self {
            Self::File(MenuCommand::Save) => Some("Ctrl+S"),
            Self::File(_) => None,
            Self::Edit(EditCommand::Undo) => Some("Ctrl+Z"),
            Self::Edit(EditCommand::Redo) => Some("Ctrl+Y"),
        }
    }
}

#[derive(Clone, Copy, PartialEq)]
pub(crate) struct MenuRow {
    pub(crate) store: State<Store>,
    pub(crate) dispatcher: State<Dispatcher>,
    pub(crate) dialogs: State<FileDialogs>,
    pub(crate) new_sheet: NewSheet,
    pub(crate) edit_steps: EditSteps,
    pub(crate) open: State<Option<BarMenu>>,
}

impl Component for MenuRow {
    fn render(&self) -> impl IntoElement {
        let row = *self;
        let mut open = self.open;
        use_open_bar_menu(open.read().is_some());
        use_modal_coming_up(move || open.set_if_modified(None));
        let inside = use_hook(PressedInside::default);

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
                        open.set(None);
                    }
                }
            })
            .children([BarMenu::File, BarMenu::Edit].map(|menu| row.menu(menu, &inside)))
    }
}

impl MenuRow {
    fn menu(self, menu: BarMenu, inside: &PressedInside) -> Element {
        let mut open = self.open;
        let is_open = *open.read() == Some(menu);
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
                    .on_press(move |_| {
                        let is_open = *open.peek() == Some(menu);
                        open.set((!is_open).then_some(menu));
                    })
                    .child(menu.title()),
            )
            .maybe_child(is_open.then(|| self.items(menu, inside.clone())))
            .into_element()
    }

    fn items(self, menu: BarMenu, inside: PressedInside) -> Rect {
        let mut open = self.open;
        rect().width(Size::px(0.)).height(Size::px(0.)).child(
            rect().width(Size::window_percent(100.)).child(
                rect()
                    .layer(MENU_LAYER)
                    .cursor(CursorIcon::Default)
                    .on_mouse_down(move |_| inside.mark())
                    .child(Menu::new().on_escape(move |()| open.set(None)).children(
                        menu.items().iter().map(|&item| {
                            if self.is_enabled(item) {
                                MenuItem::new()
                                    .on_press(move |_| self.press(item))
                                    .child(item_text(item))
                                    .into_element()
                            } else {
                                disabled_item(item)
                            }
                        }),
                    )),
            ),
        )
    }

    fn is_enabled(self, item: Item) -> bool {
        let store = self.store.read();
        let model = store.model();
        match item {
            Item::File(MenuCommand::Save) => model.has_unsaved_changes(),
            Item::File(MenuCommand::SaveAs) => model.sheet().is_some(),
            Item::File(_) => true,
            Item::Edit(command) => match command {
                EditCommand::Undo => self.edit_steps.items.enabled().undo,
                EditCommand::Redo => self.edit_steps.items.enabled().redo,
            },
        }
    }

    fn press(self, item: Item) {
        let mut open = self.open;
        if open.peek().is_none() {
            return;
        }
        open.set(None);
        match item {
            Item::File(MenuCommand::New) => self.new_sheet.open(),
            Item::File(command) => {
                press_menu_item(self.store, self.dispatcher, self.dialogs, command);
            }
            Item::Edit(command) => {
                self.edit_steps.press(command);
            }
        }
    }
}

fn disabled_item(item: Item) -> Element {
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

fn item_text(item: Item) -> Rect {
    rect()
        .horizontal()
        .spacing(24.)
        .a11y_builder({
            let text = item.text();
            move |node| node.set_value(text)
        })
        .child(item.text())
        .maybe_child(item.shortcut())
}
