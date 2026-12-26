use std::fmt::Write;

use drawing_function_api::is_namespace;
use serde::Deserialize;

use crate::Problem;

/// The folder of the zip file that holds the licenses of the plugins.
pub const LICENSES: &str = "LICENSES";

/// One default drawing function: a plugin version of a plugin on GitHub.
#[derive(Debug, Clone, PartialEq, Eq, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Entry {
    /// The repository of the plugin on GitHub: `<owner>/<name>`.
    pub repository: String,
    /// The plugin version. The plugin file comes from the Release `v<plugin version>`.
    pub plugin_version: u32,
    /// The folder of the plugin file in the zip file, with `/` between the names.
    #[serde(default)]
    pub folder: Option<String>,
}

impl Entry {
    /// Returns the owner of the repository.
    #[must_use]
    pub fn owner(&self) -> &str {
        self.repository
            .split_once('/')
            .map_or(self.repository.as_str(), |(owner, _)| owner)
    }

    /// Returns the tag of the Release that holds the plugin file.
    #[must_use]
    pub fn tag(&self) -> String {
        format!("v{}", self.plugin_version)
    }

    fn check(&self) -> Result<(), Problem> {
        if !is_repository(&self.repository) {
            return Err(Problem::Repository(self.repository.clone()));
        }
        if self.plugin_version == 0 {
            return Err(Problem::PluginVersion(self.repository.clone()));
        }
        match &self.folder {
            Some(folder) if !is_folder(folder) => Err(Problem::Folder(folder.clone())),
            _ => Ok(()),
        }
    }
}

fn is_repository(repository: &str) -> bool {
    let Some((owner, name)) = repository.split_once('/') else {
        return false;
    };
    let is_name_character =
        |character: char| character.is_ascii_alphanumeric() || "._-".contains(character);
    is_namespace(&owner.to_ascii_lowercase())
        && !name.is_empty()
        && name != "."
        && name != ".."
        && name.chars().all(is_name_character)
}

fn is_folder(folder: &str) -> bool {
    let is_name =
        |name: &str| !name.is_empty() && name != "." && name != ".." && !name.contains(['\\', ':']);
    folder.split('/').all(is_name)
        && !folder
            .split('/')
            .next()
            .is_some_and(|first| first.eq_ignore_ascii_case(LICENSES))
}

/// Returns the entries of the list `json` of the default drawing functions.
///
/// # Errors
///
/// Returns the problem when `json` is not a JSON list of entries, or when an entry has a
/// repository, a plugin version or a folder that breaks its rule.
pub fn parse(json: &str) -> Result<Vec<Entry>, Problem> {
    let entries: Vec<Entry> =
        serde_json::from_str(json).map_err(|error| Problem::Json(error.to_string()))?;
    entries.iter().try_for_each(Entry::check)?;
    Ok(entries)
}

/// Returns the plan of the downloads: a line for each entry with its number from 0, its
/// repository and the tag of its Release, with a tab between them.
#[must_use]
pub fn plan(entries: &[Entry]) -> String {
    let mut plan = String::new();
    for (number, entry) in entries.iter().enumerate() {
        let _ = writeln!(plan, "{number}\t{}\t{}", entry.repository, entry.tag());
    }
    plan
}
