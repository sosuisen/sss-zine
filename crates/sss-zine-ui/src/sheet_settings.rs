use freya::{i18n::t, prelude::*};
use sss_zine_dispatcher::{Dispatcher, Store};

use crate::{
    FileDialogs,
    background::{background_image_failed_text, background_image_row, choose_background},
    color_code::{
        color_code_field, color_code_name, invalid_color_code_text, parse_code, use_apply_on_blur,
    },
    dialog_frame, dismiss_button,
    eyedropper::Eyedropper,
    is_dialog_escape, message, overlay,
    rgb::{color_of, rgb_of},
    send,
    sheet_size_dialog::{Side, background_row, invalid_size_text, preset_menu, side_field},
    step_end::StepEnd,
};
use sss_zine_core::Event as ModelEvent;
use sss_zine_document::{RgbColor, SheetSize};

#[derive(PartialEq)]
pub(crate) struct SheetSettingsDialog {
    pub(crate) store: State<Store>,
    pub(crate) dispatcher: State<Dispatcher>,
    pub(crate) dialogs: State<FileDialogs>,
    pub(crate) shown: State<bool>,
}

impl Component for SheetSettingsDialog {
    fn render(&self) -> impl IntoElement {
        let shown = self.shown;
        let (store, dispatcher, dialogs) = (self.store, self.dispatcher, self.dialogs);
        let model = self.store.peek();
        let sheet = model
            .model()
            .sheet()
            .expect("contract: the settings dialog is shown on the sheet screen");
        let size = sheet.size();
        let current_color = sheet.background();
        let current = color_of(current_color);
        drop(model);
        let (has_failed, is_asking) = {
            let store_ref = store.read();
            let model = store_ref.model();
            (
                model.has_background_image_failed(),
                model.is_asking_background_image(),
            )
        };
        let background = use_state(move || current);
        let code = use_state(move || current_color.to_hex());
        let mut width = use_state(move || size.width().to_string());
        let mut height = use_state(move || size.height().to_string());
        use_side_effect_with_deps(&size, move |size| {
            width.set(size.width().to_string());
            height.set(size.height().to_string());
        });
        let parsed = SheetSize::parse(&width.read(), &height.read());

        let send_size = move |size| {
            send(
                store,
                dispatcher,
                dialogs,
                ModelEvent::SheetSizeChanged(size),
            );
        };
        let apply_size = move || apply_sheet_size(store, dispatcher, dialogs, width, height);

        let parsed_code = RgbColor::parse(&code.read());
        let step_end = StepEnd::new(store, dispatcher);
        let code_focus = use_a11y();
        let (apply_typed, apply_code) =
            use_color_code((store, dispatcher, dialogs), code, code_focus, background);

        let was_confirming = store.read().model().confirming_leave().is_some();
        let was_picking = use_consume::<Eyedropper>().is_picking();
        let width_focus = use_a11y();
        let height_focus = use_a11y();
        use_apply_on_blur([width_focus, height_focus], apply_size);

        let code_name = color_code_name();
        let sides = [
            (Side::Width, width, width_focus),
            (Side::Height, height, height_focus),
        ];
        let pick = pick_background((store, dispatcher, dialogs), background, code);
        let mut dialog = dialog_frame()
            .child(label().font_size(20.).text(t!("sheet-settings")))
            .child(background_row(
                *background.read(),
                was_confirming,
                (pick, move || step_end.send()),
                color_code_field(code_name, code, code_focus, shown, apply_typed, apply_code),
            ));
        if parsed_code.is_err() {
            dialog = dialog.child(message(invalid_color_code_text()));
        }
        dialog = dialog
            .child(background_image_row(store, dispatcher, dialogs))
            .children(size_rows(parsed.ok(), sides, send_size, apply_size));
        if has_failed {
            dialog = dialog.child(message(background_image_failed_text()));
        }
        if parsed.is_err() {
            dialog = dialog.child(message(invalid_size_text()));
        }
        let close = move || {
            close_settings(store, shown, || {
                apply_code();
                apply_size();
            });
        };
        overlay(
            dialog.child(
                dismiss_button()
                    .enabled(!is_asking)
                    .on_press(move |_| close())
                    .child(t!("close")),
            ),
        )
        .maybe(was_picking, |el| {
            el.background(Color::TRANSPARENT)
                .cursor(CursorIcon::Crosshair)
        })
        .on_global_key_down(move |event: Event<KeyboardEventData>| {
            let fields = [code_focus, width_focus, height_focus];
            if !was_picking && is_dialog_escape(&event, store, was_confirming, &fields) {
                close();
            }
        })
    }
}

