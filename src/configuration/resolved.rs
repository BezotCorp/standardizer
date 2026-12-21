use crate::configuration::{Authority, Scope};
use std::fmt;

/// A convention value together with the place it was declared, and whether it
/// is deduced from the declared value rather than written itself.
#[derive(Clone, Debug)]
pub(crate) struct Resolved<T> {
    value: T,
    authority: Authority,
    scope: Scope,
    deduced: bool,
}

impl<T> Resolved<T> {
    pub(crate) fn new(value: T, authority: Authority, scope: Scope) -> Self {
        Self {
            value,
            authority,
            scope,
            deduced: false,
        }
    }

    /// A value deduced from this one, with the same origin.
    pub(crate) fn deduce<U>(&self, value: U) -> Resolved<U> {
        Resolved {
            value,
            authority: self.authority,
            scope: self.scope.clone(),
            deduced: true,
        }
    }

    /// The same convention, expressed differently.
    pub(crate) fn map<U>(&self, convert: impl FnOnce(&T) -> U) -> Resolved<U> {
        Resolved {
            value: convert(&self.value),
            authority: self.authority,
            scope: self.scope.clone(),
            deduced: self.deduced,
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
        )?;

        if self.deduced {
            formatter.write_str(", deduced")?;
        }

        Ok(())
    }
}
