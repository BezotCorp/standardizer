use crate::configuration::versioning_settings::VersioningSettings;
use serde_json::Value;
use std::{error::Error, fs, io::ErrorKind, path::Path};

#[derive(Debug, Default)]
pub(in crate::configuration) struct Settings {
    versioning: VersioningSettings,
}

impl Settings {
    pub(in crate::configuration) fn load(path: &Path) -> Result<Self, Box<dyn Error>> {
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
        let value: Value = serde_json::from_str(content)?;

        let object = value
            .as_object()
            .ok_or("configuration must be a JSON object")?;

        for key in object.keys() {
            if key != "versioning" {
                return Err(format!("unknown configuration property '{key}'").into());
            }
        }

        let versioning = match object.get("versioning") {
            Some(value) => VersioningSettings::parse(value)?,
            None => VersioningSettings::default(),
        };

        Ok(Self { versioning })
    }

    pub(in crate::configuration) fn versioning(&self) -> &VersioningSettings {
        &self.versioning
    }
}
