use std::collections::HashMap;

use drawing_function_api::{
    Argument, FrameSize, SvgProblem, SvgSize, UsageInfo, UsageProblem, ValidationError, check_svg,
    check_usage, limits,
};
use wasmtime::component::{Component, Linker};
use wasmtime::{Config, Engine, Store, StoreLimits, StoreLimitsBuilder};

use crate::bindings::{self, DrawingFunction, DrawingFunctionPre};
use crate::metadata::{API_VERSION, Metadata, read_metadata};

/// Why a host does not run a plugin.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum PluginProblem {
    /// The plugin has no metadata that fits the API.
    Metadata,
    /// The host does not know the API version of the plugin.
    ApiVersion,
    /// The plugin is not a component that the host can compile.
    Compile,
    /// The plugin imports something.
    Imports,
    /// The plugin does not export `usage` and `draw`.
    Exports,
}

/// Why a call of `usage` gave no fields.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum UsageFailure {
    /// No plugin is loaded for the location.
    NotLoaded,
    /// The plugin has no way of drawing for the plugin version.
    Incompatible,
    /// The call broke: a trap or a limit. Or the plugin said incompatible when no version was asked for.
    Failed,
    /// The plugin returned fields that break a rule of the API.
    Invalid(UsageProblem),
}

/// Why a call of `draw` gave no SVG.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum DrawFailure {
    /// No plugin is loaded for the location.
    NotLoaded,
    /// The plugin has no way of drawing for the plugin version.
    Incompatible,
    /// The plugin did not accept the arguments.
    Invalid(Vec<ValidationError>),
    /// The call broke: a trap, a limit, or validation errors that break a rule of the API.
    Failed,
    /// The host must not draw the SVG that the plugin returned.
    Svg(SvgProblem),
}

/// What `draw` returned.
#[derive(Debug, Clone, PartialEq)]
pub struct Drawing {
    /// The SVG, as the plugin returned it.
    pub svg: String,
    /// The size that the root element of the SVG gives.
    pub size: SvgSize,
    /// The drawing amount of the SVG.
    pub amount: u32,
}

const INSTANCES: usize = 16;
const TABLES: usize = 16;
const TABLE_ELEMENTS: usize = 100_000;

struct Loaded {
    metadata: Metadata,
    plugin: DrawingFunctionPre<StoreLimits>,
}

/// Runs drawing function plugins and keeps the compiled plugins in memory.
pub struct Host {
    engine: Engine,
    plugins: HashMap<String, Loaded>,
}

impl Default for Host {
    fn default() -> Self {
        Self::new()
    }
}

impl Host {
    /// Returns a host without plugins.
    ///
    /// # Panics
    ///
    /// Panics when wasmtime cannot run on this machine.
    #[must_use]
    pub fn new() -> Self {
        let mut config = Config::new();
        config.consume_fuel(true);
        config.cranelift_nan_canonicalization(true);
        let engine = Engine::new(&config).expect("wasmtime runs on this machine");
        Self {
            engine,
            plugins: HashMap::new(),
        }
    }

    /// Checks and compiles a plugin, and keeps it under `location`.
    ///
    /// A location that already has a plugin keeps it, and `plugin` is not read.
    ///
    /// # Errors
    ///
    /// Returns the reason when the host must not run the plugin.
    pub fn load(&mut self, location: &str, plugin: &[u8]) -> Result<Metadata, PluginProblem> {
        if let Some(loaded) = self.plugins.get(location) {
            return Ok(loaded.metadata.clone());
        }
        let metadata = read_metadata(plugin)?;
        if metadata.api_version != API_VERSION {
            return Err(PluginProblem::ApiVersion);
        }
        let component = Component::new(&self.engine, plugin).map_err(|_| PluginProblem::Compile)?;
        if component
            .component_type()
            .imports(&self.engine)
            .next()
            .is_some()
        {
            return Err(PluginProblem::Imports);
        }
        let plugin = Linker::new(&self.engine)
            .instantiate_pre(&component)
            .and_then(DrawingFunctionPre::new)
            .map_err(|_| PluginProblem::Exports)?;
        self.plugins.insert(
            location.to_string(),
            Loaded {
                metadata: metadata.clone(),
                plugin,
            },
        );
        Ok(metadata)
    }

