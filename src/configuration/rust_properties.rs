use crate::{configuration::ConfigurationObject, rust_projects::RustVersion};
use std::error::Error;

/// Rust conventions that can be declared at every level.
#[derive(Debug, Default)]
pub(crate) struct RustProperties {
    edition: Option<String>,
    toolchain: Option<String>,
    rust_version: Option<String>,
    resolver: Option<String>,
}

impl RustProperties {
    pub(crate) const NAMES: [&str; 4] = ["edition", "toolchain", "rust_version", "resolver"];

    pub(crate) fn parse(object: &ConfigurationObject<'_>) -> Result<Self, Box<dyn Error>> {
        Ok(Self {
            edition: object.string(
                "edition",
                |value| matches!(value, "2015" | "2018" | "2021" | "2024"),
                "\"2015\", \"2018\", \"2021\" or \"2024\"",
            )?,
            toolchain: object.string(
                "toolchain",
                Self::valid_toolchain,
                "a Rustup toolchain name such as \"stable\" or \"1.85.0\"",
            )?,
            rust_version: object.string(
                "rust_version",
                Self::valid_rust_version,
                "a version such as \"1.85\" or \"1.85.0\"",
            )?,
            resolver: object.string(
                "resolver",
                |value| matches!(value, "1" | "2" | "3"),
                "\"1\", \"2\" or \"3\"",
            )?,
        })
    }

    /// Whether at least one convention is written.
    pub(crate) fn declared(&self) -> bool {
        [
            &self.edition,
            &self.toolchain,
            &self.rust_version,
            &self.resolver,
        ]
        .iter()
        .any(|property| property.is_some())
    }

    pub(crate) fn edition(&self) -> Option<&String> {
        self.edition.as_ref()
    }

    pub(crate) fn toolchain(&self) -> Option<&String> {
        self.toolchain.as_ref()
    }

    pub(crate) fn rust_version(&self) -> Option<&String> {
        self.rust_version.as_ref()
    }

    pub(crate) fn resolver(&self) -> Option<&String> {
        self.resolver.as_ref()
    }

    fn valid_toolchain(value: &str) -> bool {
        value
            .bytes()
            .next()
            .is_some_and(|first| first.is_ascii_alphanumeric())
            && value
                .bytes()
                .all(|byte| byte.is_ascii_alphanumeric() || b"._+-".contains(&byte))
    }

    fn valid_rust_version(value: &str) -> bool {
        value.contains('.') && RustVersion::parse(value).is_some()
    }
}
