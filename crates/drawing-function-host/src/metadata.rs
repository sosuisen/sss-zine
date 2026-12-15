use drawing_function_api::limits;
use serde::Deserialize;
use wasmparser::{Parser, Payload};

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
    for payload in Parser::new(0).parse_all(plugin) {
        if let Payload::CustomSection(section) = payload.map_err(|_| PluginProblem::Metadata)?
            && section.name() == SECTION
        {
            sections.push(section.data());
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
