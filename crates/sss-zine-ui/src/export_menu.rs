use freya::{i18n::t, prelude::*};
use sss_zine_core::{Event as ModelEvent, ExportKind};
use sss_zine_dispatcher::{Dispatcher, Store};

use crate::{
    FileDialogs, PressedInside,
    floating_dialog::MENU_LAYER,
    focus_trap::use_modal_coming_up,
    icon_button::{Icon, IconButton},
    send, use_open_menu,
};

#[derive(PartialEq)]
pub(crate) struct ExportMenu {
    pub(crate) store: State<Store>,
    pub(crate) dispatcher: State<Dispatcher>,
    pub(crate) dialogs: State<FileDialogs>,
    pub(crate) is_open: State<bool>,
    pub(crate) is_enabled: bool,
}

impl Component for ExportMenu {
    fn render(&self) -> impl IntoElement {
        let mut is_open = self.is_open;
        use_open_menu(*is_open.read());
        use_modal_coming_up(move || is_open.set_if_modified(false));
        let inside = use_hook(PressedInside::default);
        let (store, dispatcher, dialogs) = (self.store, self.dispatcher, self.dialogs);
        let row = |name: String, kind: ExportKind| {
            let inside = inside.clone();
            rect()
                .width(Size::fill_minimum())
                .content(Content::fit())
                .cursor(CursorIcon::Default)
                .on_mouse_down(move |_| inside.mark())
                .on_press(|event: Event<PressEventData>| event.stop_propagation())
                .child(
                    MenuItem::new()
                        .on_press(move |_| {
                            is_open.set(false);
                            send(store, dispatcher, dialogs, ModelEvent::ExportPressed(kind));
                        })
                        .child(name),
                )
        };
        let rows = (*is_open.read()).then(|| {
            rect().width(Size::px(0.)).height(Size::px(0.)).child(
                rect().width(Size::window_percent(100.)).child(
                    rect().layer(MENU_LAYER).cursor(CursorIcon::Default).child(
                        Menu::new()
                            .on_escape(move |()| is_open.set(false))
                            .child(row(t!("export-png"), ExportKind::Png))
                            .child(row(t!("export-pdf"), ExportKind::Pdf)),
                    ),
                ),
            )
        });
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
            .child(
                IconButton::new(Icon::Export, t!("export"), move |_| {
                    is_open.toggle();
                })
                .enabled(self.is_enabled),
            )
            .maybe_child(rows)
    }
}
