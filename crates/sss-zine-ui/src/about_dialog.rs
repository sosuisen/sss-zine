use freya::{i18n::t, prelude::*};

use crate::{dialog_frame, overlay};

const APP_URL: &str = "https://github.com/sosuisen/sss-zine/";
const COPYRIGHT: &str = "(c) Hidekazu Kubota";

#[derive(PartialEq)]
pub(crate) struct AboutDialog;

impl Component for AboutDialog {
    fn render(&self) -> impl IntoElement {
        overlay(
            dialog_frame()
                .child(label().text(format!("sss-zine ver.{}", env!("CARGO_PKG_VERSION"))))
                .child(label().text(APP_URL))
                .child(label().text(COPYRIGHT))
                .child(Button::new().filled().child(t!("ok"))),
        )
    }
}
