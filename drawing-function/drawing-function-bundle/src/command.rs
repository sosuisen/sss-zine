use std::fmt::Write;
use std::path::Path;

use crate::{Entry, collect, parse, plan};

const USAGE: &str = "usage: drawing-function-bundle plan <list.json>\n       \
                     drawing-function-bundle collect <list.json> <downloads> <bundle>";

fn entries(list: &str) -> Result<Vec<Entry>, String> {
    let json = std::fs::read_to_string(list).map_err(|error| format!("{list}: {error}"))?;
    parse(&json).map_err(|problem| format!("{list}: {problem}"))
}

/// Returns what the command with the arguments `arguments` prints.
///
/// - `plan <list.json>` gives [`plan`] of the list.
/// - `collect <list.json> <downloads> <bundle>` runs [`collect`] and gives a line for each
///   plugin file in the bundle.
///
/// # Errors
///
/// Returns the usage when the arguments fit no command. Returns the reason when the list
/// cannot be read or [`collect`] finds a problem.
///
/// # Panics
///
/// Panics when wasmtime cannot run on this machine.
pub fn command(arguments: &[String]) -> Result<String, String> {
    let arguments: Vec<&str> = arguments.iter().map(String::as_str).collect();
    match arguments[..] {
        ["plan", list] => Ok(plan(&entries(list)?)),
        ["collect", list, downloads, bundle] => {
            let files = collect(&entries(list)?, Path::new(downloads), Path::new(bundle))
                .map_err(|problem| problem.to_string())?;
            let mut lines = String::new();
            for file in files {
                let _ = writeln!(lines, "{}", file.display());
            }
            Ok(lines)
        }
        _ => Err(USAGE.to_string()),
    }
}
