use crate::configuration::{ConfigurationObject, DeletionPolicy};
use serde_json::Value;
use std::error::Error;

#[derive(Debug, Default)]
pub(crate) struct VersioningSettings {
    automatic_deletions: Option<DeletionPolicy>,
}

impl VersioningSettings {
    pub(crate) fn parse(value: &Value) -> Result<Self, Box<dyn Error>> {
        let object =
            ConfigurationObject::parse("versioning", value, &["automatic_deletions"], &[])?;

        Ok(Self {
            automatic_deletions: object.parsed(
                "automatic_deletions",
                DeletionPolicy::parse,
                DeletionPolicy::EXPECTED,
            )?,
        })
    }

    pub(crate) fn automatic_deletions(&self) -> Option<DeletionPolicy> {
        self.automatic_deletions
    }
}
