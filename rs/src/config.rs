//! The configuration holder.

use crate::{
    config_diff, process_yaml_dirs, ApconfError, ConfigDiff, ConfigMap,
};
use serde_json::Value;
use std::path::PathBuf;

/// What a deployer reports when it fails.
pub type DeployError = Box<dyn std::error::Error + Send + Sync>;

/// Changes a new configuration in place before it is validated.
pub type Preprocessor = Box<dyn Fn(&mut ConfigMap) + Send + Sync>;

/// Says whether a new configuration may replace the old one.  It
/// is given the new one, the old one and their difference.
pub type Validator = Box<
    dyn Fn(&ConfigMap, &ConfigMap, &ConfigDiff) -> bool + Send + Sync,
>;

/// Puts a new configuration into effect.  It is given the new one,
/// the old one and their difference.
pub type Deployer = Box<
    dyn Fn(
            &ConfigMap,
            &ConfigMap,
            &ConfigDiff,
        ) -> Result<(), DeployError>
        + Send
        + Sync,
>;

/// What [`Config::apply`] did.
#[derive(Debug)]
pub struct ApplyOutcome {
    /// False when a validator refused the configuration; the old
    /// one is then still in effect and no deployer ran.
    pub accepted: bool,
    /// What the deployers that failed reported.
    pub deploy_errors: Vec<DeployError>,
}

/// The profiles and functions a [`Config`] is made from.
pub struct ConfigBuilder {
    config: Config,
}

impl ConfigBuilder {
    /// The values the templates in the YAML files may name.
    pub fn template_params(mut self, params: Value) -> Self {
        self.config.template_params = params;
        self
    }

    pub fn preprocessor(
        mut self,
        f: impl Fn(&mut ConfigMap) + Send + Sync + 'static,
    ) -> Self {
        self.config.preprocessors.push(Box::new(f));
        self
    }

    pub fn validator(
        mut self,
        f: impl Fn(&ConfigMap, &ConfigMap, &ConfigDiff) -> bool
            + Send
            + Sync
            + 'static,
    ) -> Self {
        self.config.validators.push(Box::new(f));
        self
    }

    pub fn deployer(
        mut self,
        f: impl Fn(
                &ConfigMap,
                &ConfigMap,
                &ConfigDiff,
            ) -> Result<(), DeployError>
            + Send
            + Sync
            + 'static,
    ) -> Self {
        self.config.deployers.push(Box::new(f));
        self
    }

    /// With `stop`, the first deployer that fails ends the apply
    /// with an error; without, its error is collected and the
    /// others still run.
    pub fn raise_on_deployer_error(mut self, stop: bool) -> Self {
        self.config.raise_on_deployer_error = stop;
        self
    }

    /// Read the profiles and apply what they hold.
    pub fn load(mut self) -> Result<Config, ApconfError> {
        self.config.reload()?;
        Ok(self.config)
    }
}

/// The current configuration, and how a new one is taken in.
pub struct Config {
    config: ConfigMap,
    config_root: PathBuf,
    config_basenames: Vec<String>,
    template_params: Value,
    preprocessors: Vec<Preprocessor>,
    validators: Vec<Validator>,
    deployers: Vec<Deployer>,
    raise_on_deployer_error: bool,
}

impl Config {
    /// A configuration read from the directories `config_basenames`
    /// under `config_root`.
    pub fn builder(
        config_root: impl Into<PathBuf>,
        config_basenames: &[&str],
    ) -> ConfigBuilder {
        ConfigBuilder {
            config: Config {
                config: ConfigMap::new(),
                config_root: config_root.into(),
                config_basenames: config_basenames
                    .iter()
                    .map(|name| name.to_string())
                    .collect(),
                template_params: Value::Object(ConfigMap::new()),
                preprocessors: Vec::new(),
                validators: Vec::new(),
                deployers: Vec::new(),
                raise_on_deployer_error: false,
            },
        }
    }

    /// The configuration in effect: the `Config` documents by name.
    pub fn config(&self) -> &ConfigMap {
        &self.config
    }

    /// Add a deployer to a loaded configuration: it runs at each
    /// later apply, not for the configuration already in effect,
    /// which its owner reads from [`Config::config`].
    pub fn add_deployer(
        &mut self,
        f: impl Fn(
                &ConfigMap,
                &ConfigMap,
                &ConfigDiff,
            ) -> Result<(), DeployError>
            + Send
            + Sync
            + 'static,
    ) {
        self.deployers.push(Box::new(f));
    }

    /// Read the YAML files again and apply the result.
    pub fn reload(&mut self) -> Result<ApplyOutcome, ApconfError> {
        let mut dirs = Vec::new();
        for name in &self.config_basenames {
            let dir = self.config_root.join(name);
            if !dir.is_dir() {
                return Err(ApconfError::MissingDir(dir));
            }
            dirs.push(dir);
        }
        let mut all = process_yaml_dirs(&dirs, &self.template_params)?;
        match all.shift_remove("Config") {
            Some(Value::Object(config)) => self.apply(config),
            _ => Err(ApconfError::MissingKind("Config")),
        }
    }

    /// Take a new configuration in: the preprocessors change it,
    /// the validators judge it, the deployers put it into effect,
    /// and it becomes the configuration.  The difference the
    /// validators and deployers get is taken before preprocessing.
    pub fn apply(
        &mut self,
        mut config: ConfigMap,
    ) -> Result<ApplyOutcome, ApconfError> {
        let diff = config_diff(&config, &self.config);
        for preprocess in &self.preprocessors {
            preprocess(&mut config);
        }
        let accepted = self
            .validators
            .iter()
            .all(|valid| valid(&config, &self.config, &diff));
        let mut deploy_errors = Vec::new();
        if !accepted {
            return Ok(ApplyOutcome {
                accepted,
                deploy_errors,
            });
        }
        for deploy in &self.deployers {
            if let Err(err) = deploy(&config, &self.config, &diff) {
                if self.raise_on_deployer_error {
                    return Err(ApconfError::Deploy(err));
                }
                deploy_errors.push(err);
            }
        }
        self.config = config;
        Ok(ApplyOutcome {
            accepted,
            deploy_errors,
        })
    }
}
