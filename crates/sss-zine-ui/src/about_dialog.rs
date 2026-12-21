use freya::prelude::*;

use crate::{dialog_frame, overlay};

#[derive(PartialEq)]
pub(crate) struct AboutDialog;

impl Component for AboutDialog {
    fn render(&self) -> impl IntoElement {
        overlay(
            dialog_frame()
                .child(label().text(format!("sss-zine ver.{}", env!("CARGO_PKG_VERSION")))),
        )
    }
}
