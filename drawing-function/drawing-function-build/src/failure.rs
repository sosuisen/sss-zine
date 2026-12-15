use std::fmt;

use drawing_function_api::{Argument, Value};
use drawing_function_host::{DrawFailure, PluginProblem, UsageFailure};

/// Why the build command wrote no plugin file.
#[derive(Debug)]
pub enum Failure {
    /// Cargo did not build the package.
    Cargo,
    /// The build made no plugin file: the package has no `cdylib` library.
    NoPlugin,
    /// The built file could not be wrapped into a component.
    Component(String),
    /// The host does not load the plugin.
    Load(PluginProblem),
    /// The `usage` of the plugin failed in the host.
    Usage(UsageFailure),
    /// A `draw` of the plugin failed in the host.
    Draw {
        /// The arguments of the call.
        arguments: Vec<Argument>,
        /// What the host answered.
        failure: DrawFailure,
    },
    /// The plugin file could not be written.
    Write(std::io::Error),
}

fn value(value: &Value) -> String {
    match value {
        Value::Integer(value) => value.to_string(),
        Value::Float(value) => value.to_string(),
        Value::Choice(value) | Value::Color(value) => value.clone(),
        Value::Seed(value) => value.to_string(),
    }
}

fn draw(
    formatter: &mut fmt::Formatter<'_>,
    arguments: &[Argument],
    failure: &DrawFailure,
) -> fmt::Result {
    writeln!(formatter, "the draw check failed with these arguments:")?;
    for argument in arguments {
        writeln!(
            formatter,
            "  {} = {}",
            argument.name,
            value(&argument.value)
        )?;
    }
    match failure {
        DrawFailure::Invalid(errors) => {
            writeln!(
                formatter,
                "the drawing function did not accept its own defaults:"
            )?;
            for error in errors {
                writeln!(formatter, "  {}: {}", error.name, error.message)?;
            }
            Ok(())
        }
        failure => write!(formatter, "the host answered: {failure:?}"),
    }
}

impl fmt::Display for Failure {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Cargo => write!(formatter, "cargo did not build the package"),
            Self::NoPlugin => write!(
                formatter,
                "the build made no plugin file; the library needs the crate type `cdylib`"
            ),
            Self::Component(reason) => {
                write!(formatter, "the built file is not a component: {reason}")
            }
            Self::Load(problem) => write!(formatter, "the load check failed: {problem:?}"),
            Self::Usage(failure) => write!(formatter, "the usage check failed: {failure:?}"),
            Self::Draw { arguments, failure } => draw(formatter, arguments, failure),
            Self::Write(error) => write!(formatter, "the plugin file was not written: {error}"),
        }
    }
}
