//! The screen of sss-zine.
//!
//! This crate turns what the artist does into events for the model (`sss-zine-core`) and
//! draws the state of the model.
//! Every event goes to the model through the dispatcher (`sss-zine-dispatcher`).

mod about_dialog;
mod app_dialogs;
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
mod dropdown;
mod edit_items;
mod edit_steps;
mod edited_text;
mod empty_view;
mod export_menu;
mod eyedropper;
mod fields;
mod file_dialogs;
mod floating_dialog;
mod focus_trap;
mod font_families;
mod font_family_menu;
mod font_size_field;
mod format_dialog;
mod icon_button;
mod language;
mod look_field;
mod menu_bar;
mod menu_row;
mod menu_texts;
mod missing_fonts_dialog;
mod modal_dialogs;
mod object_look;
mod object_options;
mod object_panel;
mod objects;
mod os_dialog;
mod rgb;
mod rotate_cursor;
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
mod step_end;
mod text_color_field;
mod text_editor;
mod text_target;
mod theme;
mod toolbar;
mod undo_keys;
mod window_frame;
mod window_title;

use color_picker::{ColorHistory, is_save_key, pointed_button};
use freya::{i18n::t, prelude::*};
use std::{
    cell::{Cell, RefCell},
    hash::{BuildHasher, Hasher, RandomState},
    path::PathBuf,
    rc::{Rc, Weak},
};

use sss_zine_core::{
    DrawingSelectedEvent, Event as ModelEvent, ExportKind, Leave, OpenFailure, ScreenEffect,
};
use sss_zine_dispatcher::{Dispatcher, Store};

use app_dialogs::AppDialogs;
pub use app_exit::AppExit;
pub use browser::Browser;
pub use clock::Clock;
use drawing_options::DrawingOptionsPlace;
use edit_items::EditItems;
pub use edit_items::{EditCommand, EnabledEditItems};
use edit_steps::EditSteps;
use empty_view::EmptyView;
use eyedropper::Eyedropper;
#[cfg(feature = "testing")]
pub use eyedropper::sheet_reads;
use file_dialogs::Answer;
pub use file_dialogs::FileDialogs;
use focus_trap::{FocusTrap, ModalStack};
pub use font_families::FontFamilies;
use format_dialog::FormatPlace;
use icon_button::{Icon, IconButton};
pub use menu_bar::{MenuBar, MenuCommand};
use menu_bar::{Screen, use_menu_bar};
pub use menu_texts::{MenuTexts, menu_texts};
use modal_dialogs::ModalDialogs;
#[cfg(feature = "testing")]
pub use object_look::{ShownText, shown_text_of};
use object_options::ObjectOptions;
pub use objects::shown_handles;
pub use rotate_cursor::RotateCursor;
use sheet_png::{draw_sheet_pdf, draw_sheet_png, draw_thumbnail};
use sheet_size_dialog::SheetSizeDialog;
use sheet_view::SheetView;
#[cfg(feature = "testing")]
pub use sss_zine_render::{bitmap_draws, direct_paints, svg_reads};
use startup_dialog::StartupDialog;
use theme::{BACKDROP, app_theme, colors};
pub use window_frame::WindowFrame;
pub use window_title::WindowTitle;

/// The smallest size of the window, in logical pixels: the width, then the height.
///
/// Every button of the toolbar fits in a window of this size.
pub const MIN_WINDOW_SIZE: (f32, f32) = (860., 600.);

