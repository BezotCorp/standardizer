use crate::rust_projects::{RustEdition, RustVersion};

/// Every rule relating Rust releases to what Cargo and Rust accept, in one
/// place: what a convention deduces and what a check verifies come from here.
pub(crate) struct RustCompatibility;

impl RustCompatibility {
    /// The first release understanding `key.workspace = true`.
    pub(crate) fn inheritance() -> RustVersion {
        RustVersion::new(1, 64)
    }

    /// The first release supporting `edition`.
    pub(crate) fn edition_requirement(edition: RustEdition) -> RustVersion {
        match edition {
            RustEdition::Edition2015 => RustVersion::new(1, 0),
            RustEdition::Edition2018 => RustVersion::new(1, 31),
            RustEdition::Edition2021 => RustVersion::new(1, 56),
            RustEdition::Edition2024 => RustVersion::new(1, 85),
        }
    }

    /// The newest edition every release from `minimum` supports.
    pub(crate) fn latest_edition(minimum: &RustVersion) -> RustEdition {
        RustEdition::ALL
            .into_iter()
            .rev()
            .find(|edition| Self::edition_requirement(*edition) <= *minimum)
            .unwrap_or(RustEdition::Edition2015)
    }

    /// The resolver Cargo associates with `edition`.
    pub(crate) fn resolver(edition: RustEdition) -> &'static str {
        match edition {
            RustEdition::Edition2015 | RustEdition::Edition2018 => "1",
            RustEdition::Edition2021 => "2",
            RustEdition::Edition2024 => "3",
        }
    }

    /// The first release whose Cargo accepts `resolver`, `None` for a value
    /// Cargo does not know.
    pub(crate) fn resolver_requirement(resolver: &str) -> Option<RustVersion> {
        match resolver {
            "1" => Some(RustVersion::new(1, 0)),
            "2" => Some(RustVersion::new(1, 51)),
            "3" => Some(RustVersion::new(1, 84)),
            _ => None,
        }
    }

    /// Whether the Cargo of every supported release reads inherited workspace
    /// properties. Without a declared minimum, no older release is supported.
    pub(crate) fn supports_inheritance(minimum: Option<&RustVersion>) -> bool {
        minimum.is_none_or(|minimum| *minimum >= Self::inheritance())
    }

    /// The resolver Cargo uses when a manifest does not write one: a virtual
    /// workspace uses the first one, a package the one of its edition.
    pub(crate) fn implicit_resolver(edition: Option<RustEdition>) -> &'static str {
        edition.map_or("1", Self::resolver)
    }
}
