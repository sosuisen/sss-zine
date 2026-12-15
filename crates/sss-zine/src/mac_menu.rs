//! The menu bar of macOS.
//!
//! The menu bar takes the place of the file menu of the window. The items of the file menu
//! go to the screen through [`MenuBar`].

use std::sync::Arc;

use freya::{
    prelude::*,
    winit::{event_loop::EventLoop, platform::macos::EventLoopBuilderExtMacOS},
};
use muda::{
    AboutMetadata, Menu, MenuEvent, MenuItem, PredefinedMenuItem, Submenu, accelerator::Accelerator,
};
use sss_zine_ui::{MenuBar, MenuCommand};

const APP_NAME: &str = "sss-zine";
const FILE: &str = "ファイル";
const QUIT_KEY: &str = "CmdOrCtrl+Q";
const SAVE_KEY: &str = "CmdOrCtrl+S";
const SETTINGS: &str = "設定...";
const SETTINGS_KEY: &str = "CmdOrCtrl+Comma";
const FILE_ITEMS: [MenuCommand; 4] = [
    MenuCommand::New,
    MenuCommand::Open,
    MenuCommand::Save,
    MenuCommand::SaveAs,
];

/// Returns `config` with the menu bar of macOS, and the menu that must live while the app runs.
///
/// The default menu of winit is turned off. Its quit item ends the app without asking about
/// unsaved changes.
pub(crate) fn with_menu_bar(config: LaunchConfig, menu_bar: MenuBar) -> (LaunchConfig, Menu) {
    let event_loop = EventLoop::<NativeEvent>::with_user_event()
        .with_default_menu(false)
        .build()
        .expect("the event loop of the window is made once, at the start");
    let menu = menu();
    menu.init_for_nsapp();
    MenuEvent::set_event_handler(Some(Arc::new(move |event: MenuEvent| {
        if let Some(command) = command_of(event.id.as_ref()) {
            menu_bar.press(command);
        }
    })));
    (config.with_event_loop(event_loop), menu)
}

fn menu() -> Menu {
    let separator = PredefinedMenuItem::separator();
    let quit = item(
        MenuCommand::Quit,
        &format!("{APP_NAME}を終了"),
        Some(QUIT_KEY),
    );
    let settings = item(MenuCommand::AppSettings, SETTINGS, Some(SETTINGS_KEY));
    let app = Submenu::with_items(
        APP_NAME,
        true,
        &[
            &PredefinedMenuItem::about(
                Some(&format!("{APP_NAME}について")),
                Some(AboutMetadata::default()),
            ),
            &separator,
            &settings,
            &separator,
            &PredefinedMenuItem::services(Some("サービス")),
            &separator,
            &PredefinedMenuItem::hide(Some(&format!("{APP_NAME}を隠す"))),
            &PredefinedMenuItem::hide_others(Some("ほかを隠す")),
            &PredefinedMenuItem::show_all(Some("すべてを表示")),
            &separator,
            &quit,
        ],
    )
    .expect("the app menu is made from fixed items");
    let file_items = FILE_ITEMS.map(|command| item(command, command.text(), key_of(command)));
    let file_items: Vec<&dyn muda::IsMenuItem> = file_items
        .iter()
        .map(|item| item as &dyn muda::IsMenuItem)
        .collect();
    let file = Submenu::with_items(FILE, true, &file_items)
        .expect("the file menu is made from fixed items");
    Menu::with_items(&[&app, &file]).expect("the menu bar is made from fixed menus")
}

fn key_of(command: MenuCommand) -> Option<&'static str> {
    (command == MenuCommand::Save).then_some(SAVE_KEY)
}

fn item(command: MenuCommand, text: &str, key: Option<&str>) -> MenuItem {
    let accelerator = key.map(|key| {
        key.parse::<Accelerator>()
            .expect("the keys of the menu are fixed and valid")
    });
    MenuItem::with_id(id_of(command), text, true, accelerator)
}

fn id_of(command: MenuCommand) -> &'static str {
    match command {
        MenuCommand::New => "new",
        MenuCommand::Open => "open",
        MenuCommand::Save => "save",
        MenuCommand::SaveAs => "save-as",
        MenuCommand::AppSettings => "app-settings",
        MenuCommand::Quit => "quit",
    }
}

fn command_of(id: &str) -> Option<MenuCommand> {
    [
        FILE_ITEMS.as_slice(),
        &[MenuCommand::AppSettings, MenuCommand::Quit],
    ]
    .concat()
    .into_iter()
    .find(|command| id_of(*command) == id)
}
