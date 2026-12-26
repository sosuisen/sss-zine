use std::fmt;

use drawing_function_api::{Argument, FrameSize, SvgProblem, Value, localized_text};
use drawing_function_host::{DrawFailure, PluginProblem, UsageFailure};

/// Why the build command failed.
#[derive(Debug)]
pub enum Failure {
    /// The output folder could not be read, or a `.wasm` file of an earlier build could not
    /// be removed from it.
    Clean(std::io::Error),
    /// Cargo could not be started.
    Start(std::io::Error),
    /// Cargo did not build the package.
    Cargo,
    /// The build made no plugin file that can be read: the package has no `cdylib` library.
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
        /// The frame size of the call, if there was one.
        frame: Option<FrameSize>,
        /// What the host answered.
        failure: DrawFailure,
    },
    /// The namespace of the plugin is not the owner of its repository on GitHub.
    Owner {
        /// The namespace of the plugin.
        namespace: String,
        /// The owner of the repository, in lower case.
        owner: String,
    },
    /// The plugin file could not be written.
    Write(std::io::Error),
    /// The plugin version could not be written to the output file of GitHub Actions.
    Output(std::io::Error),
}

impl From<(Vec<Argument>, Option<FrameSize>, DrawFailure)> for Failure {
    fn from((arguments, frame, failure): (Vec<Argument>, Option<FrameSize>, DrawFailure)) -> Self {
        Self::Draw {
            arguments,
            frame,
            failure,
        }
    }
}

const STOPPED: &str = "it panicked, or it went over the limit of steps or of memory";

fn load(problem: PluginProblem) -> &'static str {
    match problem {
        PluginProblem::Metadata => {
            "the plugin has no metadata that fits the API; the crate calls `export!` once"
        }
        PluginProblem::ApiVersion => "the plugin has an API version that the host does not know",
        PluginProblem::Compile => "the plugin is not a component that the host can compile",
        PluginProblem::Imports => {
            "the plugin imports something; a plugin cannot reach the system, so a dependency must \
             not ask for files, the clock, or the random numbers of the OS"
        }
        PluginProblem::Exports => "the plugin does not export `usage` and `draw`",
    }
}

fn usage(failure: UsageFailure) -> String {
    match failure {
        UsageFailure::Invalid(problem) => {
            format!("`usage` gave fields that break a rule of the API: {problem:?}")
        }
        UsageFailure::Incompatible | UsageFailure::Failed | UsageFailure::NotLoaded => {
            format!("`usage` gave no fields; {STOPPED}")
        }
    }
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
    frame: Option<FrameSize>,
    failure: &DrawFailure,
) -> fmt::Result {
    write!(formatter, "the draw check failed")?;
    if let Some(frame) = frame {
        write!(
            formatter,
            " in a frame of {} x {}",
            frame.width(),
            frame.height()
        )?;
    }
    writeln!(formatter, " with these arguments:")?;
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
            write!(
                formatter,
                "the drawing function did not accept its own defaults:"
            )?;
            for error in errors {
                let message = localized_text(&error.message, "en").unwrap_or_default();
                write!(formatter, "\n  {}: {message}", error.name)?;
            }
            Ok(())
        }
        DrawFailure::Incompatible => write!(
            formatter,
            "`draw` did not accept the plugin version that `usage` gave"
        ),
        DrawFailure::Svg(SvgProblem::TooLong) => {
            write!(formatter, "the SVG is longer than the limit of the API")
        }
        DrawFailure::Svg(SvgProblem::TooDeep) => write!(
            formatter,
            "the elements of the SVG are nested deeper than the limit of the API"
        ),
        DrawFailure::Svg(SvgProblem::TooMuchToDraw) => write!(
            formatter,
            "the SVG has more to draw than the limit of the API: its references, clip paths, \
             masks and filters count as many elements"
        ),
        DrawFailure::Svg(SvgProblem::Unreadable) => write!(
            formatter,
            "the SVG cannot be read: it is broken, its root is not `svg`, or the root has no \
             plain `width` and `height`"
        ),
        DrawFailure::Failed | DrawFailure::NotLoaded => write!(
            formatter,
            "`draw` gave no SVG; {STOPPED}, or its validation errors break a rule of the API. \
             Try these arguments in the preview: it shows the message of a panic"
        ),
    }
}

impl fmt::Display for Failure {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Clean(error) => write!(
                formatter,
                "the `.wasm` files of earlier builds were not removed from `dist`: {error}"
            ),
            Self::Start(error) => write!(formatter, "cargo could not be started: {error}"),
            Self::Cargo => write!(formatter, "cargo did not build the package"),
            Self::NoPlugin => write!(
                formatter,
                "the build made no plugin file; the library needs the crate type `cdylib`"
            ),
            Self::Component(reason) => {
                write!(formatter, "the built file is not a component: {reason}")
            }
            Self::Load(problem) => write!(formatter, "the load check failed: {}", load(*problem)),
            Self::Usage(failure) => {
                write!(formatter, "the usage check failed: {}", usage(*failure))
            }
            Self::Draw {
                arguments,
                frame,
                failure,
            } => draw(formatter, arguments, *frame, failure),
            Self::Owner { namespace, owner } => write!(
                formatter,
                "the namespace is `{namespace}`, but the owner of the repository on GitHub is \
                 `{owner}`; write the owner as the `namespace` of `#[drawing_function(...)]`"
            ),
            Self::Write(error) => write!(formatter, "the plugin file was not written: {error}"),
            Self::Output(error) => write!(
                formatter,
                "the plugin version was not written to the output file of GitHub Actions: {error}"
            ),
        }
    }
}
