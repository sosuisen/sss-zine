//! The menu bar of macOS.
//!
//! The menu bar takes the place of the menu row of the window. The items of the file menu
//! go to the screen through [`MenuBar`].
//!
//! macOS gives the keys of the undo item and the redo item to the menu bar, not to the window.
//! The two items give the key back to the window, whether the artist presses the key or clicks
//! the item. The window alone decides what the key does.
//!
//! The Dock, logging out, restarting and other apps ask the app to quit with the quit Apple
//! event. The app takes it as the quit item of the menu bar, so the artist is asked about
//! unsaved changes, as with the close button of the window.

use std::{cell::RefCell, sync::Arc};

use freya::{
    prelude::*,
    winit::{event_loop::EventLoop, platform::macos::EventLoopBuilderExtMacOS, window::WindowId},
};
use freya_winit::plugins::{FreyaPlugin, PluginEvent, PluginHandle};
use muda::{Menu, MenuEvent, MenuItem, PredefinedMenuItem, Submenu, accelerator::Accelerator};
use objc2::{
    DefinedClass, MainThreadMarker, MainThreadOnly, class, define_class, msg_send,
    rc::Retained,
    runtime::{AnyObject, NSObject},
    sel,
};
use sss_zine_core::Language;
use sss_zine_ui::{EditCommand, EnabledEditItems, MenuBar, MenuCommand, MenuTexts, menu_texts};

const APP_NAME: &str = "sss-zine";
const QUIT_KEY: &str = "CmdOrCtrl+Q";
const SAVE_KEY: &str = "CmdOrCtrl+S";
const SETTINGS_KEY: &str = "CmdOrCtrl+Comma";
const UNDO_KEY: &str = "CmdOrCtrl+Z";
const REDO_KEY: &str = "Shift+CmdOrCtrl+Z";
const SHIFT_FLAG: usize = 1 << 17;
const COMMAND_FLAG: usize = 1 << 20;
const CORE_EVENT_CLASS: u32 = u32::from_be_bytes(*b"aevt");
const QUIT_APPLICATION: u32 = u32::from_be_bytes(*b"quit");
const FILE_ITEMS: [MenuCommand; 4] = [
    MenuCommand::New,
    MenuCommand::Open,
    MenuCommand::Save,
    MenuCommand::SaveAs,
];

thread_local! {
    static ITEMS: RefCell<Option<Items>> = const { RefCell::new(None) };
    static WINDOW: RefCell<Option<(PluginHandle, WindowId)>> = const { RefCell::new(None) };
    static QUIT_HANDLER: RefCell<Option<Retained<QuitHandler>>> = const { RefCell::new(None) };
}

define_class!(
    #[unsafe(super(NSObject))]
    #[thread_kind = MainThreadOnly]
    #[ivars = MenuBar]
    struct QuitHandler;

    impl QuitHandler {
        #[unsafe(method(handleQuit:withReply:))]
        fn handle_quit(&self, _event: Option<&AnyObject>, _reply: Option<&AnyObject>) {
            self.ivars().press(MenuCommand::Quit);
        }
    }
);

struct WindowKeys;

impl FreyaPlugin for WindowKeys {
    fn plugin_id(&self) -> &'static str {
        "sss-zine-window-keys"
    }

    fn on_event(&mut self, event: &mut PluginEvent, handle: PluginHandle) {
        if let PluginEvent::WindowCreated { window, .. } = event {
            WINDOW.with_borrow_mut(|kept| *kept = Some((handle, window.id())));
        }
    }
}

struct Items {
    file: Submenu,
    edit: Submenu,
    undo: MenuItem,
    redo: MenuItem,
    about: MenuItem,
    settings: MenuItem,
    services: PredefinedMenuItem,
    hide: PredefinedMenuItem,
    hide_others: PredefinedMenuItem,
    show_all: PredefinedMenuItem,
    quit: MenuItem,
    file_items: Vec<(MenuCommand, MenuItem)>,
}

