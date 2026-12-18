use std::{error::Error, path::Path};

use crate::{
    configuration::{RepositoryConfiguration, Resolved, RustProperties},
    project_files::RepositoryPath,
    rust_projects::{CargoTopology, RustContext, RustResolution, RustVersion, TomlProperty},
};

/// Checks the conventions packages will actually have once corrected, whether
/// administered, native, inherited or implicit.
pub(crate) struct EffectiveConventions;

impl EffectiveConventions {
    /// `topology` holds the planned, not yet written, manifests. An administered
    /// value is never published when its compatibility cannot be verified.
    pub(crate) fn validate(
        root: &Path,
        configuration: &RepositoryConfiguration,
        topology: &CargoTopology,
    ) -> Result<(), Box<dyn Error>> {
        let resolution = RustResolution::new(configuration, topology);
        let mut toolchain_versions = std::collections::BTreeMap::new();

        for directory in topology.packages().keys() {
            let edition_convention = resolution.property(directory, RustProperties::edition);
            let version_convention = resolution.property(directory, RustProperties::rust_version);
            let toolchain = resolution.property(directory, RustProperties::toolchain);

            // Without an administered value, Cargo alone judges the project.
            if edition_convention.is_none() && version_convention.is_none() && toolchain.is_none() {
                continue;
            }

            let name = RepositoryPath::display(directory);
            let edition = resolution.native_edition(directory).ok_or_else(|| {
                format!("{name}: cannot determine its edition to verify the conventions")
            })?;
            let required = match edition {
                "2015" => None,
                _ => Some(RustVersion::supporting_edition(edition).ok_or_else(|| {
                    format!(
                        "{name}: unknown edition {edition}, its compatibility cannot be verified"
                    )
                })?),
            };
            let version = resolution.native_rust_version(directory);
            let declared = version
                .map(|version| {
                    RustVersion::parse(version).ok_or_else(|| {
                        format!("{name}: rust-version \"{version}\" is not a valid version")
                    })
                })
                .transpose()?;

            if declared.is_none() && Self::writes_rust_version(topology, directory) {
                return Err(format!("{name}: cannot determine its rust-version").into());
            }

            let edition_origin = Self::origin(edition_convention.as_ref());

            if let (Some(required), Some(declared)) = (&required, &declared)
                && declared < required
            {
                return Err(format!(
                    "{name}: edition {edition} ({edition_origin}) is not supported by rust_version {} ({})",
                    version.unwrap_or_default(),
                    Self::origin(version_convention.as_ref()),
                )
                .into());
            }

            let selected = toolchain.as_ref().map(|value| value.value().clone());
            let context = RustContext::new(root.join(directory), selected.clone(), None);

            let key = (
                selected.clone(),
                selected.is_none().then(|| directory.clone()),
            );

            // Native Rustup selection may differ between project directories.
            let installed = toolchain_versions
                .entry(key)
                .or_insert_with(|| context.rust_version());

            let toolchain_name = selected.as_deref().unwrap_or("native");
            let toolchain_origin = toolchain.as_ref().map_or_else(
                || "native Rustup selection".to_owned(),
                Resolved::provenance,
            );

            let older_than = |minimum: &RustVersion| {
                installed.as_ref().map_or_else(
                    || {
                        selected
                            .as_deref()
                            .is_some_and(|channel| minimum.exceeds_channel(channel))
                    },
                    |installed| installed < minimum,
                )
            };

            if required.as_ref().is_some_and(older_than) {
                return Err(format!(
                    "{name}: toolchain {toolchain_name} ({toolchain_origin}) does not support edition {edition} ({edition_origin})"
                )
                .into());
            }

            if declared.as_ref().is_some_and(older_than) {
                return Err(format!(
                    "{name}: toolchain {toolchain_name} ({toolchain_origin}) is older than rust_version {} ({})",
                    version.unwrap_or_default(),
                    Self::origin(version_convention.as_ref()),
                )
                .into());
            }
        }

        Ok(())
    }

    /// Whether a `rust-version` is written but could not be read as a string.
    fn writes_rust_version(topology: &CargoTopology, directory: &Path) -> bool {
        topology
            .manifest(directory)
            .and_then(|manifest| manifest.document())
            .is_some_and(|document| {
                TomlProperty::item(document, &["package", "rust-version"]).is_some()
            })
    }

    fn origin(administered: Option<&Resolved<String>>) -> String {
        administered.map_or_else(|| "native Cargo manifest".to_owned(), Resolved::provenance)
    }
}
