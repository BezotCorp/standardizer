use crate::configuration::{Authority, Scope};
use std::fmt;

/// A convention value together with the place it was declared.
#[derive(Clone, Debug)]
pub(crate) struct Resolved<T> {
    value: T,
    authority: Authority,
    scope: Scope,
}

impl<T> Resolved<T> {
    pub(crate) fn new(value: T, authority: Authority, scope: Scope) -> Self {
        Self {
            value,
            authority,
            scope,
        }
    }

    pub(crate) fn value(&self) -> &T {
        &self.value
    }

    pub(crate) fn authority(&self) -> Authority {
        self.authority
    }

    pub(crate) fn scope(&self) -> &Scope {
        &self.scope
    }

    pub(crate) fn provenance(&self) -> String {
        self.to_string()
    }
}

impl<T> fmt::Display for Resolved<T> {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(
            formatter,
            "{} configuration, {}",
            self.authority, self.scope
        )
    }
}
