use freya::prelude::*;
use sss_zine_core::{DrawingObject, Model};

const OPTIONS: &str = "描画オプションパネル";

pub(crate) fn drawing_options(model: &Model) -> Option<Rect> {
    model.drawing_panel()?;
    let drawing = model.selected_object()?.as_drawing()?;
    let (name, description) = title(model, drawing);
    Some(
        rect()
            .a11y_role(AccessibilityRole::Group)
            .a11y_alt(OPTIONS)
            .width(Size::fill())
            .height(Size::flex(1.))
            .padding(8.)
            .spacing(6.)
            .background((38, 38, 38))
            .child(label().font_weight(FontWeight::BOLD).text(name))
            .maybe_child((!description.is_empty()).then(|| label().text(description))),
    )
}

fn title(model: &Model, drawing: &DrawingObject) -> (String, String) {
    let function = model
        .drawing_functions()
        .iter()
        .find(|function| function.plugin == drawing.plugin());
    match function {
        Some(function) => (
            function.menu_name().to_owned(),
            function
                .metadata
                .as_ref()
                .map(|metadata| metadata.description.clone())
                .unwrap_or_default(),
        ),
        None => (drawing.plugin().to_owned(), String::new()),
    }
}