/// Returns the root of the screen.
///
/// Shows the start-up dialog until the sheet is made or opened, and the sheet after that.
/// When the settings turn the start-up dialog off, the main screen without a sheet takes its
/// place.
/// The sheet has a row with the file menu and the edit menu at the top of the window, unless
/// the OS has the menu bar.
/// The start-up dialog leads to the sheet size dialog when the artist makes a new sheet.
/// `store` keeps the model that the screen starts from. The screen only reads the model.
/// Every event of the screen goes to the model through `dispatcher`.
/// `dialogs` ask the artist where to save the sheet, and which save file to open.
/// `families` are the font families that the artist can choose for a text object.
/// `clock` tells the time to the parts of the screen that wait.
/// `exit` ends the app.
/// With `menu_bar`, the menu bar of the OS takes the place of the menu row of the window.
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
    let app_dialogs = AppDialogs::use_new();
    let asking_path = use_state(|| false);
    let modals = ModalDialogs {
        store,
        creating,
        is_settings,
        app_dialogs,
        asking_path,
        chosen_shape: use_state(|| None),
    };
    let format = FormatPlace::new(store, dispatcher);
    let drawing_place = DrawingOptionsPlace::new(store, dispatcher);
    let options = ObjectOptions::new();
    let eyedropper = Eyedropper::new();
    let has_start_screen = use_hook(|| store.peek().model().shows_start_screen());
    use_provide_context(|| Shell {
        has_start_screen,
        creating,
        exit,
        asking_path,
        app_dialogs,
    });
    provide_shared_state(store, dispatcher);
    use_window(store, dispatcher);
    use_hook(|| close_guard.guard_close(move || close_requested(store, dispatcher)));
    let screen = Screen {
        store,
        dispatcher,
        dialogs,
        modals,
    };
    let edit_steps = EditSteps::use_new(screen, EditItems::use_new(menu_bar.clone()));
    use_menu_bar(menu_bar.as_ref(), screen, edit_steps);
    let size_dialog = (*creating.read()).then_some(SheetSizeDialog {
        store,
        dispatcher,
        dialogs,
        shown: creating,
        sheets,
    });

    let has_sheet = store.read().model().sheet().is_some();
    let root = window_area(screen, edit_steps.items, menu_bar.is_some())
        .child(ContextMenuViewer::new())
        .children(app_dialogs.shown(store, dispatcher, dialogs));
    let file_dialog = (*asking_path.read()).then(|| FocusTrap {
        dialog: rect().into_element(),
    });
    let new_sheet = NewSheet {
        creating,
        sheets,
        sheet: *sheets.read(),
        store,
        dispatcher,
        dialogs,
    };
    let screen = if has_sheet {
        root.child(SheetView {
            store,
            dispatcher,
            dialogs,
            families,
            clock,
            format,
            drawing_place,
            options,
            has_menu_row: menu_bar.is_none(),
            edit_steps,
            modals,
            eyedropper,
            new_sheet,
        })
        .maybe_child(size_dialog)
    } else {
        let empty = EmptyView {
            store,
            dispatcher,
            dialogs,
            clock,
            options,
            has_menu_row: menu_bar.is_none(),
            edit_steps,
            modals,
            new_sheet,
        };
        root.children(without_sheet(has_start_screen, empty, size_dialog))
    };
    screen.maybe_child(file_dialog)
}

fn use_window(store: State<Store>, dispatcher: State<Dispatcher>) {
    window_frame::use_kept_window_size(store, dispatcher);
    window_title::use_window_title(store);
}

fn provide_shared_state(store: State<Store>, dispatcher: State<Dispatcher>) {
    provide_color_history(store, dispatcher);
    OpenMenus::provide();
    number_slider::SliderHost::provide();
    dropdown::FocusHandOff::provide();
    ModalStack::provide();
}

fn window_area(screen: Screen, edit_items: EditItems, has_menu_bar: bool) -> Rect {
    rect()
        .expanded()
        .on_ime_preedit(move |event: Event<ImePreeditEventData>| edit_items.on_ime_preedit(&event))
        .on_global_key_down(move |event: Event<KeyboardEventData>| {
            if !has_menu_bar && is_save_key(&event) {
                screen.press(MenuCommand::Save);
            }
        })
}

