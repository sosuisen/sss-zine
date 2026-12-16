use std::{io, path::Path, process::Command, thread};

pub(crate) fn open(folder: &Path) -> io::Result<()> {
    let program = if cfg!(windows) {
        "explorer"
    } else if cfg!(target_os = "macos") {
        "open"
    } else {
        "xdg-open"
    };
    let mut child = Command::new(program).arg(folder).spawn()?;
    thread::spawn(move || child.wait());
    Ok(())
}
