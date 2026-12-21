use serde_json::{Map, Value};
use std::error::Error;

/// A JSON object whose properties are all known to Standardizer.
pub(crate) struct ConfigurationObject<'a> {
    name: String,
    object: &'a Map<String, Value>,
}

impl<'a> ConfigurationObject<'a> {
    /// `name` is the dotted name of the object, empty for the document root.
    /// `planned` lists properties that are reserved but not implemented.
    pub(crate) fn parse(
        name: &str,
        value: &'a Value,
        supported: &[&str],
        planned: &[&str],
    ) -> Result<Self, Box<dyn Error>> {
        let object = value.as_object().ok_or_else(|| {
            if name.is_empty() {
                "configuration must be a JSON object".to_owned()
            } else {
                format!("'{name}' must be a JSON object")
            }
        })?;

        let parsed = Self {
            name: name.to_owned(),
            object,
        };

        for key in object.keys() {
            if planned.contains(&key.as_str()) {
                return Err(format!(
                    "configuration property '{}' is not supported yet",
                    parsed.property(key)
                )
                .into());
            }

            if !supported.contains(&key.as_str()) {
                return Err(
                    format!("unknown configuration property '{}'", parsed.property(key)).into(),
                );
            }
        }

        Ok(parsed)
    }

    pub(crate) fn property(&self, key: &str) -> String {
        if self.name.is_empty() {
            key.to_owned()
        } else {
            format!("{}.{key}", self.name)
        }
    }

    pub(crate) fn get(&self, key: &str) -> Option<&'a Value> {
        self.object.get(key)
    }

    /// The string property `key`, interpreted by `parse`.
    /// `expected` describes the accepted values for the error message.
    pub(crate) fn parsed<T>(
        &self,
        key: &str,
        parse: impl Fn(&str) -> Option<T>,
        expected: &str,
    ) -> Result<Option<T>, Box<dyn Error>> {
        match self.get(key) {
            None => Ok(None),
            Some(value) => value.as_str().and_then(parse).map(Some).ok_or_else(|| {
                format!(
                    "invalid value {value} for '{}': expected {expected}",
                    self.property(key)
                )
                .into()
            }),
        }
    }

    pub(crate) fn string(
        &self,
        key: &str,
        valid: impl Fn(&str) -> bool,
        expected: &str,
    ) -> Result<Option<String>, Box<dyn Error>> {
        self.parsed(
            key,
            |value| valid(value).then(|| value.to_owned()),
            expected,
        )
    }

    pub(crate) fn strings(&self, key: &str) -> Result<Option<Vec<&'a str>>, Box<dyn Error>> {
        let Some(value) = self.get(key) else {
            return Ok(None);
        };

        let invalid = || format!("'{}' must be an array of strings", self.property(key));

        value
            .as_array()
            .ok_or_else(invalid)?
            .iter()
            .map(|item| item.as_str().ok_or_else(|| invalid().into()))
            .collect::<Result<Vec<_>, Box<dyn Error>>>()
            .map(Some)
    }

    pub(crate) fn entries(&self, key: &str) -> Result<Vec<(&'a str, &'a Value)>, Box<dyn Error>> {
        let Some(value) = self.get(key) else {
            return Ok(Vec::new());
        };

        Ok(value
            .as_object()
            .ok_or_else(|| format!("'{}' must be a JSON object", self.property(key)))?
            .iter()
            .map(|(key, value)| (key.as_str(), value))
            .collect())
    }
}
