//! The entry point of sss-zine.
//!
//! It builds the file access, the store that keeps the model, and the dispatcher.
//! The store opens the file that the command line names.
//! It hands the store, the dispatcher, and the dialogs of the OS to the screen, and opens
//! the window with the size that the settings keep. On macOS, it puts the file menu and the
//! edit menu in the menu bar of the OS, and takes the requests to quit from outside the
//! window, such as the Dock, as the quit item of the menu bar. It shows the rotate cursor, a
//! picture of its own, through the window.
//! It puts the title of the model in the title bar of the window.
//! It tells the IME the place of the focus in physical pixels.

#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

#[cfg(target_os = "macos")]
mod mac_menu;

use std::{cell::RefCell, collections::HashMap, path::PathBuf};

use freya::{
    engine::prelude::FontMgr,
    prelude::*,
    winit::{
        dpi::LogicalSize,
        event_loop::ActiveEventLoop,
        window::{CustomCursor, WindowAttributes},
    },
};
use freya_winit::plugins::{FreyaPlugin, PluginEvent, PluginHandle};

use sss_zine_core::{Language, WindowSize};
use sss_zine_dispatcher::Dispatcher;
use sss_zine_infra::Infra;
use sss_zine_ui::{
    AppExit, Clock, FileDialogs, FontFamilies, MIN_WINDOW_SIZE, RotateCursor, WindowFrame,
    WindowTitle,
};
#[cfg(windows)]
use windows_icon::with_icons;

const SETTINGS_DIR_NAME: &str = ".sss-zine";
const ROTATE_CURSOR_SIDE: f64 = 32.;

thread_local! {
    static ROTATE_CURSORS: RefCell<HashMap<u16, CustomCursor>> = RefCell::new(HashMap::new());
}

fn main() {
    let infra = Infra::new(settings_dir());
    let family_names: Vec<String> = FontMgr::default().family_names().collect();
    let dispatcher = Dispatcher::new(infra)
        .with_os_language(sys_locale::get_locale())
        .with_font_families(family_names.clone());
    let working_dir = std::env::current_dir().unwrap_or_default();
    let store = dispatcher.start_with(sss_zine::file_to_open(std::env::args_os(), &working_dir));
    let kept_size = store.model().window_size();
    let families = FontFamilies::new(family_names);
    let exit = AppExit::platform();
    let close_guard = exit.clone();
    let (config, menu_bar, _menu) = with_menu_bar(LaunchConfig::new(), store.model().language());
    let quit_bar = menu_bar.clone();
    launch(
        config.with_plugin(ImeCursorArea).with_window(
            WindowConfig::new(move || {
                sss_zine_ui::root(
                    store.clone(),
                    dispatcher.clone(),
                    FileDialogs::os(),
                    families.clone(),
                    Clock::system(),
                    exit.clone(),
                    menu_bar.clone(),
                )
            })
            .with_title("sss-zine")
            .with_min_size(f64::from(MIN_WINDOW_SIZE.0), f64::from(MIN_WINDOW_SIZE.1))
            .with_on_close(move |_, _| close_guard.on_close())
            .with_root_context(window_frame())
            .with_root_context(window_title())
            .with_root_context(rotate_cursor())
            .with_window_attributes(move |attributes, event_loop| {
                take_quit_requests(quit_bar.as_ref());
                with_icons(with_size(attributes, event_loop, kept_size), event_loop)
            }),
        ),
    )
}

fn with_size(
    attributes: WindowAttributes,
    event_loop: &ActiveEventLoop,
    kept: Option<WindowSize>,
) -> WindowAttributes {
    let screen = event_loop.primary_monitor().map(|monitor| {
        let size = monitor.size().to_logical::<f64>(monitor.scale_factor());
        (size.width, size.height)
    });
    let (width, height) = sss_zine::window_size(kept, screen);
    attributes.with_inner_size(LogicalSize::new(width, height))
}

fn rotate_cursor() -> RotateCursor {
    RotateCursor::new(|| {
        let id = Platform::window_id();
        drop(Platform::get().post_callback(move |context| {
            let Some(app) = context.windows.get(&id) else {
                return;
            };
            let side = rotate_cursor_side(app.window().scale_factor());
            let cursor = ROTATE_CURSORS.with_borrow_mut(|made| {
                made.entry(side)
                    .or_insert_with(|| {
                        let source = CustomCursor::from_rgba(
                            sss_zine_render::rotate_cursor_pixels(side),
                            side,
                            side,
                            side / 2,
                            side / 2,
                        )
                        .expect("the picture of the rotate cursor is a square of RGBA pixels");
                        context.active_event_loop.create_custom_cursor(source)
                    })
                    .clone()
            });
            app.window().set_cursor(cursor);
        }));
    })
}