fn pick_background(
    (store, dispatcher, dialogs): (State<Store>, State<Dispatcher>, State<FileDialogs>),
    mut background: State<Color>,
    mut code: State<String>,
) -> impl FnMut(Color) + 'static {
    move |color| {
        background.set(color);
        code.set(rgb_of(color).to_hex());
        choose_background(store, dispatcher, dialogs, color);
    }
}

fn size_rows(
    size: Option<SheetSize>,
    [width, height]: [(Side, State<String>, AccessibilityId); 2],
    send_size: impl Fn(SheetSize) + Clone + 'static,
    apply: impl Fn() + Copy + 'static,
) -> [Element; 3] {
    [
        preset_menu(size, (width.1, height.1), send_size).into_element(),
        size_field(width, apply).into_element(),
        size_field(height, apply).into_element(),
    ]
}

fn size_field(
    (side, value, focus): (Side, State<String>, AccessibilityId),
    apply: impl Fn() + 'static,
) -> impl IntoElement {
    side_field(side, value, move |input| {
        input.a11y_id(focus).on_submit(move |_| apply())
    })
}

fn close_settings(store: State<Store>, mut shown: State<bool>, apply: impl FnOnce()) {
    let model = store.peek();
    let is_busy = model.model().is_asking_background_image()
        || model.model().pending_background_image().is_some();
    drop(model);
    if is_busy || !*shown.peek() {
        return;
    }
    apply();
    shown.set(false);
}

fn use_color_code(
    screen: (State<Store>, State<Dispatcher>, State<FileDialogs>),
    code: State<String>,
    focus: AccessibilityId,
    background: State<Color>,
) -> (impl Fn(RgbColor) + Copy, impl Fn() + Copy) {
    let (store, dispatcher, _) = screen;
    let step_end = StepEnd::new(store, dispatcher);
    let is_step_open = use_state(|| false);
    let apply_code = move || {
        apply_color_code(screen, code, background, is_step_open);
        end_an_open_step(is_step_open, step_end);
    };
    use_apply_on_blur([focus], apply_code);
    let apply_typed = move |chosen| apply_color(screen, background, is_step_open, chosen);
    (apply_typed, apply_code)
}

fn apply_color_code(
    screen: (State<Store>, State<Dispatcher>, State<FileDialogs>),
    mut code: State<String>,
    background: State<Color>,
    is_step_open: State<bool>,
) {
    if let Ok(chosen) = parse_code(code) {
        code.set(chosen.to_hex());
        apply_color(screen, background, is_step_open, chosen);
    }
}

fn end_an_open_step(mut is_step_open: State<bool>, step_end: StepEnd) {
    if *is_step_open.peek() {
        is_step_open.set(false);
        step_end.send();
    }
}

fn apply_color(
    (store, dispatcher, dialogs): (State<Store>, State<Dispatcher>, State<FileDialogs>),
    mut background: State<Color>,
    mut is_step_open: State<bool>,
    chosen: RgbColor,
) {
    let color = color_of(chosen);
    background.set(color);
    let is_changed = store
        .peek()
        .model()
        .sheet()
        .is_some_and(|sheet| sheet.background() != chosen);
    if is_changed {
        choose_background(store, dispatcher, dialogs, color);
        is_step_open.set(true);
    }
}

fn apply_sheet_size(
    store: State<Store>,
    dispatcher: State<Dispatcher>,
    dialogs: State<FileDialogs>,
    width: State<String>,
    height: State<String>,
) {
    let Ok(size) = SheetSize::parse(&width.read(), &height.read()) else {
        return;
    };
    let is_changed = store
        .peek()
        .model()
        .sheet()
        .is_some_and(|sheet| sheet.size() != size);
    if is_changed {
        send(
            store,
            dispatcher,
            dialogs,
            ModelEvent::SheetSizeChanged(size),
        );
    }
}
