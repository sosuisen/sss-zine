use freya::prelude::*;
use sss_zine_core::{Event as ModelEvent, Model, Sheet};
use sss_zine_dispatcher::{Dispatcher, Store};

use crate::{SaveDialog, send};

const SAVE_FAILED: &str = "保存できませんでした";

const SAVE_FAILED_COLOR: (u8, u8, u8) = (255, 140, 140);

pub(crate) fn toolbar(
    sheet: &Sheet,
    model: &Model,
    store: State<Store>,
    dispatcher: State<Dispatcher>,
    save_dialog: State<SaveDialog>,
) -> Rect {
    let size = sheet.size();
    let mut toolbar = rect()
        .a11y_role(AccessibilityRole::Toolbar)
        .a11y_alt("ツールバー")
        .width(Size::fill())
        .horizontal()
        .cross_align(Alignment::Center)
        .spacing(16.)
        .padding(8.)
        .background((60, 60, 60))
        .color((255, 255, 255))
        .child(
            Button::new()
                .on_press(move |_| {
                    send(store, dispatcher, save_dialog, ModelEvent::SavePressed);
                })
                .child("保存"),
        )
        .child(label().text(format!("{}px × {}px", size.width(), size.height())));
    if let Some(scale) = model.scale() {
        toolbar = toolbar.child(label().text(format!("{}%", (scale * 100.).round())));
    }
    if model.has_save_failed() {
        toolbar = toolbar.child(label().color(SAVE_FAILED_COLOR).text(SAVE_FAILED));
    }
    toolbar
}