#[cfg(target_os = "macos")]
fn rotate_cursor_side(_scale_factor: f64) -> u16 {
    ROTATE_CURSOR_SIDE as u16
}

#[cfg(not(target_os = "macos"))]
fn rotate_cursor_side(scale_factor: f64) -> u16 {
    (ROTATE_CURSOR_SIDE * scale_factor).round() as u16
}

fn window_frame() -> WindowFrame {
    WindowFrame::new(|| {
        let id = Platform::window_id();
        let answer = Platform::get().post_callback(move |context| {
            context.windows.get(&id).and_then(|app| {
                let window = app.window();
                let shows_own_size = !window.is_maximized()
                    && window.is_minimized() != Some(true)
                    && window.fullscreen().is_none();
                shows_own_size.then(|| {
                    let size = window
                        .inner_size()
                        .to_logical::<f32>(app.effective_scale_factor());
                    (size.width, size.height)
                })
            })
        });
        async move { answer.await.ok().flatten() }
    })
}

fn window_title() -> WindowTitle {
    WindowTitle::new(|title| Platform::get().set_window_title(Platform::window_id(), title))
}

struct ImeCursorArea;

impl FreyaPlugin for ImeCursorArea {
    fn plugin_id(&self) -> &'static str {
        "sss-zine-ime-cursor-area"
    }

    fn on_event(&mut self, event: &mut PluginEvent, _handle: PluginHandle) {
        let PluginEvent::AfterAccessibility { window, tree, .. } = event else {
            return;
        };
        let area = Platform::get()
            .try_window(window.id())
            .and_then(|platform| platform.focused_accessibility_id.try_peek().map(|id| *id))
            .and_then(|focused| sss_zine::ime_cursor_area(tree, focused));
        if let Some((position, size)) = area {
            window.set_ime_cursor_area(position, size);
        }
    }
}

#[cfg(target_os = "macos")]
fn with_menu_bar(
    config: LaunchConfig,
    language: Language,
) -> (LaunchConfig, Option<sss_zine_ui::MenuBar>, muda::Menu) {
    let menu_bar = sss_zine_ui::MenuBar::new();
    let (config, menu) = mac_menu::with_menu_bar(config, menu_bar.clone(), language);
    (config, Some(menu_bar), menu)
}

#[cfg(target_os = "macos")]
fn take_quit_requests(menu_bar: Option<&sss_zine_ui::MenuBar>) {
    if let Some(menu_bar) = menu_bar {
        mac_menu::take_quit_requests(menu_bar);
    }
}

#[cfg(not(target_os = "macos"))]
fn take_quit_requests(_menu_bar: Option<&sss_zine_ui::MenuBar>) {}

#[cfg(not(target_os = "macos"))]
fn with_menu_bar(
    config: LaunchConfig,
    _language: Language,
) -> (LaunchConfig, Option<sss_zine_ui::MenuBar>, ()) {
    (config, None, ())
}

#[cfg(not(windows))]
fn with_icons(attributes: WindowAttributes, _event_loop: &ActiveEventLoop) -> WindowAttributes {
    attributes
}

#[cfg(windows)]
mod windows_icon {
    use freya::winit::{
        dpi::PhysicalSize,
        event_loop::ActiveEventLoop,
        platform::windows::{IconExtWindows, WindowAttributesExtWindows},
        window::{Icon, WindowAttributes},
    };

    const ICON_RESOURCE: u16 = 1;
    const SMALL_ICON_SIZE: f64 = 16.;
    const LARGE_ICON_SIZE: f64 = 32.;

    pub(super) fn with_icons(
        attributes: WindowAttributes,
        event_loop: &ActiveEventLoop,
    ) -> WindowAttributes {
        let scale = event_loop
            .primary_monitor()
            .map_or(1., |monitor| monitor.scale_factor());
        attributes
            .with_window_icon(icon(SMALL_ICON_SIZE * scale))
            .with_taskbar_icon(icon(LARGE_ICON_SIZE * scale))
    }

    fn icon(size: f64) -> Option<Icon> {
        let size = size.round() as u32;
        Icon::from_resource(ICON_RESOURCE, Some(PhysicalSize::new(size, size))).ok()
    }
}

fn settings_dir() -> PathBuf {
    std::env::home_dir()
        .unwrap_or_default()
        .join(SETTINGS_DIR_NAME)
}
