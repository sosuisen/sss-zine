use std::fmt;

use drawing_function_host::{PluginProblem, UsageFailure};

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
    /// The download of a plugin does not hold just one `.wasm` file. It holds the repository.
    PluginFile(String),
    /// The download of a plugin holds no license file. It holds the repository.
    License(String),
    /// The host does not load the plugin.
    Load {
        /// The repository of the plugin.
        repository: String,
        /// What the host found.
        problem: PluginProblem,
    },
    /// The `usage` of the plugin failed in the host.
    Usage {
        /// The repository of the plugin.
        repository: String,
        /// What the host answered.
        failure: UsageFailure,
    },
    /// The plugin has another plugin version than the list names.
    OtherVersion {
        /// The repository of the plugin.
        repository: String,
        /// The plugin version in the list.
        listed: u32,
        /// The plugin version that `usage` gave.
        found: u32,
    },
    /// The namespace of the plugin is not the owner of its repository, in lower case.
    Namespace {
        /// The repository of the plugin.
        repository: String,
        /// The namespace in the metadata of the plugin.
        namespace: String,
    },
    /// The plugin file is not named `<namespace>.<name>.wasm`. It holds the name of the file.
    FileName(String),
    /// Two plugins have the same file name. It holds the name of the file.
    Twice(String),
    /// A file or a folder could not be read or written. It holds the message of the system.
    Io(String),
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
            Self::PluginFile(repository) => write!(
                formatter,
                "the download of `{repository}` does not hold just one `.wasm` file"
            ),
            Self::License(repository) => {
                write!(
                    formatter,
                    "the download of `{repository}` holds no `LICENSE` file"
                )
            }
            Self::Load {
                repository,
                problem,
            } => write!(
                formatter,
                "the host does not load the plugin of `{repository}`: {problem:?}"
            ),
            Self::Usage {
                repository,
                failure,
            } => write!(
                formatter,
                "the `usage` of the plugin of `{repository}` failed: {failure:?}"
            ),
            Self::OtherVersion {
                repository,
                listed,
                found,
            } => write!(
                formatter,
                "the list names the plugin version {listed} of `{repository}`, but the plugin \
                 file has the plugin version {found}"
            ),
            Self::Namespace {
                repository,
                namespace,
            } => write!(
                formatter,
                "the namespace `{namespace}` of the plugin of `{repository}` is not the owner \
                 of the repository, in lower case"
            ),
            Self::FileName(file) => write!(
                formatter,
                "the plugin file `{file}` is not named `<namespace>.<name>.wasm`"
            ),
            Self::Twice(file) => write!(formatter, "two plugins have the file name `{file}`"),
            Self::Io(reason) => write!(formatter, "{reason}"),
        }
    }
}
