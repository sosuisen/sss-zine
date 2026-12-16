//! Opens the preview with the sample drawing function of the tests.

#[path = "../tests/it/sample.rs"]
#[allow(
    dead_code,
    reason = "the tests use the other drawing function of the file"
)]
mod sample;

fn main() {
    drawing_function_preview::run::<sample::Sample>();
}
