use crate::{
    configuration::ConfigurationObject,
    rust_projects::{RustEdition, RustVersion},
};
use std::error::Error;

/// Rust conventions that can be declared at every level. Everything else is
/// deduced from them.
#[derive(Debug, Default)]
pub(crate) struct RustProperties {
    version: Option<String>,
    min_version: Option<RustVersion>,
    edition: Option<RustEdition>,
}

impl RustProperties {
    pub(crate) const NAMES: [&str; 3] = ["version", "min_version", "edition"];

    pub(crate) fn parse(object: &ConfigurationObject<'_>) -> Result<Self, Box<dyn Error>> {
        Ok(Self {
            version: object.string(
                "version",
                Self::valid_toolchain,
                "a Rust release such as \"1.85.0\" or a channel such as \"stable\"",
            )?,
            min_version: object.parsed(
                "min_version",
                RustVersion::of_toolchain,
                "a Rust release such as \"1.80\" or \"1.80.0\"",
            )?,
            edition: object.parsed("edition", RustEdition::parse, RustEdition::EXPECTED)?,
        })
    }

    /// Whether at least one convention is written.
    pub(crate) fn declared(&self) -> bool {
        self.version.is_some() || self.min_version.is_some() || self.edition.is_some()
    }

    /// The toolchain: a release, or a channel such as `stable`.
    pub(crate) fn version(&self) -> Option<&String> {
        self.version.as_ref()
    }

    pub(crate) fn min_version(&self) -> Option<&RustVersion> {
        self.min_version.as_ref()
    }

    pub(crate) fn edition(&self) -> Option<&RustEdition> {
        self.edition.as_ref()
    }

    /// A name Rustup accepts for a toolchain.
    fn valid_toolchain(value: &str) -> bool {
        value
            .bytes()
            .next()
            .is_some_and(|first| first.is_ascii_alphanumeric())
            && value
                .bytes()
                .all(|byte| byte.is_ascii_alphanumeric() || b"._+-".contains(&byte))
    }
}
