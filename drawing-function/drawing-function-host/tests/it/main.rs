//! The tests of the host of drawing functions.

mod determinism;
mod drawing;
mod loading;
mod metadata;
mod rebuild;
mod usage;
mod wit;

use drawing_function_host::Host;

const PROBE: &[u8] = include_bytes!("../plugins/probe.wasm");
const REFUSING: &[u8] = include_bytes!("../plugins/refusing.wasm");
const GREEDY: &[u8] = include_bytes!("../plugins/greedy.wasm");

fn plugin(metadata: &str, rest: &str) -> Vec<u8> {
    let section = metadata.replace('\\', "\\\\").replace('"', "\\\"");
    let text = format!(
        r#"(component {rest} (core module (@custom "sosuisha:drawing-function" "{section}")))"#
    );
    wat::parse_str(text).unwrap()
}

const METADATA: &str = r#"{"api_version":1,"namespace":"example","name":[{"language":"en","text":"Text"}],"description":[]}"#;

fn host_with_probe() -> Host {
    let mut host = Host::new();
    host.load("probe.wasm", PROBE).unwrap();
    host
}

fn host_with(plugin: &[u8]) -> Host {
    let mut host = Host::new();
    host.load("probe.wasm", plugin).unwrap();
    host
}
