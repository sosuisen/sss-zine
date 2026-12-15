//! Loads and runs the plugins of the `sosuisha:drawing-function` API with wasmtime.
//!
//! A [`Host`] checks a plugin before it runs it, keeps the compiled plugin in memory,
//! and makes a new instance for every call. The rules are written in
//! `docs/drawing-function-api.md`.

mod bindings;
mod host;
mod metadata;

pub use host::{DrawFailure, Drawing, Host, PluginProblem, UsageFailure};
pub use metadata::{API_VERSION, Metadata, read_metadata};
