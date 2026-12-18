use crate::configuration::{
    RustProperties, configuration_object::ConfigurationObject,
    configuration_path::ConfigurationPath,
};
use serde_json::Value;
use std::error::Error;

#[derive(Debug)]
pub(crate) struct RustWorkspaceSettings {
    properties: RustProperties,
    members: Option<Vec<String>>,
}

impl RustWorkspaceSettings {
    pub(crate) fn parse(name: &str, value: &Value) -> Result<Self, Box<dyn Error>> {
        let mut supported = RustProperties::NAMES.to_vec();
        supported.push("members");

        let object = ConfigurationObject::parse(name, value, &supported, &["dependencies"])?;

        let members = match object.strings("members")? {
            Some(members) => Some(
                members
                    .into_iter()
                    .map(|member| ConfigurationPath::pattern(&object.property("members"), member))
                    .collect::<Result<Vec<_>, _>>()?,
            ),
            None => None,
        };

        Ok(Self {
            properties: RustProperties::parse(&object)?,
            members,
        })
    }

    pub(crate) fn properties(&self) -> &RustProperties {
        &self.properties
    }

    pub(crate) fn members(&self) -> Option<&Vec<String>> {
        self.members.as_ref()
    }
}
