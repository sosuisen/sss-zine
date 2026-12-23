use color_picker::{HoverLook, Hoverable};
use freya::{i18n::t, prelude::*};
use sss_zine_dispatcher::Store;

use crate::{Browser, dialog_frame, is_dialog_escape, overlay, theme::colors};

const APP_URL: &str = "https://github.com/sosuisen/sss-zine/";
const COPYRIGHT: &str = "(c) Hidekazu Kubota";
const ICON_PNG: &[u8] = include_bytes!("../../../images/icon.png");
const ICON_SIZE: f32 = 48.;
const DIALOG_WIDTH: f32 = 420.;
const LINK_COLOR: (u8, u8, u8) = (0, 102, 204);

#[derive(PartialEq)]
pub(crate) struct AboutDialog {
    pub(crate) store: State<Store>,
    pub(crate) shown: State<bool>,
}

impl Component for AboutDialog {
    fn render(&self) -> impl IntoElement {
        let store = self.store;
        let mut shown = self.shown;
        let browser = use_hook(Browser::provided);
        let was_confirming = store.read().model().confirming_leave().is_some();
        overlay(
            dialog_frame()
                .width(Size::px(DIALOG_WIDTH))
                .a11y_role(AccessibilityRole::Dialog)
                .a11y_alt(t!("menu-about"))
                .child(
                    rect()
                        .horizontal()
                        .spacing(16.)
                        .cross_align(Alignment::Center)
                        .child(
                            ImageViewer::new(("app-icon", ICON_PNG))
                                .width(Size::px(ICON_SIZE))
                                .height(Size::px(ICON_SIZE)),
                        )
                        .child(
                            rect()
                                .spacing(6.)
                                .child(
                                    label().font_size(16.).text(format!(
                                        "sss-zine ver.{}",
                                        env!("CARGO_PKG_VERSION")
                                    )),
                                )
                                .child(link(APP_URL, browser))
                                .child(label().text(COPYRIGHT)),
                        ),
                )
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

fn link(url: &'static str, browser: Browser) -> Hoverable {
    Hoverable::new(
        rect()
            .color(LINK_COLOR)
            .cursor(CursorIcon::Pointer)
            .on_press(move |_| browser.open(url))
            .child(label().text(url).text_decoration(TextDecoration::Underline)),
    )
    .look(HoverLook::Text(colors().text_highlight))
}