    /// Returns whether a plugin is kept under `location`.
    #[must_use]
    pub fn is_loaded(&self, location: &str) -> bool {
        self.plugins.contains_key(location)
    }

    /// Calls `usage` of the plugin under `location` and checks what it returned.
    ///
    /// # Errors
    ///
    /// Returns the reason when the host cannot use the fields.
    pub fn usage(
        &self,
        location: &str,
        plugin_version: Option<u32>,
    ) -> Result<UsageInfo, UsageFailure> {
        let (mut store, plugin) = self
            .instance(location)
            .ok_or(UsageFailure::NotLoaded)?
            .ok_or(UsageFailure::Failed)?;
        let usage: UsageInfo = plugin
            .call_usage(&mut store, plugin_version)
            .map_err(|_| UsageFailure::Failed)?
            .map_err(
                |bindings::UsageError::IncompatiblePluginVersion| match plugin_version {
                    Some(_) => UsageFailure::Incompatible,
                    None => UsageFailure::Failed,
                },
            )?
            .into();
        check_usage(&usage, plugin_version).map_err(UsageFailure::Invalid)?;
        Ok(usage)
    }

    /// Calls `draw` of the plugin under `location` with the size of the frame, if there is
    /// one, and checks what it returned.
    ///
    /// # Errors
    ///
    /// Returns the reason when the host has no SVG to draw.
    pub fn draw(
        &self,
        location: &str,
        plugin_version: u32,
        arguments: &[Argument],
        frame: Option<FrameSize>,
    ) -> Result<Drawing, DrawFailure> {
        let (mut store, plugin) = self
            .instance(location)
            .ok_or(DrawFailure::NotLoaded)?
            .ok_or(DrawFailure::Failed)?;
        let arguments: Vec<bindings::Argument> = arguments.iter().map(Into::into).collect();
        let frame = frame.map(|frame| bindings::FrameSize {
            width: frame.width(),
            height: frame.height(),
        });
        let svg = plugin
            .call_draw(&mut store, plugin_version, &arguments, frame)
            .map_err(|_| DrawFailure::Failed)?
            .map_err(refusal)?;
        let checked = check_svg(&svg).map_err(DrawFailure::Svg)?;
        Ok(Drawing {
            svg,
            size: checked.size,
            amount: checked.amount,
        })
    }

    fn instance(&self, location: &str) -> Option<Option<(Store<StoreLimits>, DrawingFunction)>> {
        let loaded = self.plugins.get(location)?;
        let limits = StoreLimitsBuilder::new()
            .memory_size(limits::MEMORY_BYTES)
            .memories(1)
            .instances(INSTANCES)
            .tables(TABLES)
            .table_elements(TABLE_ELEMENTS)
            .build();
        let mut store = Store::new(&self.engine, limits);
        store.limiter(|limits| limits);
        store.set_hostcall_fuel(limits::MEMORY_BYTES);
        let instance = store
            .set_fuel(limits::FUEL)
            .and_then(|()| loaded.plugin.instantiate(&mut store))
            .ok()
            .map(|instance| (store, instance));
        Some(instance)
    }
}

fn refusal(error: bindings::DrawError) -> DrawFailure {
    match error {
        bindings::DrawError::IncompatiblePluginVersion => DrawFailure::Incompatible,
        bindings::DrawError::Invalid(errors) => {
            let fits = !errors.is_empty()
                && errors.len() <= limits::FIELDS
                && errors.iter().all(|error| {
                    error.name.len() <= limits::TEXT_BYTES
                        && error.message.len() <= limits::TEXTS
                        && error.message.iter().all(|text| {
                            text.language.len() <= limits::TEXT_BYTES
                                && text.text.len() <= limits::TEXT_BYTES
                        })
                });
            if fits {
                DrawFailure::Invalid(errors.into_iter().map(Into::into).collect())
            } else {
                DrawFailure::Failed
            }
        }
    }
}
