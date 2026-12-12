//! The entry point of sss-zine. It opens the window and shows the screen.

use std::path::PathBuf;

use freya::prelude::*;

/// The name of the settings folder in the home folder of the user.
const SETTINGS_DIR_NAME: &str = ".sss-zine";

fn main() {
    let settings_dir = settings_dir();
    launch(
        LaunchConfig::new().with_window(
            WindowConfig::new(move || sss_zine::root(settings_dir.clone()))
                .with_title("sss-zine")
                .with_size(1024., 768.),
        ),
    )
}

/// `~/.sss-zine`. Without a home folder, the folder is made in the current folder.
fn settings_dir() -> PathBuf {
    std::env::home_dir()
        .unwrap_or_default()
        .join(SETTINGS_DIR_NAME)
}
