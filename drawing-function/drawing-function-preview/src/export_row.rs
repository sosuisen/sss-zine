use freya::prelude::*;

use crate::{export::Exporter, model::destination_folder};

const SPACING: f32 = 4.;

#[derive(PartialEq)]
pub(crate) struct ExportRow {
    pub(crate) exporter: Exporter,
}

impl Component for ExportRow {
    fn render(&self) -> impl IntoElement {
        let subfolder = use_state(String::new);
        let folder = destination_folder(self.exporter.plugin_folder(), &subfolder.read());

        rect()
            .width(Size::fill())
            .spacing(SPACING)
            .a11y_role(AccessibilityRole::Group)
            .a11y_alt("Export")
            .child(
                rect()
                    .horizontal()
                    .width(Size::fill())
                    .content(Content::Flex)
                    .cross_align(Alignment::Center)
                    .spacing(SPACING)
                    .child(
                        Input::new(subfolder)
                            .placeholder("Subfolder")
                            .width(Size::flex(1.)),
                    )
                    .child(Button::new().child("Export")),
            )
            .child(
                label()
                    .width(Size::fill())
                    .text(folder.display().to_string()),
            )
    }
}
