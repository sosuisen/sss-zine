//! The screen of sss-zine.
//!
//! This crate turns what the artist does into events for the model (`sss-zine-core`) and
//! draws the state of the model.
//! Every event goes to the model through the dispatcher (`sss-zine-dispatcher`).

mod about_dialog;
mod app_exit;
mod app_settings_dialog;
mod background;
mod background_image_dialog;
mod blend_menu;
mod browser;
mod caret_moves;
mod check_box;
mod clock;
mod color_code;
mod color_swatch;
mod confirm_leave_dialog;
mod drawing_menu;
mod drawing_options;
mod edited_text;
mod eyedropper;
mod file_dialogs;
mod file_menu;
mod floating_dialog;
mod font_families;
mod font_family_menu;
mod font_size_field;
mod format_dialog;
mod icon_button;
mod language;
mod look_field;
mod menu_bar;
mod menu_texts;
mod missing_fonts_dialog;
mod object_look;
mod object_options;
mod object_panel;
mod objects;
mod os_dialog;
mod rgb;
mod sample_width;
mod scroll_bars;
mod shadow_fields;
mod sheet_png;
mod sheet_settings;
mod sheet_size_dialog;
mod sheet_view;
mod size_field;
mod spacing_fields;
mod startup_dialog;
mod text_color_field;
mod text_editor;
mod text_target;
mod toolbar;
mod window_frame;

use color_picker::{ColorHistory, is_save_key};
use freya::{i18n::t, prelude::*};
use std::{
    cell::{Cell, RefCell},
    hash::{BuildHasher, Hasher, RandomState},
    path::PathBuf,
    rc::{Rc, Weak},
};

use sss_zine_core::{DrawingSelectedEvent, Event as ModelEvent, Leave, OpenFailure, ScreenEffect};
use sss_zine_dispatcher::{Dispatcher, Store};

use about_dialog::AboutDialog;
pub use app_exit::AppExit;
use app_settings_dialog::AppSettingsDialog;
pub use browser::Browser;
pub use clock::Clock;
use drawing_options::DrawingOptionsPlace;
use eyedropper::Eyedropper;
#[cfg(feature = "testing")]
pub use eyedropper::sheet_reads;
use file_dialogs::Answer;
pub use file_dialogs::FileDialogs;
pub use font_families::FontFamilies;
use format_dialog::FormatPlace;
use icon_button::{Icon, IconButton};
pub use menu_bar::{MenuBar, MenuCommand};
use menu_bar::{Screen, use_menu_bar};
pub use menu_texts::{MenuTexts, menu_texts};
#[cfg(feature = "testing")]
pub use object_look::{ShownText, shown_text_of};
use object_options::ObjectOptions;
pub use objects::shown_handles;
use sheet_png::{draw_sheet_png, draw_thumbnail};
use sheet_size_dialog::SheetSizeDialog;
use sheet_view::SheetView;
#[cfg(feature = "testing")]
pub use sss_zine_render::{bitmap_draws, direct_paints, svg_reads};
use startup_dialog::StartupDialog;
pub use window_frame::WindowFrame;

/// The smallest size of the window, in logical pixels: the width, then the height.
///
/// Every button of the toolbar fits in a window of this size.
pub const MIN_WINDOW_SIZE: (f32, f32) = (800., 600.);

