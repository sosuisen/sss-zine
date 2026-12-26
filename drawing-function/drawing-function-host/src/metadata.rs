pub use drawing_function_api::API_VERSION;
use drawing_function_api::{Localized, is_namespace, limits};
use serde::Deserialize;
use wasmparser::{Encoding, Parser, Payload};

use crate::host::PluginProblem;

const SECTION: &str = "sosuisha:drawing-function";

/// What a plugin says about itself in its custom section.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Metadata {
    /// The API version of the plugin.
    pub api_version: u32,
    /// The namespace: what the author wrote to tell the own plugins from those of others.
    pub namespace: String,
    /// The name of the drawing function, for the person, in each language. It is not empty.
    pub name: Vec<Localized>,
    /// The description of the drawing function in each language. It may be empty.
    pub description: Vec<Localized>,
}

#[derive(Deserialize)]
struct Section {
    api_version: u32,
    namespace: String,
    name: Vec<Text>,
    description: Vec<Text>,
}

#[derive(Deserialize)]
struct Text {
    language: String,
    text: String,
}

impl From<Text> for Localized {
    fn from(text: Text) -> Self {
        Self {
            language: text.language,
            text: text.text,
        }
    }
}

fn fits(texts: &[Text]) -> bool {
    texts.len() <= limits::TEXTS
        && texts.iter().all(|text| {
            !text.text.is_empty()
                && text.language.len() <= limits::TEXT_BYTES
                && text.text.len() <= limits::TEXT_BYTES
        })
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
    let section: Section = serde_json::from_slice(section).map_err(|_| PluginProblem::Metadata)?;
    if !is_namespace(&section.namespace)
        || section.name.is_empty()
        || !fits(&section.name)
        || !fits(&section.description)
    {
        return Err(PluginProblem::Metadata);
    }
    Ok(Metadata {
        api_version: section.api_version,
        namespace: section.namespace,
        name: section.name.into_iter().map(Into::into).collect(),
        description: section.description.into_iter().map(Into::into).collect(),
    })
}
