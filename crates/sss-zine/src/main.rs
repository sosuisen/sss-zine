//! The entry point of sss-zine. It opens the window and shows the screen.

use std::path::PathBuf;

use freya::{
    prelude::*,
    winit::{
        dpi::PhysicalSize,
        platform::windows::{IconExtWindows, WindowAttributesExtWindows},
        window::Icon,
    },
};

const SETTINGS_DIR_NAME: &str = ".sss-zine";
const ICON_RESOURCE: u16 = 1;
const SMALL_ICON_SIZE: u32 = 32;
const LARGE_ICON_SIZE: u32 = 256;

fn main() {
    let settings_dir = settings_dir();
    launch(
        LaunchConfig::new().with_window(
            WindowConfig::new(move || sss_zine::root(settings_dir.clone()))
                .with_title("sss-zine")
                .with_size(1024., 768.)
                .with_window_attributes(|attributes, _| {
                    attributes
                        .with_window_icon(icon(SMALL_ICON_SIZE))
                        .with_taskbar_icon(icon(LARGE_ICON_SIZE))
                }),
        ),
    )
}

fn icon(size: u32) -> Option<Icon> {
    Icon::from_resource(ICON_RESOURCE, Some(PhysicalSize::new(size, size))).ok()
}

fn settings_dir() -> PathBuf {
    std::env::home_dir()
        .unwrap_or_default()
        .join(SETTINGS_DIR_NAME)
}
