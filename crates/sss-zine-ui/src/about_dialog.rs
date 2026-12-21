use freya::{i18n::t, prelude::*};
use sss_zine_dispatcher::Store;

use crate::{dialog_frame, is_dialog_escape, overlay};

const APP_URL: &str = "https://github.com/sosuisen/sss-zine/";
const COPYRIGHT: &str = "(c) Hidekazu Kubota";

#[derive(PartialEq)]
pub(crate) struct AboutDialog {
    pub(crate) store: State<Store>,
    pub(crate) shown: State<bool>,
}

impl Component for AboutDialog {
    fn render(&self) -> impl IntoElement {
        let store = self.store;
        let mut shown = self.shown;
        let was_confirming = store.read().model().confirming_leave().is_some();
        overlay(
            dialog_frame()
                .child(label().text(format!("sss-zine ver.{}", env!("CARGO_PKG_VERSION"))))
                .child(label().text(APP_URL))
                .child(label().text(COPYRIGHT))
                .child(
                    Button::new()
                        .filled()
                        .on_press(move |_| shown.set(false))
                        .child(t!("ok")),
                ),
        )
        .on_global_key_down(move |event: Event<KeyboardEventData>| {
            if is_dialog_escape(&event, store, was_confirming, &[]) {
                shown.set_if_modified(false);
            }
        })
    }
}