impl Items {
    fn show(&self, texts: &MenuTexts) {
        self.file.set_text(&texts.file);
        self.edit.set_text(&texts.edit);
        self.undo.set_text(&texts.undo);
        self.redo.set_text(&texts.redo);
        self.about.set_text(&texts.about);
        self.settings.set_text(&texts.settings);
        self.services.set_text(&texts.services);
        self.hide.set_text(&texts.hide);
        self.hide_others.set_text(&texts.hide_others);
        self.show_all.set_text(&texts.show_all);
        self.quit.set_text(&texts.quit);
        for (command, item) in &self.file_items {
            item.set_text(texts.command(*command));
        }
    }

    fn enable(&self, enabled: EnabledEditItems) {
        self.undo.set_enabled(enabled.undo);
        self.redo.set_enabled(enabled.redo);
    }
}

/// Returns `config` with the menu bar of macOS in `language`, and the menu that must live
/// while the app runs.
///
/// The default menu of winit is turned off. Its quit item ends the app without asking about
/// unsaved changes. When the screen changes its language, the menu bar follows it.
pub(crate) fn with_menu_bar(
    config: LaunchConfig,
    menu_bar: MenuBar,
    language: Language,
) -> (LaunchConfig, Menu) {
    let event_loop = EventLoop::<NativeEvent>::with_user_event()
        .with_default_menu(false)
        .build()
        .expect("the event loop of the window is made once, at the start");
    let (menu, items) = menu(&menu_texts(language));
    ITEMS.with_borrow_mut(|kept| *kept = Some(items));
    menu_bar.on_language(|language| {
        let texts = menu_texts(language);
        ITEMS.with_borrow(|items| {
            if let Some(items) = items {
                items.show(&texts);
            }
        });
    });
    menu_bar.on_edit_items(|enabled| {
        ITEMS.with_borrow(|items| {
            if let Some(items) = items {
                items.enable(enabled);
            }
        });
    });
    menu.init_for_nsapp();
    MenuEvent::set_event_handler(Some(Arc::new(move |event: MenuEvent| {
        if let Some(command) = command_of(event.id.as_ref()) {
            menu_bar.press(command);
        } else if let Some(command) = edit_command_of(event.id.as_ref()) {
            press_key_in_the_window(command);
        }
    })));
    (
        config.with_event_loop(event_loop).with_plugin(WindowKeys),
        menu,
    )
}

fn press_key_in_the_window(command: EditCommand) {
    WINDOW.with_borrow(|window| {
        if let Some((handle, id)) = window {
            for event in command.key_events(held_modifiers()) {
                handle.send_platform_event(event, *id);
            }
        }
    });
}

fn held_modifiers() -> Modifiers {
    // SAFETY: `modifierFlags` of the class `NSEvent` takes no arguments and returns an
    // `NSUInteger`, which is a `usize`.
    let flags: usize = unsafe { msg_send![class!(NSEvent), modifierFlags] };
    let mut held = Modifiers::empty();
    held.set(Modifiers::META, flags & COMMAND_FLAG != 0);
    held.set(Modifiers::SHIFT, flags & SHIFT_FLAG != 0);
    held
}

fn menu(texts: &MenuTexts) -> (Menu, Items) {
    let separator = PredefinedMenuItem::separator();
    let quit = item(MenuCommand::Quit, &texts.quit, Some(QUIT_KEY));
    let settings = item(
        MenuCommand::AppSettings,
        &texts.settings,
        Some(SETTINGS_KEY),
    );
    let about = item(MenuCommand::About, &texts.about, None);
    let services = PredefinedMenuItem::services(Some(&texts.services));
    let hide = PredefinedMenuItem::hide(Some(&texts.hide));
    let hide_others = PredefinedMenuItem::hide_others(Some(&texts.hide_others));
    let show_all = PredefinedMenuItem::show_all(Some(&texts.show_all));
    let app = Submenu::with_items(
        APP_NAME,
        true,
        &[
            &about,
            &separator,
            &settings,
            &separator,
            &services,
            &separator,
            &hide,
            &hide_others,
            &show_all,
            &separator,
            &quit,
        ],
    )
    .expect("the app menu is made from fixed items");
    let file_items = FILE_ITEMS.map(|command| {
        (
            command,
            item(command, texts.command(command), key_of(command)),
        )
    });
    let file_entries: Vec<&dyn muda::IsMenuItem> = file_items
        .iter()
        .map(|(_, item)| item as &dyn muda::IsMenuItem)
        .collect();
    let file = Submenu::with_items(&texts.file, true, &file_entries)
        .expect("the file menu is made from fixed items");
    let undo = edit_item(EditCommand::Undo, &texts.undo, UNDO_KEY);
    let redo = edit_item(EditCommand::Redo, &texts.redo, REDO_KEY);
    let edit = Submenu::with_items(&texts.edit, true, &[&undo, &redo])
        .expect("the edit menu is made from fixed items");
    let menu =
        Menu::with_items(&[&app, &file, &edit]).expect("the menu bar is made from fixed menus");
    let items = Items {
        file,
        edit,
        undo,
        redo,
        about,
        settings,
        services,
        hide,
        hide_others,
        show_all,
        quit,
        file_items: file_items.into(),
    };
    (menu, items)
}