fn without_sheet(
    has_start_screen: bool,
    empty: EmptyView,
    size_dialog: Option<SheetSizeDialog>,
) -> Vec<Element> {
    let size_dialog = size_dialog.map(IntoElement::into_element);
    if !has_start_screen {
        return std::iter::once(empty.into_element())
            .chain(size_dialog)
            .collect();
    }
    let start_screen = StartupDialog {
        store: empty.store,
        dispatcher: empty.dispatcher,
        dialogs: empty.dialogs,
        creating: empty.modals.creating,
    };
    vec![size_dialog.unwrap_or_else(|| start_screen.into_element())]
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
    has_start_screen: bool,
    creating: State<bool>,
    exit: State<AppExit>,
    asking_path: State<bool>,
    app_dialogs: AppDialogs,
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
        MenuCommand::AppSettings => {
            return consume_context::<Shell>().app_dialogs.settings.set(true);
        }
        MenuCommand::About => return consume_context::<Shell>().app_dialogs.about.set(true),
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
            ScreenEffect::AskExportPath { kind, default_name } => send_answer(
                shell,
                store,
                dispatcher,
                dialogs,
                dialogs.peek().ask_export_path(
                    kind,
                    default_name.unwrap_or_else(|| untitled_export_name(kind)),
                ),
                move |path| ModelEvent::ExportPathChosen { kind, path },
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
            ScreenEffect::DrawSheetPdf { sheet, path } => {
                let bytes = Some(draw_sheet_pdf(&sheet));
                dispatch_event(
                    shell,
                    store,
                    dispatcher,
                    dialogs,
                    ModelEvent::ExportDrawn { path, bytes },
                );
            }
            ScreenEffect::DrawSheetPng { sheet, path } => {
                let bytes = draw_sheet_png(&sheet);
                dispatch_event(
                    shell,
                    store,
                    dispatcher,
                    dialogs,
                    ModelEvent::ExportDrawn { path, bytes },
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
    chosen: impl FnOnce(PathBuf) -> ModelEvent + 'static,
    cancelled: ModelEvent,
) {
    shell.asking_path.set(true);
    spawn_in_window(async move {
        let event = answer.await.map_or(cancelled, chosen);
        shell.asking_path.set(false);
        dispatch_event(shell, store, dispatcher, dialogs, event);
    });
}

fn untitled_export_name(kind: ExportKind) -> String {
    format!("{}.{}", t!("untitled-export"), kind.extension())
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

fn dialog_frame() -> Rect {
    rect()
        .cursor(CursorIcon::Default)
        .width(Size::px(DIALOG_WIDTH))
        .padding(24.)
        .spacing(12.)
        .cross_align(Alignment::Center)
        .corner_radius(8.)
        .theme_background()
        .theme_color()
        .border(
            Border::new()
                .fill(colors().border)
                .width(1.)
                .alignment(BorderAlignment::Inner),
        )
}

fn dismiss_button() -> Button {
    pointed_button()
        .outline()
        .theme_colors(ButtonColorsThemePartial::default().background(Color::TRANSPARENT))
}

fn backdrop(dialog: Rect) -> Rect {
    if !consume_context::<Shell>().has_start_screen {
        return overlay(dialog);
    }
    rect()
        .expanded()
        .center()
        .background(BACKDROP)
        .child(FocusTrap {
            dialog: dialog.into_element(),
        })
}

fn overlay(dialog: Rect) -> Rect {
    rect()
        .position(Position::new_global().top(0.).left(0.))
        .width(Size::window_percent(100.))
        .height(Size::window_percent(100.))
        .layer(Layer::Overlay)
        .center()
        .background(colors().overlay)
        .cursor(CursorIcon::Default)
        .child(FocusTrap {
            dialog: dialog.into_element(),
        })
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
        .color(colors().error)
        .text_align(TextAlign::Center)
        .text(text.into())
}

type MenuFlags = Rc<RefCell<Vec<Weak<Cell<bool>>>>>;

#[derive(Clone, Copy, PartialEq)]
struct OpenMenus {
    menus: State<MenuFlags>,
    lists: State<Vec<State<bool>>>,
}

impl OpenMenus {
    fn provide() {
        let menus = use_state(Rc::default);
        let lists = use_state(Vec::new);
        use_provide_context(move || Self { menus, lists });
    }

    fn is_any_open(self) -> bool {
        self.menus
            .peek()
            .borrow()
            .iter()
            .filter_map(Weak::upgrade)
            .any(|is_open| is_open.get())
    }

    fn is_list_open(self) -> bool {
        self.lists.read().iter().any(|is_open| *is_open.read())
    }
}

fn use_open_menu(is_open: bool) {
    use_open_bar_menu(is_open);
    let OpenMenus { mut lists, .. } = use_consume::<OpenMenus>();
    let mut list = use_state(|| false);
    use_hook(move || lists.write().push(list));
    use_side_effect_with_deps(&is_open, move |is_open| list.set_if_modified(*is_open));
    use_drop(move || lists.write().retain(|open| *open != list));
}

fn use_open_bar_menu(is_open: bool) {
    let OpenMenus { menus, .. } = use_consume::<OpenMenus>();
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

#[derive(Clone, Default, PartialEq)]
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
