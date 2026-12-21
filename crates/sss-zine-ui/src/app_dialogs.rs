use freya::prelude::*;
use sss_zine_dispatcher::{Dispatcher, Store};

use crate::{FileDialogs, about_dialog::AboutDialog, app_settings_dialog::AppSettingsDialog};

#[derive(Clone, Copy, PartialEq)]
pub(crate) struct AppDialogs {
    pub(crate) settings: State<bool>,
    pub(crate) about: State<bool>,
}

impl AppDialogs {
    pub(crate) fn use_new() -> Self {
        Self {
            settings: use_state(|| false),
            about: use_state(|| false),
        }
    }

    pub(crate) fn is_shown(self) -> bool {
        *self.settings.read() || *self.about.read()
    }

    pub(crate) fn is_shown_now(self) -> bool {
        *self.settings.peek() || *self.about.peek()
    }

    pub(crate) fn shown(
        self,
        store: State<Store>,
        dispatcher: State<Dispatcher>,
        dialogs: State<FileDialogs>,
    ) -> Vec<Element> {
        let settings = (*self.settings.read()).then(|| {
            AppSettingsDialog {
                store,
                dispatcher,
                dialogs,
                shown: self.settings,
            }
            .into_element()
        });
        let about = (*self.about.read()).then(|| {
            AboutDialog {
                store,
                shown: self.about,
            }
            .into_element()
        });
        settings.into_iter().chain(about).collect()
    }
}