fn key_of(command: MenuCommand) -> Option<&'static str> {
    (command == MenuCommand::Save).then_some(SAVE_KEY)
}

fn item(command: MenuCommand, text: &str, key: Option<&str>) -> MenuItem {
    MenuItem::with_id(id_of(command), text, true, key.map(accelerator))
}

fn edit_item(command: EditCommand, text: &str, key: &str) -> MenuItem {
    MenuItem::with_id(edit_id_of(command), text, false, Some(accelerator(key)))
}

fn accelerator(key: &str) -> Accelerator {
    key.parse()
        .expect("the keys of the menu are fixed and valid")
}

fn edit_id_of(command: EditCommand) -> &'static str {
    match command {
        EditCommand::Undo => "undo",
        EditCommand::Redo => "redo",
    }
}

fn edit_command_of(id: &str) -> Option<EditCommand> {
    [EditCommand::Undo, EditCommand::Redo]
        .into_iter()
        .find(|command| edit_id_of(*command) == id)
}

fn id_of(command: MenuCommand) -> &'static str {
    match command {
        MenuCommand::New => "new",
        MenuCommand::Open => "open",
        MenuCommand::Save => "save",
        MenuCommand::SaveAs => "save-as",
        MenuCommand::AppSettings => "app-settings",
        MenuCommand::About => "about",
        MenuCommand::Quit => "quit",
    }
}

fn command_of(id: &str) -> Option<MenuCommand> {
    [
        FILE_ITEMS.as_slice(),
        &[
            MenuCommand::About,
            MenuCommand::AppSettings,
            MenuCommand::Quit,
        ],
    ]
    .concat()
    .into_iter()
    .find(|command| id_of(*command) == id)
}

/// Makes the quit Apple event press the quit item of `menu_bar`.
///
/// It must be called after the app has started, because `AppKit` puts its own handler of the
/// event in place while the app starts. The handler of `AppKit` ends the app without asking.
/// The second call and later ones do nothing.
pub(crate) fn take_quit_requests(menu_bar: &MenuBar) {
    QUIT_HANDLER.with_borrow_mut(|kept| {
        if kept.is_none() {
            *kept = Some(quit_handler(menu_bar.clone()));
        }
    });
}

fn quit_handler(menu_bar: MenuBar) -> Retained<QuitHandler> {
    let main_thread =
        MainThreadMarker::new().expect("the requests to quit are taken on the main thread");
    let handler = main_thread.alloc::<QuitHandler>().set_ivars(menu_bar);
    // SAFETY: `init` of `NSObject` takes no arguments and returns the initialized object.
    let handler: Retained<QuitHandler> = unsafe { msg_send![super(handler), init] };
    // SAFETY: `sharedAppleEventManager` takes no arguments and returns the shared manager.
    // `setEventHandler:andSelector:forEventClass:andEventID:` takes an object, a selector and
    // two four-character codes, and returns nothing. The handler answers the selector with an
    // event and a reply, as the manager calls it. The manager is not said to keep the handler, so
    // `QUIT_HANDLER` keeps it while the app runs.
    unsafe {
        let manager: Retained<AnyObject> =
            msg_send![class!(NSAppleEventManager), sharedAppleEventManager];
        let _: () = msg_send![
            &manager,
            setEventHandler: &*handler,
            andSelector: sel!(handleQuit:withReply:),
            forEventClass: CORE_EVENT_CLASS,
            andEventID: QUIT_APPLICATION
        ];
    }
    handler
}
