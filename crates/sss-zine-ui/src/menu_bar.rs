use std::sync::{Arc, Mutex, PoisonError};

use freya::{i18n::t, prelude::*};
use futures_channel::mpsc::{UnboundedReceiver, UnboundedSender, unbounded};
use futures_util::StreamExt;
use sss_zine_core::Language;
use sss_zine_dispatcher::{Dispatcher, Store};

use crate::{
    EditCommand, EnabledEditItems, FileDialogs, edit_items::EditItems, field_leaving::FieldLeaving,
    modal_dialogs::ModalDialogs, press_menu_item, send,
};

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
    /// Shows the name, the version, and the web page of the app.
    About,
    /// Ends the app.
    Quit,
}

impl MenuCommand {
    /// Returns the text of the item in the language of the screen.
    pub(crate) fn translated(self) -> String {
        match self {
            Self::New => t!("menu-new"),
            Self::Open => t!("menu-open"),
            Self::Save => t!("save"),
            Self::SaveAs => t!("menu-save-as"),
            Self::AppSettings => t!("menu-app-settings"),
            Self::About => t!("menu-about"),
            Self::Quit => t!("menu-quit"),
        }
    }
}

/// The menu bar of the OS, which takes the place of the menu row of the window.
///
/// The menu bar of the OS calls [`MenuBar::press`] from any thread. The screen does what the
/// item of the file menu of the window does. While a dialog is shown, or before the sheet is
/// made for the save items, the screen ignores the items, but not the quit item.
#[derive(Clone)]
pub struct MenuBar {
    sender: UnboundedSender<MenuCommand>,
    receiver: Arc<Mutex<Option<UnboundedReceiver<MenuCommand>>>>,
    edit_sender: UnboundedSender<EditCommand>,
    edit_receiver: Arc<Mutex<Option<UnboundedReceiver<EditCommand>>>>,
    language_listener: Arc<Mutex<Option<LanguageListener>>>,
    edit_items_listener: Arc<Mutex<Option<EditItemsListener>>>,
}

type LanguageListener = Box<dyn Fn(Language) + Send>;
type EditItemsListener = Box<dyn Fn(EnabledEditItems) + Send>;

impl MenuBar {
    /// Returns the menu bar.
    pub fn new() -> Self {
        let (sender, receiver) = unbounded();
        let (edit_sender, edit_receiver) = unbounded();
        Self {
            sender,
            receiver: Arc::new(Mutex::new(Some(receiver))),
            edit_sender,
            edit_receiver: Arc::new(Mutex::new(Some(edit_receiver))),
            language_listener: Arc::new(Mutex::new(None)),
            edit_items_listener: Arc::new(Mutex::new(None)),
        }
    }

    /// Tells the screen that the artist chose `command` in the menu bar.
    pub fn press(&self, command: MenuCommand) {
        let _ = self.sender.unbounded_send(command);
    }

    /// Tells the screen that the artist chose `command` of the edit menu in the menu bar.
    ///
    /// The screen first takes the focus away from a field, so the value of the field is
    /// settled. After that it does what the item of the edit menu of the window does.
    /// While [`MenuBar::on_edit_items`] tells that no item can be chosen, the screen ignores
    /// `command`.
    pub fn press_edit(&self, command: EditCommand) {
        let _ = self.edit_sender.unbounded_send(command);
    }

    /// Calls `listener` with the language of the screen, at the start and each time it changes.
    ///
    /// The screen calls `listener` on its own thread.
    pub fn on_language(&self, listener: impl Fn(Language) + Send + 'static) {
        *self
            .language_listener
            .lock()
            .unwrap_or_else(PoisonError::into_inner) = Some(Box::new(listener));
    }

    pub(crate) fn tell_language(&self, language: Language) {
        if let Some(listener) = self
            .language_listener
            .lock()
            .unwrap_or_else(PoisonError::into_inner)
            .as_ref()
        {
            listener(language);
        }
    }

    /// Calls `listener` with the items of the edit menu that the artist can choose, at the start
    /// and each time they change.
    ///
    /// While a field has the focus, both items can be chosen, because the value of the field
    /// may become a step when the field loses the focus.
    /// The screen calls `listener` on its own thread.
    pub fn on_edit_items(&self, listener: impl Fn(EnabledEditItems) + Send + 'static) {
        *self
            .edit_items_listener
            .lock()
            .unwrap_or_else(PoisonError::into_inner) = Some(Box::new(listener));
    }

    pub(crate) fn tell_edit_items(&self, items: EnabledEditItems) {
        if let Some(listener) = self
            .edit_items_listener
            .lock()
            .unwrap_or_else(PoisonError::into_inner)
            .as_ref()
        {
            listener(items);
        }
    }

    pub(crate) fn take_commands(&self) -> Option<UnboundedReceiver<MenuCommand>> {
        taken(&self.receiver)
    }

    fn take_edit_commands(&self) -> Option<UnboundedReceiver<EditCommand>> {
        taken(&self.edit_receiver)
    }
}

fn taken<T>(receiver: &Mutex<Option<UnboundedReceiver<T>>>) -> Option<UnboundedReceiver<T>> {
    receiver
        .lock()
        .expect("the receiver is only moved out, never panicked over")
        .take()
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
    pub(crate) modals: ModalDialogs,
}

impl Screen {
    pub(crate) fn press(self, command: MenuCommand) {
        if !self.ignores(command) {
            press_menu_item(self.store, self.dispatcher, self.dialogs, command);
        }
    }

    fn press_edit(self, command: EditCommand) {
        send(self.store, self.dispatcher, self.dialogs, command.event());
    }

    fn ignores(self, command: MenuCommand) -> bool {
        let store = self.store.peek();
        let model = store.model();
        let needs_sheet = matches!(command, MenuCommand::Save | MenuCommand::SaveAs);
        (needs_sheet && model.sheet().is_none())
            || (self.modals.is_shown() && command != MenuCommand::Quit)
    }
}

pub(crate) fn use_menu_bar(menu_bar: Option<&MenuBar>, screen: Screen, edit_items: EditItems) {
    let Some(menu_bar) = menu_bar else {
        return;
    };
    use_hook(|| {
        let Some(mut commands) = menu_bar.take_commands() else {
            return;
        };
        spawn(async move {
            while let Some(command) = commands.next().await {
                screen.press(command);
            }
        });
    });
    FieldLeaving::use_for(|mut leaving| {
        let Some(mut commands) = menu_bar.take_edit_commands() else {
            return;
        };
        spawn(async move {
            while let Some(command) = commands.next().await {
                if !edit_items.are_stopped() {
                    leaving.leave_field().await;
                    screen.press_edit(command);
                }
            }
        });
    });
}
