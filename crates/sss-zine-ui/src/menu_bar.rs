use std::sync::{Arc, Mutex};

use freya::{i18n::t, prelude::*};
use futures_channel::mpsc::{UnboundedReceiver, UnboundedSender, unbounded};
use futures_util::StreamExt;
use sss_zine_dispatcher::{Dispatcher, Store};

use crate::{FileDialogs, press_menu_item};

/// An item of the file menu, in the menu bar of the OS or in the window.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum MenuCommand {
    /// Makes a new sheet.
    New,
    /// Opens a save file.
    Open,
    /// Saves the sheet.
    Save,
    /// Saves the sheet as another file.
    SaveAs,
    /// Shows the settings of the app.
    AppSettings,
    /// Ends the app.
    Quit,
}

impl MenuCommand {
    /// Returns the text of the item, the same in the menu bar and in the file menu of the window.
    pub fn text(self) -> &'static str {
        match self {
            Self::New => "新規...",
            Self::Open => "開く...",
            Self::Save => "保存",
            Self::SaveAs => "別名で保存...",
            Self::AppSettings => "アプリの設定...",
            Self::Quit => "終了",
        }
    }

    /// Returns the text of the item in the language of the screen.
    pub(crate) fn translated(self) -> String {
        match self {
            Self::New => t!("menu-new"),
            Self::Open => t!("menu-open"),
            Self::Save => t!("save"),
            Self::SaveAs => t!("menu-save-as"),
            Self::AppSettings => t!("menu-app-settings"),
            Self::Quit => t!("menu-quit"),
        }
    }
}

/// The menu bar of the OS, which takes the place of the file menu of the window.
///
/// The menu bar of the OS calls [`MenuBar::press`] from any thread. The screen does what the
/// item of the file menu of the window does. While a dialog is shown, or before the sheet is
/// made for the save items, the screen ignores the items, but not the quit item.
#[derive(Clone)]
pub struct MenuBar {
    sender: UnboundedSender<MenuCommand>,
    receiver: Arc<Mutex<Option<UnboundedReceiver<MenuCommand>>>>,
}

impl MenuBar {
    /// Returns the menu bar.
    pub fn new() -> Self {
        let (sender, receiver) = unbounded();
        Self {
            sender,
            receiver: Arc::new(Mutex::new(Some(receiver))),
        }
    }

    /// Tells the screen that the artist chose `command` in the menu bar.
    pub fn press(&self, command: MenuCommand) {
        let _ = self.sender.unbounded_send(command);
    }

    pub(crate) fn take_commands(&self) -> Option<UnboundedReceiver<MenuCommand>> {
        self.receiver
            .lock()
            .expect("the receiver is only moved out, never panicked over")
            .take()
    }
}

impl Default for MenuBar {
    fn default() -> Self {
        Self::new()
    }
}

#[derive(Clone, Copy)]
pub(crate) struct Screen {
    pub(crate) store: State<Store>,
    pub(crate) dispatcher: State<Dispatcher>,
    pub(crate) dialogs: State<FileDialogs>,
    pub(crate) creating: State<bool>,
    pub(crate) is_settings: State<bool>,
    pub(crate) is_app_settings: State<bool>,
    pub(crate) asking_path: State<bool>,
}

impl Screen {
    pub(crate) fn press(self, command: MenuCommand) {
        if !self.ignores(command) {
            press_menu_item(self.store, self.dispatcher, self.dialogs, command);
        }
    }

    fn ignores(self, command: MenuCommand) -> bool {
        let store = self.store.peek();
        let model = store.model();
        let needs_sheet = matches!(command, MenuCommand::Save | MenuCommand::SaveAs);
        let is_asking = model.confirming_leave().is_some()
            || *self.creating.peek()
            || *self.is_settings.peek()
            || *self.is_app_settings.peek()
            || *self.asking_path.peek();
        (needs_sheet && model.sheet().is_none()) || (is_asking && command != MenuCommand::Quit)
    }
}

pub(crate) fn use_menu_bar(menu_bar: Option<&MenuBar>, screen: Screen) {
    use_hook(|| {
        let Some(mut commands) = menu_bar.and_then(MenuBar::take_commands) else {
            return;
        };
        spawn(async move {
            while let Some(command) = commands.next().await {
                screen.press(command);
            }
        });
    });
}