/// Returns the root of the screen.
///
/// Shows the start-up dialog until the sheet is made or opened, and the sheet after that.
/// The sheet has the file menu at the top of the window, unless the OS has the menu bar.
/// The start-up dialog leads to the sheet size dialog when the artist makes a new sheet.
/// `store` keeps the model that the screen starts from. The screen only reads the model.
/// Every event of the screen goes to the model through `dispatcher`.
/// `dialogs` ask the artist where to save the sheet, and which save file to open.
/// `families` are the font families that the artist can choose for a text object.
/// `clock` tells the time to the parts of the screen that wait.
/// `exit` ends the app.
/// With `menu_bar`, the menu bar of the OS takes the place of the file menu of the window.
pub fn root(
    store: Store,
    dispatcher: Dispatcher,
    dialogs: FileDialogs,
    families: FontFamilies,
    clock: Clock,
    exit: AppExit,
    menu_bar: Option<MenuBar>,
) -> impl IntoElement {
    let mut theme = use_init_theme(app_theme);
    use_side_effect(move || theme.set(app_theme()));
    let close_guard = exit.clone();
    let exit = use_state(move || exit);
    let dispatcher = use_state(move || dispatcher);
    let store = use_state(move || store);
    language::use_language(store, menu_bar.clone());
    let dialogs = use_state(move || dialogs);
    let families = use_state(move || families);
    let clock = use_state(move || clock);
    let creating = use_state(|| false);
    let sheets = use_state(|| 0_u64);
    let is_settings = use_state(|| false);
    let is_app_settings = use_state(|| false);
    let is_about = use_state(|| false);
    let asking_path = use_state(|| false);
    let format = FormatPlace::new();
    let drawing_place = DrawingOptionsPlace::new();
    let options = ObjectOptions::new();
    let eyedropper = Eyedropper::new();
    use_provide_context(|| Shell {
        creating,
        exit,
        asking_path,
        app_settings: is_app_settings,
        about: is_about,
    });
    provide_color_history(store, dispatcher);
    OpenMenus::provide();
    window_frame::use_kept_window_size(store, dispatcher);
    use_hook(|| close_guard.guard_close(move || close_requested(store, dispatcher)));
    let screen = Screen {
        store,
        dispatcher,
        dialogs,
        creating,
        is_settings,
        is_app_settings,
        is_about,
        asking_path,
    };
    use_menu_bar(menu_bar.as_ref(), screen);
    let size_dialog = (*creating.read()).then_some(SheetSizeDialog {
        store,
        dispatcher,
        dialogs,
        shown: creating,
        sheets,
    });

    let app_settings_dialog = (*is_app_settings.read()).then_some(AppSettingsDialog {
        store,
        dispatcher,
        dialogs,
        shown: is_app_settings,
    });

    let has_sheet = store.read().model().sheet().is_some();
    let has_menu_bar = menu_bar.is_some();
    let root = rect()
        .expanded()
        .on_global_key_down(move |event: Event<KeyboardEventData>| {
            if !has_menu_bar && is_save_key(&event) {
                screen.press(MenuCommand::Save);
            }
        })
        .child(ContextMenuViewer::new())
        .maybe_child(app_settings_dialog)
        .maybe_child((*is_about.read()).then_some(AboutDialog {
            store,
            shown: is_about,
        }));
    if has_sheet {
        root.child(SheetView {
            store,
            dispatcher,
            dialogs,
            families,
            clock,
            format,
            drawing_place,
            options,
            has_file_menu: menu_bar.is_none(),
            is_settings,
            is_app_settings,
            is_about,
            eyedropper,
            new_sheet: NewSheet {
                creating,
                sheets,
                sheet: *sheets.read(),
                store,
                dispatcher,
                dialogs,
            },
        })
        .maybe_child(size_dialog)
    } else if let Some(size_dialog) = size_dialog {
        root.child(size_dialog)
    } else {
        root.child(StartupDialog {
            store,
            dispatcher,
            dialogs,
            creating,
        })
    }
}

#[derive(Clone, Copy, PartialEq)]
struct NewSheet {
    creating: State<bool>,
    sheets: State<u64>,
    sheet: u64,
    store: State<Store>,
    dispatcher: State<Dispatcher>,
    dialogs: State<FileDialogs>,
}

impl NewSheet {
    fn open(self) {
        if *self.sheets.peek() == self.sheet {
            send(
                self.store,
                self.dispatcher,
                self.dialogs,
                ModelEvent::LeaveRequested(Leave::New),
            );
        }
    }
}

#[derive(Clone, Copy)]
struct Shell {
    creating: State<bool>,
    exit: State<AppExit>,
    asking_path: State<bool>,
    app_settings: State<bool>,
    about: State<bool>,
}

fn app_theme() -> Theme {
    let mut theme = light_theme();
    let compact = theme
        .get::<InputLayoutThemePreference>("compact_input_layout")
        .cloned()
        .expect("the light theme has a compact input layout");
    theme.set("input_layout", compact);
    let square = Preference::Specific(CornerRadius::new_all(0.));
    let container = theme
        .get::<MenuContainerThemePreference>("menu_container")
        .cloned()
        .expect("the light theme has a menu container");
    theme.set(
        "menu_container",
        MenuContainerThemePreference {
            corner_radius: square.clone(),
            ..container
        },
    );
    let item = theme
        .get::<MenuItemThemePreference>("menu_item")
        .cloned()
        .expect("the light theme has a menu item");
    theme.set(
        "menu_item",
        MenuItemThemePreference {
            corner_radius: square,
            ..item
        },
    );
    theme
}

fn close_requested(mut store: State<Store>, dispatcher: State<Dispatcher>) -> CloseDecision {
    if !store.peek().model().has_unsaved_changes() {
        return CloseDecision::Close;
    }
    let effects = dispatcher
        .peek()
        .dispatch(&mut store.write(), ModelEvent::LeaveRequested(Leave::Quit));
    debug_assert!(effects.is_empty());
    CloseDecision::KeepOpen
}

// The panel has a place for each color of the history that the model keeps.
const _: () = assert!(color_picker::HISTORY_LIMIT == sss_zine_core::COLOR_HISTORY_LIMIT);

