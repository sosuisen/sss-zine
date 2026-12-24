use color_picker::{TextField, is_field_key, pointed_button};
use freya::{i18n::t, prelude::*};
use sss_zine_core::Event as ModelEvent;
use sss_zine_dispatcher::{Dispatcher, Store};
use sss_zine_document::{
    RgbColor, SHEET_SIZE_PRESETS, SheetSize, SheetSizePreset, SheetSizePresetKind,
};

use crate::{
    FileDialogs, backdrop,
    background::background_picker,
    color_code::{
        color_code_field, color_code_name, invalid_color_code_text, parse_code, use_apply_on_blur,
    },
    dialog_frame, dismiss_button,
    dropdown::{Release, use_dropdown},
    fields::text_field,
    is_dialog_escape,
    language::without_isolation,
    message, overlay,
    rgb::{color_of, rgb_of},
    send,
    theme::colors,
};

const PRESET_MENU_WIDTH: f32 = 240.;
const PRESET_ROW_HEIGHT: f32 = 32.;

#[derive(PartialEq)]
pub(crate) struct SheetSizeDialog {
    pub(crate) store: State<Store>,
    pub(crate) dispatcher: State<Dispatcher>,
    pub(crate) dialogs: State<FileDialogs>,
    pub(crate) shown: State<bool>,
    pub(crate) sheets: State<u64>,
}

impl Component for SheetSizeDialog {
    fn render(&self) -> impl IntoElement {
        let store = self.store;
        let dispatcher = self.dispatcher;
        let dialogs = self.dialogs;
        let mut shown = self.shown;
        let mut sheets = self.sheets;
        let model = store.peek();
        let first = model.model().last_sheet_size();
        let last_background = color_of(model.model().last_background());
        drop(model);
        let width = use_state(move || first.width().to_string());
        let height = use_state(move || first.height().to_string());
        let mut background = use_state(move || last_background);
        let mut code = use_state(move || rgb_of(last_background).to_hex());
        let parsed_code = RgbColor::parse(&code.read());
        let apply_code = move || {
            let (mut code, mut background) = (code, background);
            if let Ok(color) = parse_code(code) {
                code.set(color.to_hex());
                background.set(color_of(color));
            }
        };
        let apply_typed = move |color| {
            let mut background = background;
            background.set(color_of(color));
        };
        let code_focus = use_a11y();
        use_apply_on_blur([code_focus], apply_code);
        let width_focus = use_a11y();
        let height_focus = use_a11y();
        let was_confirming = store.read().model().confirming_leave().is_some();

        let size = SheetSize::parse(&width.read(), &height.read());

        let on_confirm = move |_| {
            let Ok(size) = SheetSize::parse(&width.read(), &height.read()) else {
                return;
            };
            if parse_code(code).is_err() {
                return;
            }
            if !*shown.peek() {
                return;
            }
            shown.set(false);
            *sheets.write() += 1;
            apply_code();
            create_sheet(store, dispatcher, dialogs, size, *background.read());
        };

        let is_asking = store.read().model().confirming_leave().is_some();
        let code_name = color_code_name();
        let pick = move |color| {
            background.set(color);
            code.set(rgb_of(color).to_hex());
        };
        let mut dialog = dialog_frame()
            .child(label().font_size(20.).text(t!("sheet-size")))
            .child(preset_menu(size.ok(), (width, height), |_| {}))
            .children(
                [
                    (Side::Width, width, width_focus),
                    (Side::Height, height, height_focus),
                ]
                .map(|(side, value, focus)| {
                    side_field(side, value, |input| input.a11y_id(focus)).into_element()
                }),
            )
            .child(background_row(
                *background.read(),
                is_asking,
                (pick, || {}),
                color_code_field(code_name, code, code_focus, shown, apply_typed, apply_code),
            ));
        if parsed_code.is_err() {
            dialog = dialog.child(message(invalid_color_code_text()));
        }
        if size.is_err() {
            dialog = dialog.child(message(invalid_size_text()));
        }
        let dialog = dialog
            .child(
                pointed_button()
                    .filled()
                    .enabled(size.is_ok() && parsed_code.is_ok())
                    .on_press(on_confirm)
                    .child(t!("create")),
            )
            .child(
                dismiss_button()
                    .on_press(move |_| shown.set(false))
                    .child(t!("cancel")),
            );
        let frame = if store.read().model().sheet().is_some() {
            overlay(dialog)
        } else {
            backdrop(dialog)
        };
        frame.on_global_key_down(move |event: Event<KeyboardEventData>| {
            let fields = [code_focus, width_focus, height_focus];
            if is_dialog_escape(&event, store, was_confirming, &fields) && *shown.peek() {
                shown.set(false);
            }
        })
    }
}

fn create_sheet(
    store: State<Store>,
    dispatcher: State<Dispatcher>,
    dialogs: State<FileDialogs>,
    size: SheetSize,
    background: Color,
) {
    let background = rgb_of(background);
    let event = if store.peek().model().sheet().is_some() {
        ModelEvent::NewSheetSizeChosen { size, background }
    } else {
        ModelEvent::SheetSizeChosen { size, background }
    };
    send(store, dispatcher, dialogs, event);
}

