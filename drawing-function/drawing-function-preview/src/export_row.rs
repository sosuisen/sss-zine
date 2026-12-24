use color_picker::{TextField, pointed_button};
use freya::prelude::*;

use crate::{
    export::{Exporter, REFUSED},
    fields::ERROR_COLOR,
    model::{Export, accepts_destination, destination_folder},
};

const SPACING: f32 = 4.;
const BUILDING: &str = "Building. The first build can take minutes.";

#[derive(PartialEq)]
pub(crate) struct ExportRow {
    pub(crate) exporter: Exporter,
}

impl Component for ExportRow {
    fn render(&self) -> impl IntoElement {
        let subfolder = use_state(String::new);
        let mut export = use_state(|| Export::Idle);
        let accepted = accepts_destination(&subfolder.read());
        let building = *export.read() == Export::Building;
        let exporter = self.exporter.clone();
        let start = move |_| {
            if *export.peek() == Export::Building {
                return;
            }
            export.set(Export::Building);
            let (exporter, subfolder) = (exporter.clone(), subfolder.peek().clone());
            spawn(async move {
                let result = thread(move || exporter.export(&subfolder)).await;
                export.set(result.into());
            });
        };
        let destination = if accepted {
            let folder = destination_folder(self.exporter.plugin_folder(), &subfolder.read());
            label().text(folder.display().to_string())
        } else {
            label().color(ERROR_COLOR).text(REFUSED)
        };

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
                    .child(TextField::new(
                        Input::new(subfolder)
                            .placeholder("Subfolder")
                            .width(Size::flex(1.)),
                    ))
                    .child(
                        pointed_button()
                            .enabled(accepted && !building)
                            .on_press(start)
                            .child("Export"),
                    ),
            )
            .child(destination.width(Size::fill()))
            .maybe_child(result(&export.read()))
    }
}

fn result(export: &Export) -> Option<Label> {
    let shown = match export {
        Export::Idle => return None,
        Export::Building => label().text(BUILDING),
        Export::Done(file) => label().text(format!("Exported to {}", file.display())),
        Export::Failed(reason) => label().color(ERROR_COLOR).text(reason.clone()),
    };
    Some(shown.width(Size::fill()))
}
