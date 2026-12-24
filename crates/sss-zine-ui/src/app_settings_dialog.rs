use color_picker::pointed_button;
use freya::{i18n::t, prelude::*};
use sss_zine_core::{Event as ModelEvent, Language};
use sss_zine_dispatcher::{Dispatcher, Store};

use crate::{
    FileDialogs, check_box::start_screen_check_box, dialog_frame, dismiss_button,
    format_dialog::choice, is_dialog_escape, message, overlay, send,
};

const DIALOG_WIDTH: f32 = 480.;
const SECTION_GAP: f32 = 20.;
const HEADING_GAP: f32 = 6.;
const CONTENT_GAP: f32 = 8.;
const INDENT: f32 = 16.;

type States = (State<Store>, State<Dispatcher>, State<FileDialogs>);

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
        let (was_confirming, folder_failed, language) = {
            let store_ref = store.read();
            let model = store_ref.model();
            (
                model.confirming_leave().is_some(),
                model.has_drawing_functions_folder_failed(),
                model.language(),
            )
        };
        let english_focus = use_a11y();
        let japanese_focus = use_a11y();
        let start_screen_focus = use_a11y();
        let states = (store, dispatcher, dialogs);
        let title = t!("app-settings-title");

        overlay(
            dialog_frame()
                .width(Size::px(DIALOG_WIDTH))
                .spacing(SECTION_GAP)
                .a11y_role(AccessibilityRole::Dialog)
                .a11y_alt(title.clone())
                .child(label().font_size(20.).text(title))
                .child(
                    rect()
                        .width(Size::fill())
                        .spacing(SECTION_GAP)
                        .child(language_section(
                            language,
                            (english_focus, japanese_focus),
                            states,
                        ))
                        .child(drawing_functions_section(folder_failed, states))
                        .child(section(
                            t!("startup-section"),
                            rect().child(start_screen_check_box(
                                t!("start-screen-at-startup"),
                                start_screen_focus,
                                states,
                            )),
                        )),
                )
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

fn language_section(
    language: Language,
    (english_focus, japanese_focus): (AccessibilityId, AccessibilityId),
    (store, dispatcher, dialogs): States,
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
    let choices = rect()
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
        ));
    section(
        t!("language-section"),
        rect()
            .horizontal()
            .cross_align(Alignment::Center)
            .child(t!("language-note"))
            .child(choices),
    )
}

fn drawing_functions_section(folder_failed: bool, (store, dispatcher, dialogs): States) -> Rect {
    let open_folder = pointed_button()
        .on_press(move |_| {
            send(
                store,
                dispatcher,
                dialogs,
                ModelEvent::DrawingFunctionsFolderPressed,
            );
        })
        .child(t!("drawing-functions-folder"));
    section(
        t!("drawing-functions-section"),
        rect()
            .child(t!("drawing-functions-note"))
            .child(open_folder)
            .maybe_child(folder_failed.then(|| message(t!("folder-failed")))),
    )
}

fn section(heading: String, content: Rect) -> Rect {
    rect()
        .width(Size::fill())
        .spacing(HEADING_GAP)
        .child(label().font_weight(FontWeight::BOLD).text(heading))
        .child(
            content
                .width(Size::fill())
                .padding((0., 0., 0., INDENT))
                .spacing(CONTENT_GAP),
        )
}
