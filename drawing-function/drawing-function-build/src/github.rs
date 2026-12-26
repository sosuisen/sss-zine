use std::ffi::OsString;
use std::io::Write;
use std::path::PathBuf;

use crate::{Built, Failure};

const OWNER: &str = "GITHUB_REPOSITORY_OWNER";
const OUTPUT: &str = "GITHUB_OUTPUT";

/// What the build command takes from GitHub Actions. Nothing is set outside GitHub Actions.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Github {
    /// The owner of the repository that the workflow runs in.
    pub owner: Option<String>,
    /// The file that takes the outputs of the step of the workflow.
    pub output: Option<PathBuf>,
}

impl Github {
    /// Returns the values that `variable` gives for the environment variables
    /// `GITHUB_REPOSITORY_OWNER` and `GITHUB_OUTPUT`.
    ///
    /// A variable that is missing or empty gives no value.
    #[must_use]
    pub fn read(variable: impl Fn(&str) -> Option<OsString>) -> Self {
        let set = |name| variable(name).filter(|value| !value.is_empty());
        Self {
            owner: set(OWNER).map(|owner| owner.to_string_lossy().into_owned()),
            output: set(OUTPUT).map(PathBuf::from),
        }
    }

    pub(crate) fn tell(&self, built: &Built) -> Result<(), Failure> {
        let Some(output) = &self.output else {
            return Ok(());
        };
        std::fs::OpenOptions::new()
            .append(true)
            .create(true)
            .open(output)
            .and_then(|mut file| writeln!(file, "plugin_version={}", built.checked.plugin_version))
            .map_err(Failure::Output)
    }
}
