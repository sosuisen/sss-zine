//! The tests of the build command of drawing functions.

mod building;
mod checking;
mod sets;

use std::path::{Path, PathBuf};
use std::sync::{Mutex, MutexGuard, OnceLock, PoisonError};

fn host_plugin(name: &str) -> Vec<u8> {
    let path = Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("../drawing-function-host/tests/plugins")
        .join(name);
    std::fs::read(path).unwrap()
}

fn sample() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("../drawing-function-sdk/tests/plugins/sample")
}

// The tests run side by side. Cargo writes the built file of the sample again while another
// test reads it, and that test then finds no file or half a file. So every build of the sample
// in this test binary waits for this lock.
static SAMPLE_BUILD: Mutex<()> = Mutex::new(());

fn sample_build() -> MutexGuard<'static, ()> {
    SAMPLE_BUILD.lock().unwrap_or_else(PoisonError::into_inner)
}

// The sample is built once for all the tests that only read it.
fn sample_component() -> &'static [u8] {
    static COMPONENT: OnceLock<Vec<u8>> = OnceLock::new();
    COMPONENT.get_or_init(|| {
        let _build = sample_build();
        drawing_function_build::component(&sample()).unwrap()
    })
}
