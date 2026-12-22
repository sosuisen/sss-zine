use freya::prelude::*;
use sss_zine_dispatcher::Store;

use crate::{app_dialogs::AppDialogs, drawing_menu::failed_plugin};

#[derive(Clone, Copy, PartialEq)]
pub(crate) struct ModalDialogs {
    pub(crate) store: State<Store>,
    pub(crate) creating: State<bool>,
    pub(crate) is_settings: State<bool>,
    pub(crate) app_dialogs: AppDialogs,
    pub(crate) asking_path: State<bool>,
    pub(crate) chosen_shape: State<Option<String>>,
}

impl ModalDialogs {
    pub(crate) fn is_shown(self) -> bool {
        self.shown().contains(&true)
    }

    pub(crate) fn shown(self) -> [bool; 9] {
        let store = self.store.read();
        let model = store.model();
        [
            model.confirming_leave().is_some(),
            !model.missing_fonts().is_empty(),
            model.pending_background_image().is_some(),
            failed_plugin(self.chosen_shape, model).is_some(),
            *self.creating.read(),
            *self.is_settings.read(),
            *self.app_dialogs.settings.read(),
            *self.app_dialogs.about.read(),
            *self.asking_path.read(),
        ]
    }
}
