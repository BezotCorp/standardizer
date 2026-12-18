use crate::configuration::DeletionPolicy;
use serde_json::Value;
use std::error::Error;

#[derive(Debug, Default)]
pub(crate) struct VersioningSettings {
    automatic_deletions: Option<DeletionPolicy>,
}

impl VersioningSettings {
    pub(crate) fn parse(value: &Value) -> Result<Self, Box<dyn Error>> {
        let object = value
            .as_object()
            .ok_or("'versioning' must be a JSON object")?;

        for key in object.keys() {
            if key != "automatic_deletions" {
                return Err(format!("unknown configuration property 'versioning.{key}'").into());
            }
        }

        let automatic_deletions = object
            .get("automatic_deletions")
            .map(|value| {
                value.as_str().and_then(DeletionPolicy::parse).ok_or_else(|| {
                    format!(
                        "invalid value {value} for 'versioning.automatic_deletions': expected \"never\", \"only_deletions_remaining\" or \"always\""
                    )
                })
            })
            .transpose()?;

        Ok(Self {
            automatic_deletions,
        })
    }

    pub(crate) fn automatic_deletions(&self) -> Option<DeletionPolicy> {
        self.automatic_deletions
    }
}
