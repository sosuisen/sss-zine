use fluent::{FluentBundle, FluentResource};
use sss_zine_core::Language;

use crate::{
    MenuCommand,
    language::{language_id, translations_of},
};

/// The texts of the menu bar of macOS, in one language.
///
/// The texts come from the same translations as the screen.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct MenuTexts {
    /// The title of the file menu.
    pub file: String,
    /// The title of the edit menu.
    pub edit: String,
    /// The item that takes back the last step.
    pub undo: String,
    /// The item that does the step that was taken back again.
    pub redo: String,
    /// The item that shows what the app is.
    pub about: String,
    /// The item that shows the settings of the app.
    pub settings: String,
    /// The menu of the services of macOS.
    pub services: String,
    /// The item that hides the app.
    pub hide: String,
    /// The item that hides the other apps.
    pub hide_others: String,
    /// The item that shows all the apps.
    pub show_all: String,
    /// The item that ends the app.
    pub quit: String,
    new: String,
    open: String,
    save: String,
    save_as: String,
    app_settings: String,
    about_command: String,
    quit_command: String,
}

impl MenuTexts {
    /// Returns the text of the item of `command`.
    pub fn command(&self, command: MenuCommand) -> &str {
        match command {
            MenuCommand::New => &self.new,
            MenuCommand::Open => &self.open,
            MenuCommand::Save => &self.save,
            MenuCommand::SaveAs => &self.save_as,
            MenuCommand::AppSettings => &self.app_settings,
            MenuCommand::About => &self.about_command,
            MenuCommand::Quit => &self.quit_command,
        }
    }
}

/// Returns the texts of the menu bar of macOS in `language`.
///
/// # Panics
///
/// Panics if the translations of `language` are not valid Fluent or lack a key of the menu
/// bar. The tests of the translations check both.
pub fn menu_texts(language: Language) -> MenuTexts {
    let mut bundle = FluentBundle::new(vec![language_id(language)]);
    bundle.set_use_isolating(false);
    bundle
        .add_resource(
            FluentResource::try_new(translations_of(language).to_owned())
                .expect("the translations are valid Fluent"),
        )
        .expect("the translations have each key once");
    MenuTexts {
        file: translate("file", &bundle),
        edit: translate("edit-menu", &bundle),
        undo: translate("menu-undo", &bundle),
        redo: translate("menu-redo", &bundle),
        about: translate("mac-about", &bundle),
        settings: translate("mac-settings", &bundle),
        services: translate("mac-services", &bundle),
        hide: translate("mac-hide", &bundle),
        hide_others: translate("mac-hide-others", &bundle),
        show_all: translate("mac-show-all", &bundle),
        quit: translate("mac-quit", &bundle),
        new: translate("menu-new", &bundle),
        open: translate("menu-open", &bundle),
        save: translate("save", &bundle),
        save_as: translate("menu-save-as", &bundle),
        app_settings: translate("menu-app-settings", &bundle),
        about_command: translate("menu-about", &bundle),
        quit_command: translate("menu-quit", &bundle),
    }
}

fn translate(key: &str, bundle: &FluentBundle<FluentResource>) -> String {
    let pattern = bundle
        .get_message(key)
        .and_then(|message| message.value())
        .expect("the key is in the translations");
    bundle
        .format_pattern(pattern, None, &mut Vec::new())
        .into_owned()
}
