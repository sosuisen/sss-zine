use std::{io, path::Path, process::Command};

#[cfg(windows)]
pub(crate) fn open(folder: &Path) -> io::Result<()> {
    Command::new("explorer").arg(folder).spawn().map(drop)
}

#[cfg(not(windows))]
pub(crate) fn open(folder: &Path) -> io::Result<()> {
    let program = if cfg!(target_os = "macos") {
        "open"
    } else {
        "xdg-open"
    };
    let status = Command::new(program).arg(folder).status()?;
    if status.success() {
        Ok(())
    } else {
        Err(io::Error::other(format!("{program} ended with {status}")))
    }
}
