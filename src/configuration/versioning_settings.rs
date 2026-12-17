use crate::configuration::DeletionPolicy;
use serde_json::Value;
use std::error::Error;

#[derive(Debug, Default)]
pub(in crate::configuration) struct VersioningSettings {
    automatic_deletions: Option<DeletionPolicy>,
}

impl VersioningSettings {
    pub(in crate::configuration) fn parse(value: &Value) -> Result<Self, Box<dyn Error>> {
        let object = value
            .as_object()
            .ok_or("'versioning' must be a JSON object")?;

        for key in object.keys() {
            if key != "automatic_deletions" {
                return Err(format!("unknown configuration property 'versioning.{key}'").into());
            }
        }

        let automatic_deletions = match object.get("automatic_deletions") {
            None => None,
            Some(Value::String(value)) if value == "never" => Some(DeletionPolicy::Never),
            Some(Value::String(value)) if value == "only_deletions_remaining" => {
                Some(DeletionPolicy::OnlyDeletionsRemaining)
            }
            Some(Value::String(value)) if value == "always" => Some(DeletionPolicy::Always),
            Some(value) => {
                return Err(format!(
                    "invalid value {value} for 'versioning.automatic_deletions': expected \"never\", \"only_deletions_remaining\" or \"always\""
                ).into());
            }
        };

        Ok(Self {
            automatic_deletions,
        })
    }

    pub(in crate::configuration) fn automatic_deletions(&self) -> Option<DeletionPolicy> {
        self.automatic_deletions
    }
}
