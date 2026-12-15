use freya::prelude::*;
use sss_zine_dispatcher::{Dispatcher, Store};

use crate::{
    FileDialogs, PressedInside,
    icon_button::{Icon, IconButton},
};

#[derive(PartialEq)]
pub(crate) struct AddShapeMenu {
    pub(crate) store: State<Store>,
    pub(crate) dispatcher: State<Dispatcher>,
    pub(crate) dialogs: State<FileDialogs>,
}

impl Component for AddShapeMenu {
    fn render(&self) -> impl IntoElement {
        let mut is_open = use_state(|| false);
        let inside = use_hook(PressedInside::default);
        let names: Vec<String> = self
            .store
            .read()
            .model()
            .drawing_functions()
            .iter()
            .map(|function| function.menu_name().to_owned())
            .collect();
        rect()
            .on_global_pointer_down({
                let inside = inside.clone();
                move |_| {
                    if !inside.take() {
                        is_open.set(false);
                    }
                }
            })
            .on_mouse_down({
                let inside = inside.clone();
                move |_| inside.mark()
            })
            .child(IconButton::new(
                Icon::AddShape,
                "図形を追加",
                move |_| {
                    is_open.toggle();
                },
            ))
            .maybe_child((*is_open.read()).then(|| items(names, is_open)))
    }
}

fn items(names: Vec<String>, mut is_open: State<bool>) -> Rect {
    rect().width(Size::px(0.)).height(Size::px(0.)).child(
        rect().width(Size::window_percent(100.)).child(
            Menu::new()
                .on_escape(move |()| is_open.set(false))
                .children(
                    names
                        .into_iter()
                        .map(|name| MenuItem::new().child(name).into_element()),
                ),
        ),
    )
}
