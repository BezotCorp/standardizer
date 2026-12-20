use crate::configuration::{
    Authority, configuration_object::ConfigurationObject, rust_settings::RustSettings,
    unique_json::UniqueJson, versioning_settings::VersioningSettings,
};
use serde_json::Value;
use std::{error::Error, fs, io::ErrorKind, path::Path};

/// One configuration file, read with the schema of its authority.
#[derive(Debug, Default)]
pub(crate) struct Settings {
    versioning: VersioningSettings,
    rust: RustSettings,
}

impl Settings {
    /// The file of `authority` in the repository at `root`. A missing file is
    /// an empty configuration.
    pub(crate) fn load(root: &Path, authority: Authority) -> Result<Self, Box<dyn Error>> {
        let path = root.join(authority.path());
        let content = match fs::read_to_string(&path) {
            Ok(content) => content,
            Err(error) if error.kind() == ErrorKind::NotFound => {
                return Ok(Self::default());
            }
            Err(error) => return Err(error.into()),
        };

        Self::parse(&content, authority)
            .map_err(|error| format!("{}: {error}", path.display()).into())
    }

    /// The JSON text of a configuration file, its objects without duplicate
    /// properties.
    pub(crate) fn document(content: &str) -> Result<Value, Box<dyn Error>> {
        Ok(serde_json::from_str::<UniqueJson>(content)?.into_value())
    }

    pub(crate) fn parse(content: &str, authority: Authority) -> Result<Self, Box<dyn Error>> {
        Self::from_value(&Self::document(content)?, authority)
    }

    /// Validates `value` against the schema of `authority`.
    pub(crate) fn from_value(value: &Value, authority: Authority) -> Result<Self, Box<dyn Error>> {
        if let Some(object) = value.as_object()
            && let Some(key) = object.keys().find(|key| {
                Authority::Team.properties().contains(&key.as_str())
                    && !authority.properties().contains(&key.as_str())
            })
        {
            return Err(format!(
                "'{key}' cannot be declared in the {authority} configuration: it belongs to {}",
                Authority::Team.path()
            )
            .into());
        }

        let object =
            ConfigurationObject::parse("", value, authority.properties(), &["typescript"])?;

        let versioning = match object.get("versioning") {
            Some(value) => VersioningSettings::parse(value)?,
            None => VersioningSettings::default(),
        };

        let rust = match object.get("rust") {
            Some(value) => RustSettings::parse(value)?,
            None => RustSettings::default(),
        };

        Ok(Self { versioning, rust })
    }

    pub(crate) fn versioning(&self) -> &VersioningSettings {
        &self.versioning
    }

    pub(crate) fn rust(&self) -> &RustSettings {
        &self.rust
    }
}
