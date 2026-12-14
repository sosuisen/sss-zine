//! The entry point of sss-zine.
//!
//! It builds the file access, the store that keeps the model, and the dispatcher.
//! It hands the store, the dispatcher, and the dialogs of the OS to the screen, and opens
//! the window.

use std::path::PathBuf;

use freya::{engine::prelude::FontMgr, prelude::*};

use sss_zine_dispatcher::{Dispatcher, Store};
use sss_zine_infra::Infra;
use sss_zine_ui::{AppExit, Clock, FileDialogs, FontFamilies};
#[cfg(windows)]
use windows_icon::with_icons;

const SETTINGS_DIR_NAME: &str = ".sss-zine";

fn main() {
    let infra = Infra::new(settings_dir());
    let store = Store::new(&infra);
    let dispatcher = Dispatcher::new(infra);
    let families = FontFamilies::new(FontMgr::default().family_names());
    let exit = AppExit::platform();
    let close_guard = exit.clone();
    launch(
        with_event_loop(LaunchConfig::new()).with_window(
            WindowConfig::new(move || {
                sss_zine_ui::root(
                    store.clone(),
                    dispatcher.clone(),
                    FileDialogs::os(),
                    families.clone(),
                    Clock::system(),
                    exit.clone(),
                )
            })
            .with_title("sss-zine")
            .with_size(1024., 768.)
            .with_on_close(move |_, _| close_guard.on_close())
            .with_window_attributes(with_icons),
        ),
    )
}

#[cfg(target_os = "macos")]
fn with_event_loop(config: LaunchConfig) -> LaunchConfig {
    use freya::winit::{event_loop::EventLoop, platform::macos::EventLoopBuilderExtMacOS};

    let event_loop = EventLoop::<NativeEvent>::with_user_event()
        .with_default_menu(false)
        .build()
        .expect("the event loop of the window is made once, at the start");
    config.with_event_loop(event_loop)
}

#[cfg(not(target_os = "macos"))]
fn with_event_loop(config: LaunchConfig) -> LaunchConfig {
    config
}

#[cfg(not(windows))]
fn with_icons(
    attributes: freya::winit::window::WindowAttributes,
    _event_loop: &freya::winit::event_loop::ActiveEventLoop,
) -> freya::winit::window::WindowAttributes {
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
