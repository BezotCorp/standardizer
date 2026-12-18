use crate::configuration::unique_json::UniqueJson;
use crate::configuration::{
    configuration_object::ConfigurationObject, rust_settings::RustSettings,
    versioning_settings::VersioningSettings,
};
use std::{error::Error, fs, io::ErrorKind, path::Path};

#[derive(Debug, Default)]
pub(crate) struct Settings {
    versioning: VersioningSettings,
    rust: RustSettings,
}

impl Settings {
    pub(crate) fn load(path: &Path) -> Result<Self, Box<dyn Error>> {
        let content = match fs::read_to_string(path) {
            Ok(content) => content,
            Err(error) if error.kind() == ErrorKind::NotFound => {
                return Ok(Self::default());
            }
            Err(error) => return Err(error.into()),
        };

        Self::parse(&content).map_err(|error| format!("{}: {error}", path.display()).into())
    }

    fn parse(content: &str) -> Result<Self, Box<dyn Error>> {
        let value = serde_json::from_str::<UniqueJson>(content)?.into_value();

        let object =
            ConfigurationObject::parse("", &value, &["versioning", "rust"], &["typescript"])?;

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
