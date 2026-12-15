//! The tests of the build command of drawing functions.

mod building;
mod checking;
mod sets;

use std::path::{Path, PathBuf};

fn host_plugin(name: &str) -> Vec<u8> {
    let path = Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("../drawing-function-host/tests/plugins")
        .join(name);
    std::fs::read(path).unwrap()
}

fn sample() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("../drawing-function-sdk/tests/plugins/sample")
}
