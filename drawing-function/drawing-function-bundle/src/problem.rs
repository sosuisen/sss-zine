use std::fmt;

/// Why the default drawing functions cannot go into the zip file.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Problem {
    /// The list is not JSON of the form of the list. It holds the message of the reader.
    Json(String),
    /// The repository of an entry is not an owner and a name. It holds the repository.
    Repository(String),
    /// The plugin version of an entry is 0. It holds the repository.
    PluginVersion(String),
    /// The folder of an entry is not a place inside the zip file. It holds the folder.
    Folder(String),
}

impl fmt::Display for Problem {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Json(reason) => write!(formatter, "the list cannot be read: {reason}"),
            Self::Repository(repository) => write!(
                formatter,
                "`{repository}` is not a repository: write `<owner>/<name>`"
            ),
            Self::PluginVersion(repository) => write!(
                formatter,
                "the plugin version of `{repository}` is 0: a plugin version is 1 or more"
            ),
            Self::Folder(folder) => write!(
                formatter,
                "`{folder}` is not a folder of the zip file: write names with `/` between them, \
                 and do not start with `LICENSES`"
            ),
        }
    }
}
