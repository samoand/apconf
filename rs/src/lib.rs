//! Application configuration from YAML profiles.
//!
//! A profile is a directory of YAML files.  Each file is a Jinja2
//! template; each document in it names a `kind` and a
//! `metadata.name`.  [`Config`] reads the profiles it is given,
//! merges them, and hands every change to the functions registered
//! with it: preprocessors, validators and deployers.

mod config;
mod diff;
mod load;
mod preprocess;
mod yaml;

pub use config::{
    ApplyOutcome, Config, ConfigBuilder, DeployError, Deployer,
    Preprocessor, Validator,
};
pub use diff::{config_diff, ConfigDiff};
pub use preprocess::preprocessor;
pub use yaml::process_yaml_dirs;

use std::fmt;
use std::path::PathBuf;

/// The config tree: a JSON object.
pub type ConfigMap = serde_json::Map<String, serde_json::Value>;

/// Why a configuration could not be read or applied.
#[derive(Debug)]
pub enum ApconfError {
    /// A profile directory does not exist.
    MissingDir(PathBuf),
    /// A file or directory could not be read.
    Io(PathBuf, std::io::Error),
    /// A file's template could not be rendered.
    Template(PathBuf, String),
    /// A file's YAML could not be parsed.
    Yaml(PathBuf, String),
    /// Two documents give one key different values.
    Conflict(String),
    /// The profiles hold no document of this kind.
    MissingKind(&'static str),
    /// A deployer failed, and the config was told to stop at that.
    Deploy(DeployError),
}

impl fmt::Display for ApconfError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            ApconfError::MissingDir(dir) => write!(
                f,
                "Config directory {} does not exist.",
                dir.display()
            ),
            ApconfError::Io(path, err) => {
                write!(f, "{}: {err}", path.display())
            }
            ApconfError::Template(path, msg) => {
                write!(f, "{}: template: {msg}", path.display())
            }
            ApconfError::Yaml(path, msg) => {
                write!(f, "{}: yaml: {msg}", path.display())
            }
            ApconfError::Conflict(key) => write!(
                f,
                "Conflict in merging dictionaries at key: {key}"
            ),
            ApconfError::MissingKind(kind) => {
                write!(f, "no document of kind {kind}")
            }
            ApconfError::Deploy(err) => write!(f, "deployer: {err}"),
        }
    }
}

impl std::error::Error for ApconfError {}
