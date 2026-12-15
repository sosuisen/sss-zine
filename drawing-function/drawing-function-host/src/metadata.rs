use drawing_function_api::limits;
use serde::Deserialize;
use wasmparser::{Encoding, Parser, Payload};

use crate::host::PluginProblem;

/// The API version that this host knows.
pub const API_VERSION: u32 = 1;

const SECTION: &str = "sosuisha:drawing-function";

/// What a plugin says about itself in its custom section.
#[derive(Debug, Clone, PartialEq, Eq, Deserialize)]
pub struct Metadata {
    /// The API version of the plugin.
    pub api_version: u32,
    /// The name of the drawing function, for the person.
    pub name: String,
    /// The description of the drawing function. It may be empty.
    pub description: String,
}

/// Reads the metadata of a plugin without running the plugin.
///
/// The API version may be one that this host does not know.
///
/// # Errors
///
/// Returns [`PluginProblem::Metadata`] when the plugin has no metadata that fits the API.
pub fn read_metadata(plugin: &[u8]) -> Result<Metadata, PluginProblem> {
    let mut sections = Vec::new();
    let mut open = Vec::new();
    for payload in Parser::new(0).parse_all(plugin) {
        match payload.map_err(|_| PluginProblem::Metadata)? {
            Payload::Version { encoding, .. } => open.push(encoding),
            Payload::End(_) => {
                open.pop();
            }
            Payload::CustomSection(section)
                if section.name() == SECTION && open == [Encoding::Component, Encoding::Module] =>
            {
                sections.push(section.data());
            }
            _ => {}
        }
    }
    let [section] = sections[..] else {
        return Err(PluginProblem::Metadata);
    };
    let metadata: Metadata =
        serde_json::from_slice(section).map_err(|_| PluginProblem::Metadata)?;
    let fits = !metadata.name.is_empty()
        && metadata.name.len() <= limits::TEXT_BYTES
        && metadata.description.len() <= limits::TEXT_BYTES;
    if fits {
        Ok(metadata)
    } else {
        Err(PluginProblem::Metadata)
    }
}
