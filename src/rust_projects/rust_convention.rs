use crate::{
    configuration::{RepositoryConfiguration, Resolved, RustProperties, Scope},
    rust_projects::{RustCompatibility, RustEdition, RustVersion},
};
use std::error::Error;

/// The Rust conventions governing one directory: those declared, from the most
/// specific scope, and those deduced from them.
///
/// A release given as `version` selects the toolchain and, unless `min_version`
/// says otherwise, is also the minimum supported release. The edition, unless
/// declared, is the newest one the minimum supports, and the resolver follows
/// the edition. A channel such as `stable` moves: it yields no minimum, so
/// neither an edition nor a resolver is deduced from it.
#[derive(Clone, Debug, Default)]
pub(crate) struct RustConvention {
    toolchain: Option<Resolved<String>>,
    min_version: Option<Resolved<RustVersion>>,
    edition: Option<Resolved<RustEdition>>,
}

impl RustConvention {
    /// Every property is resolved on its own, then deduced.
    pub(crate) fn resolve(configuration: &RepositoryConfiguration, scopes: &[Scope]) -> Self {
        let toolchain = configuration.rust_property(scopes, RustProperties::version);
        let min_version = configuration
            .rust_property(scopes, RustProperties::min_version)
            .or_else(|| {
                let toolchain = toolchain.as_ref()?;

                RustVersion::of_toolchain(toolchain.value())
                    .map(|release| toolchain.deduce(release))
            });
        let edition = configuration
            .rust_property(scopes, RustProperties::edition)
            .or_else(|| {
                let minimum = min_version.as_ref()?;

                Some(minimum.deduce(RustCompatibility::latest_edition(minimum.value())))
            });

        Self {
            toolchain,
            min_version,
            edition,
        }
    }

    /// Whether any convention applies.
    pub(crate) fn is_declared(&self) -> bool {
        self.toolchain.is_some() || self.min_version.is_some() || self.edition.is_some()
    }

    /// The toolchain to select: a release or a channel.
    pub(crate) fn toolchain(&self) -> Option<&Resolved<String>> {
        self.toolchain.as_ref()
    }

    pub(crate) fn min_version(&self) -> Option<&Resolved<RustVersion>> {
        self.min_version.as_ref()
    }

    pub(crate) fn edition(&self) -> Option<&Resolved<RustEdition>> {
        self.edition.as_ref()
    }

    /// The resolver of the edition, always accepted by the minimum release
    /// since the minimum supports the edition.
    pub(crate) fn resolver(&self) -> Option<Resolved<&'static str>> {
        self.edition
            .as_ref()
            .map(|edition| edition.deduce(RustCompatibility::resolver(*edition.value())))
    }

    /// Whether the conventions agree with each other. `name` designates the
    /// directory they govern.
    pub(crate) fn validate(&self, name: &str) -> Result<(), Box<dyn Error>> {
        if let (Some(minimum), Some(toolchain)) = (&self.min_version, &self.toolchain)
            && minimum.value().exceeds_toolchain(toolchain.value())
        {
            return Err(format!(
                "{name}: min_version {} ({minimum}) is newer than version {} ({toolchain})",
                minimum.value(),
                toolchain.value()
            )
            .into());
        }

        let Some(edition) = &self.edition else {
            return Ok(());
        };
        let required = RustCompatibility::edition_requirement(*edition.value());

        if let Some(minimum) = &self.min_version
            && *minimum.value() < required
        {
            return Err(format!(
                "{name}: edition {} ({edition}) requires Rust {required}, but min_version is {} ({minimum})",
                edition.value(),
                minimum.value()
            )
            .into());
        }

        if let Some(toolchain) = &self.toolchain
            && required.exceeds_toolchain(toolchain.value())
        {
            return Err(format!(
                "{name}: edition {} ({edition}) requires Rust {required}, but version is {} ({toolchain})",
                edition.value(),
                toolchain.value()
            )
            .into());
        }

        Ok(())
    }
}