fn provide_color_history(store: State<Store>, dispatcher: State<Dispatcher>) {
    use_hook(|| {
        ColorHistory::new(
            move || {
                let model = store.read();
                model
                    .model()
                    .color_history()
                    .iter()
                    .map(|&color| rgb::color_of(color))
                    .collect()
            },
            move |color| {
                let mut store = store;
                let used = ModelEvent::ColorUsed(rgb::rgb_of(color));
                let effects = dispatcher.peek().dispatch(&mut store.write(), used);
                debug_assert!(effects.is_empty());
            },
        )
    })
    .provide();
}

fn press_menu_item(
    store: State<Store>,
    dispatcher: State<Dispatcher>,
    dialogs: State<FileDialogs>,
    command: MenuCommand,
) {
    let event = match command {
        MenuCommand::New => ModelEvent::LeaveRequested(Leave::New),
        MenuCommand::Open => ModelEvent::LeaveRequested(Leave::Open),
        MenuCommand::Save => return press_save(store, dispatcher, dialogs),
        MenuCommand::SaveAs => ModelEvent::SaveAsPressed,
        MenuCommand::AppSettings => return consume_context::<Shell>().app_settings.set(true),
        MenuCommand::About => return consume_context::<Shell>().about.set(true),
        MenuCommand::Quit => ModelEvent::LeaveRequested(Leave::Quit),
    };
    send(store, dispatcher, dialogs, event);
}

fn press_save(store: State<Store>, dispatcher: State<Dispatcher>, dialogs: State<FileDialogs>) {
    if store.peek().model().has_unsaved_changes() {
        send(store, dispatcher, dialogs, ModelEvent::SavePressed);
    }
}

fn send(
    store: State<Store>,
    dispatcher: State<Dispatcher>,
    dialogs: State<FileDialogs>,
    event: ModelEvent,
) {
    dispatch_event(consume_context(), store, dispatcher, dialogs, event);
}

fn dispatch_event(
    shell: Shell,
    mut store: State<Store>,
    dispatcher: State<Dispatcher>,
    dialogs: State<FileDialogs>,
    event: ModelEvent,
) {
    let effects = dispatcher.peek().dispatch(&mut store.write(), event);
    run_screen_effects(shell, store, dispatcher, dialogs, effects);
}

fn send_to_drawing(
    mut store: State<Store>,
    dispatcher: State<Dispatcher>,
    dialogs: State<FileDialogs>,
    event: DrawingSelectedEvent,
) {
    let effects = dispatcher
        .peek()
        .dispatch_to_drawing(&mut store.write(), event);
    run_screen_effects(consume_context(), store, dispatcher, dialogs, effects);
}

fn run_screen_effects(
    mut shell: Shell,
    store: State<Store>,
    dispatcher: State<Dispatcher>,
    dialogs: State<FileDialogs>,
    effects: Vec<ScreenEffect>,
) {
    for effect in effects {
        match effect {
            ScreenEffect::AskSavePath { default_name } => send_answer(
                shell,
                store,
                dispatcher,
                dialogs,
                dialogs
                    .peek()
                    .ask_save_path(default_name.unwrap_or_else(|| t!("untitled-save"))),
                ModelEvent::SavePathChosen,
                ModelEvent::SaveCancelled,
            ),
            ScreenEffect::AskOpenPath => send_answer(
                shell,
                store,
                dispatcher,
                dialogs,
                dialogs.peek().ask_open_path(),
                ModelEvent::OpenPathChosen,
                ModelEvent::OpenCancelled,
            ),
            ScreenEffect::AskBackgroundImagePath => send_answer(
                shell,
                store,
                dispatcher,
                dialogs,
                dialogs.peek().ask_background_image_path(),
                ModelEvent::BackgroundImagePathChosen,
                ModelEvent::BackgroundImageCancelled,
            ),
            ScreenEffect::AskNewSheetSize => shell.creating.set(true),
            ScreenEffect::Exit => shell.exit.peek().exit(),
            ScreenEffect::AskExportPath => send_answer(
                shell,
                store,
                dispatcher,
                dialogs,
                dialogs.peek().ask_export_path(t!("untitled-export")),
                ModelEvent::ExportPathChosen,
                ModelEvent::ExportCancelled,
            ),
            ScreenEffect::DrawThumbnail { sheet, path } => {
                let png = draw_thumbnail(&sheet);
                dispatch_event(
                    shell,
                    store,
                    dispatcher,
                    dialogs,
                    ModelEvent::ThumbnailDrawn { path, png },
                );
            }
            ScreenEffect::DrawSheetPng { sheet, path } => {
                let bytes = draw_sheet_png(&sheet);
                dispatch_event(
                    shell,
                    store,
                    dispatcher,
                    dialogs,
                    ModelEvent::SheetPngDrawn { path, bytes },
                );
            }
        }
    }
}

