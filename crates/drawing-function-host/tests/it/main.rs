//! The tests of the host of drawing functions.

mod drawing;
mod loading;
mod metadata;
mod rebuild;
mod usage;
mod wit;

use drawing_function_host::Host;

const PROBE: &[u8] = include_bytes!("../plugins/probe.wasm");

/// Builds a small plugin from the text format. `metadata` is the JSON of the custom section.
fn plugin(metadata: &str, rest: &str) -> Vec<u8> {
    let section = metadata.replace('\\', "\\\\").replace('"', "\\\"");
    let text = format!(
        r#"(component {rest} (core module (@custom "sosuisha:drawing-function" "{section}")))"#
    );
    wat::parse_str(text).unwrap()
}

const METADATA: &str = r#"{"api_version":1,"name":"Text","description":""}"#;

fn host_with_probe() -> Host {
    let mut host = Host::new();
    host.load("probe.wasm", PROBE).unwrap();
    host
}
