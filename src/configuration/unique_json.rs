use crate::configuration::unique_json_visitor::UniqueJsonVisitor;
use serde::{Deserialize, Deserializer};
use serde_json::Value;

/// A JSON value whose objects cannot contain duplicate properties.
pub(crate) struct UniqueJson(Value);

impl UniqueJson {
    pub(crate) fn new(value: Value) -> Self {
        Self(value)
    }

    pub(crate) fn into_value(self) -> Value {
        self.0
    }
}

impl<'de> Deserialize<'de> for UniqueJson {
    fn deserialize<D: Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        deserializer.deserialize_any(UniqueJsonVisitor)
    }
}