fn send_answer(
    mut shell: Shell,
    store: State<Store>,
    dispatcher: State<Dispatcher>,
    dialogs: State<FileDialogs>,
    answer: Answer,
    chosen: fn(PathBuf) -> ModelEvent,
    cancelled: ModelEvent,
) {
    shell.asking_path.set(true);
    spawn_in_window(async move {
        let event = answer.await.map_or(cancelled, chosen);
        shell.asking_path.set(false);
        dispatch_event(shell, store, dispatcher, dialogs, event);
    });
}

fn open_failure_text(failure: OpenFailure) -> String {
    match failure {
        OpenFailure::NewerVersion => t!("open-failed-newer-version"),
        OpenFailure::Unreadable => t!("open-failed"),
    }
}

fn open_button(
    store: State<Store>,
    dispatcher: State<Dispatcher>,
    dialogs: State<FileDialogs>,
) -> IconButton {
    IconButton::new(Icon::Open, t!("open"), move |_| {
        send(
            store,
            dispatcher,
            dialogs,
            ModelEvent::LeaveRequested(Leave::Open),
        );
    })
}

const DIALOG_WIDTH: f32 = 360.;
pub(crate) const CONTROL_BORDER_COLOR: (u8, u8, u8) = (128, 128, 128);

fn dialog_frame() -> Rect {
    rect()
        .width(Size::px(DIALOG_WIDTH))
        .padding(24.)
        .spacing(12.)
        .cross_align(Alignment::Center)
        .corner_radius(8.)
        .background((255, 255, 255))
        .color((0, 0, 0))
}

fn dismiss_button() -> Button {
    Button::new()
        .outline()
        .theme_colors(ButtonColorsThemePartial::default().background(Color::TRANSPARENT))
}

fn backdrop(dialog: Rect) -> Rect {
    rect()
        .expanded()
        .center()
        .background((90, 90, 90))
        .child(dialog)
}

fn overlay(dialog: Rect) -> Rect {
    rect()
        .position(Position::new_global().top(0.).left(0.))
        .width(Size::window_percent(100.))
        .height(Size::window_percent(100.))
        .layer(Layer::Overlay)
        .center()
        .background((0, 0, 0, 0.4))
        .child(dialog)
}

fn top_overlay(dialog: Rect) -> Rect {
    overlay(dialog).layer(Layer::OverlayLevel(TOP_OVERLAY_LEVEL))
}

const TOP_OVERLAY_LEVEL: u8 = 4;

fn is_dialog_escape(
    event: &Event<KeyboardEventData>,
    store: State<Store>,
    was_confirming: bool,
    fields: &[AccessibilityId],
) -> bool {
    event.key == Key::Named(NamedKey::Escape)
        && !was_confirming
        && store.peek().model().confirming_leave().is_none()
        && !fields.iter().any(|field| field.is_focused())
}

fn message(text: impl Into<String>) -> Label {
    label()
        .color((200, 0, 0))
        .text_align(TextAlign::Center)
        .text(text.into())
}

type MenuFlags = Rc<RefCell<Vec<Weak<Cell<bool>>>>>;

#[derive(Clone, Copy, PartialEq)]
struct OpenMenus(State<MenuFlags>);

impl OpenMenus {
    fn provide() {
        let menus = use_state(Rc::default);
        use_provide_context(move || Self(menus));
    }

    fn is_any_open(self) -> bool {
        self.0
            .peek()
            .borrow()
            .iter()
            .filter_map(Weak::upgrade)
            .any(|is_open| is_open.get())
    }
}

fn use_open_menu(is_open: bool) {
    let OpenMenus(menus) = use_consume::<OpenMenus>();
    let shown = use_hook(|| {
        let shown = Rc::new(Cell::new(false));
        let menus = menus.peek();
        let mut menus = menus.borrow_mut();
        menus.retain(|menu| menu.upgrade().is_some());
        menus.push(Rc::downgrade(&shown));
        shown
    });
    shown.set(is_open);
}

#[derive(Clone, Default)]
struct PressedInside(Rc<Cell<bool>>);

impl PressedInside {
    fn mark(&self) {
        self.0.set(true);
    }

    fn take(&self) -> bool {
        self.0.replace(false)
    }
}

fn location_of(event: &Event<PointerEventData>) -> (f32, f32) {
    let location = event.global_location();
    (location.x as f32, location.y as f32)
}

pub(crate) fn random_number() -> u32 {
    let mut hasher = RandomState::new().build_hasher();
    hasher.write_u64(0);
    hasher.finish() as u32
}
