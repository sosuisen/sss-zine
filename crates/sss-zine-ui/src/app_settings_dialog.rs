use freya::{i18n::t, prelude::*};
use sss_zine_core::{Event as ModelEvent, Language};
use sss_zine_dispatcher::{Dispatcher, Store};

use crate::{
    FileDialogs, dialog_frame, dismiss_button,
    format_dialog::{SELECTED_COLOR, choice},
    icon_button::{Icon, icon},
    is_dialog_escape, overlay, send,
};

const BOX_SIZE: f32 = 18.;
const MARK_SIZE: f32 = 14.;

#[derive(PartialEq)]
pub(crate) struct AppSettingsDialog {
    pub(crate) store: State<Store>,
    pub(crate) dispatcher: State<Dispatcher>,
    pub(crate) dialogs: State<FileDialogs>,
    pub(crate) shown: State<bool>,
}

impl Component for AppSettingsDialog {
    fn render(&self) -> impl IntoElement {
        let store = self.store;
        let dispatcher = self.dispatcher;
        let dialogs = self.dialogs;
        let mut shown = self.shown;
        let (keeps_ratio, was_confirming, folder_failed, language) = {
            let store_ref = store.read();
            let model = store_ref.model();
            (
                model.shift_keeps_ratio(),
                model.confirming_leave().is_some(),
                model.has_drawing_functions_folder_failed(),
                model.language(),
            )
        };
        let focus = use_a11y();
        let english_focus = use_a11y();
        let japanese_focus = use_a11y();
        let note = if keeps_ratio {
            t!("keeps-with-shift")
        } else {
            t!("keeps-without-shift")
        };
        let title = t!("app-settings-title");

        overlay(
            dialog_frame()
                .a11y_role(AccessibilityRole::Dialog)
                .a11y_alt(title.clone())
                .child(label().font_size(20.).text(title))
                .child(setting(
                    check_box(t!("shift-keeps-ratio"), focus, keeps_ratio, move || {
                        send(
                            store,
                            dispatcher,
                            dialogs,
                            ModelEvent::ShiftKeepsRatioChosen(!keeps_ratio),
                        );
                    }),
                    note,
                ))
                .child(setting(
                    Button::new()
                        .on_press(move |_| {
                            send(
                                store,
                                dispatcher,
                                dialogs,
                                ModelEvent::DrawingFunctionsFolderPressed,
                            );
                        })
                        .child(t!("drawing-functions-folder")),
                    t!("restart-note"),
                ))
                .child(language_setting(
                    language,
                    (english_focus, japanese_focus),
                    (store, dispatcher, dialogs),
                ))
                .maybe_child(folder_failed.then(|| {
                    label()
                        .text_align(TextAlign::Center)
                        .color((200, 0, 0))
                        .text(t!("folder-failed"))
                }))
                .child(
                    dismiss_button()
                        .on_press(move |_| shown.set_if_modified(false))
                        .child(t!("close")),
                ),
        )
        .on_global_key_down(move |event: Event<KeyboardEventData>| {
            if is_dialog_escape(&event, store, was_confirming, &[]) {
                shown.set_if_modified(false);
            }
        })
    }
}

fn language_setting(
    language: Language,
    (english_focus, japanese_focus): (AccessibilityId, AccessibilityId),
    (store, dispatcher, dialogs): (State<Store>, State<Dispatcher>, State<FileDialogs>),
) -> Rect {
    let language_choice = move |name: String, choice_language: Language, focus| {
        choice(
            name,
            (AccessibilityRole::RadioButton, focus),
            Some(language == choice_language),
            move || {
                send(
                    store,
                    dispatcher,
                    dialogs,
                    ModelEvent::LanguageChosen(choice_language),
                );
            },
        )
    };
    setting(
        rect()
            .horizontal()
            .spacing(6.)
            .child(language_choice(
                t!("language-english"),
                Language::English,
                english_focus,
            ))
            .child(language_choice(
                t!("language-japanese"),
                Language::Japanese,
                japanese_focus,
            )),
        t!("language-note"),
    )
}

fn check_box(
    name: String,
    focus: AccessibilityId,
    is_on: bool,
    on_press: impl Fn() + 'static,
) -> Rect {
    let mark_box = rect()
        .width(Size::px(BOX_SIZE))
        .height(Size::px(BOX_SIZE))
        .corner_radius(3.)
        .center()
        .background(if is_on {
            SELECTED_COLOR
        } else {
            (255, 255, 255)
        })
        .border(
            Border::new()
                .fill(if is_on {
                    SELECTED_COLOR
                } else {
                    (120, 120, 120)
                })
                .width(1.)
                .alignment(BorderAlignment::Inner),
        )
        .maybe_child(is_on.then(|| icon(Icon::Check, MARK_SIZE).color((255, 255, 255))));
    rect()
        .a11y_id(focus)
        .a11y_role(AccessibilityRole::CheckBox)
        .a11y_alt(name.clone())
        .a11y_focusable(true)
        .a11y_builder(move |node| node.set_toggled(is_on.into()))
        .horizontal()
        .cross_align(Alignment::Center)
        .spacing(8.)
        .padding((4., 6.))
        .corner_radius(4.)
        .border(
            Border::new()
                .fill(if focus.is_focused() {
                    SELECTED_COLOR
                } else {
                    (255, 255, 255)
                })
                .width(1.)
                .alignment(BorderAlignment::Inner),
        )
        .on_press(move |_| {
            focus.request_focus();
            on_press();
        })
        .child(mark_box)
        .child(label().text(name))
}

fn setting(control: impl IntoElement, note: String) -> Rect {
    rect()
        .width(Size::fill())
        .spacing(6.)
        .cross_align(Alignment::Center)
        .child(control)
        .child(
            label()
                .width(Size::fill())
                .text_align(TextAlign::Center)
                .text(note),
        )
}
