use std::sync::{Arc, Mutex};

use futures_channel::mpsc::{UnboundedReceiver, UnboundedSender, unbounded};

/// An item of the menu bar of the OS.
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
    /// Ends the app.
    Quit,
}

/// The menu bar of the OS, which takes the place of the file menu of the window.
///
/// The menu bar of the OS calls [`MenuBar::press`] from any thread. The screen does what the
/// item of the file menu of the window does.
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