pub(crate) fn background_row(
    value: Color,
    is_asking: bool,
    (on_change, on_settle): (impl FnMut(Color) + 'static, impl Fn() + 'static),
    code: Rect,
) -> Rect {
    rect()
        .horizontal()
        .cross_align(Alignment::Center)
        .spacing(8.)
        .child(label().text(t!("background-color")))
        .child(background_picker(value, is_asking, on_change, on_settle))
        .child(code)
}

pub(crate) fn invalid_size_text() -> String {
    without_isolation(t!("invalid-size", max: SheetSize::MAX_SIDE.to_string()))
}

pub(crate) fn preset_menu(
    size: Option<SheetSize>,
    (width, height): (State<String>, State<String>),
    on_choose: impl Fn(SheetSize) + Clone + 'static,
) -> impl IntoElement {
    let button = use_a11y();
    let selected = size.and_then(SheetSizePreset::matching);
    let dropdown = use_dropdown(button, SHEET_SIZE_PRESETS.len(), Release::KeepFocus, false)
        .chosen(selected.and_then(|selected| {
            SHEET_SIZE_PRESETS
                .iter()
                .position(|preset| preset == selected)
        }));
    let selected_text = selected.map_or_else(|| t!("no-preset"), preset_text);
    let rows = SHEET_SIZE_PRESETS
        .iter()
        .enumerate()
        .map(|(index, preset)| {
            let on_choose = on_choose.clone();
            let text = preset_text(preset);
            let row = rect()
                .width(Size::fill())
                .height(Size::px(PRESET_ROW_HEIGHT))
                .padding((0., 10.))
                .main_align(Alignment::Center)
                .child(label().max_lines(1).text(text.clone()));
            dropdown
                .row(index, (row, text), move || {
                    let (mut width, mut height) = (width, height);
                    width.set(preset.size().width().to_string());
                    height.set(preset.size().height().to_string());
                    on_choose(preset.size());
                })
                .into_element()
        });
    let colors = colors();
    let shown = dropdown.button(
        rect()
            .a11y_alt(selected_text.clone())
            .width(Size::px(PRESET_MENU_WIDTH))
            .padding((8., 10.))
            .corner_radius(4.)
            .background(colors.surface_tertiary)
            .child(label().max_lines(1).text(selected_text)),
        true,
        Some(
            Border::new()
                .fill(colors.border)
                .width(1.)
                .alignment(BorderAlignment::Inner),
        ),
    );
    rect().child(shown).maybe(dropdown.is_open(), |el| {
        el.child(
            rect().width(Size::px(0.)).height(Size::px(0.)).child(
                dropdown
                    .list(rect().width(Size::px(PRESET_MENU_WIDTH)))
                    .children(rows),
            ),
        )
    })
}

fn preset_text(preset: &SheetSizePreset) -> String {
    let size = preset.size();
    format!(
        "{} - {}x{}",
        preset_name(preset.kind()),
        size.width(),
        size.height()
    )
}

fn preset_name(kind: SheetSizePresetKind) -> String {
    match kind {
        SheetSizePresetKind::A4 => t!("preset-a4"),
        SheetSizePresetKind::Postcard => t!("preset-postcard"),
        SheetSizePresetKind::ThreeToFour => t!("preset-three-to-four"),
        SheetSizePresetKind::Square => t!("preset-square"),
    }
}

fn side_input(mut value: State<String>, dress: impl FnOnce(Input) -> Input) -> TextField {
    let on_validate = |validator: InputValidator| {
        let is_digits = SheetSize::side_input(&validator.text()).is_some();
        validator.set_valid(is_digits);
    };
    let setter = WritableSetter::new(value, move |text: String| {
        let digits = SheetSize::side_input(&text)
            .expect("contract: the field refuses text that is not digits");
        value.set(digits);
    });

    text_field(setter, |input| {
        dress(input)
            .on_pre_key_down(is_field_key)
            .on_validate(on_validate)
            .width(Size::px(120.))
    })
}

/// A side of the sheet, with the field of its length.
#[derive(Clone, Copy)]
pub(crate) enum Side {
    Width,
    Height,
}

impl Side {
    fn key(self) -> &'static str {
        match self {
            Self::Width => "width",
            Self::Height => "height",
        }
    }

    fn name(self) -> String {
        match self {
            Self::Width => t!("width"),
            Self::Height => t!("height"),
        }
    }
}

pub(crate) fn side_field(
    side: Side,
    value: State<String>,
    dress: impl FnOnce(Input) -> Input,
) -> impl IntoElement {
    let name = side.name();
    rect()
        .key(side.key())
        .horizontal()
        .cross_align(Alignment::Center)
        .spacing(8.)
        .child(label().text(name))
        .child(side_input(value, dress))
        .child(label().text("px"))
}
