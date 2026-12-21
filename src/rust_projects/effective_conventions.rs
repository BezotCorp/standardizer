use crate::{
    configuration::RepositoryConfiguration,
    project_files::RepositoryPath,
    rust_projects::{
        CargoTopology, RustCompatibility, RustContext, RustEdition, RustResolution, RustVersion,
        TomlProperty,
    },
};
use std::{
    collections::BTreeMap,
    error::Error,
    path::{Path, PathBuf},
};

/// Checks the values packages will actually have once corrected, governed,
/// native, inherited or implicit, against the releases that build them. A
/// governed value is never published when its compatibility cannot be
/// verified.
pub(crate) struct EffectiveConventions;

impl EffectiveConventions {
    /// `topology` holds the planned, not yet written, manifests.
    pub(crate) fn validate(
        root: &Path,
        configuration: &RepositoryConfiguration,
        topology: &CargoTopology,
    ) -> Result<(), Box<dyn Error>> {
        let resolution = RustResolution::new(configuration, topology);
        let mut installed: BTreeMap<(Option<String>, Option<PathBuf>), Option<RustVersion>> =
            BTreeMap::new();

        let virtual_roots = topology
            .workspaces()
            .keys()
            .filter(|path| !topology.packages().contains_key(*path));

        for directory in topology.packages().keys().chain(virtual_roots) {
            let package = topology.packages().get(directory);
            let workspace = package
                .filter(|package| package.member())
                .and_then(|package| package.owner())
                .unwrap_or(directory);
            let convention = if package.is_some() {
                resolution.convention(directory)
            } else {
                resolution.workspace_convention(directory)
            };

            // Without a convention, Cargo alone judges the project.
            if !convention.is_declared()
                && !resolution.convention(workspace).is_declared()
                && !resolution.workspace_convention(workspace).is_declared()
            {
                continue;
            }

            let name = RepositoryPath::display(directory);
            convention.validate(&name)?;

            let edition = if package.is_none() {
                convention
                    .edition()
                    .map_or("2015", |edition| edition.value().as_str())
            } else {
                resolution.native_edition(directory).ok_or_else(|| {
                    format!("{name}: cannot determine its edition to verify the conventions")
                })?
            };
            let edition = RustEdition::parse(edition).ok_or_else(|| {
                format!("{name}: unknown edition {edition}, its compatibility cannot be verified")
            })?;
            let minimum = match resolution.native_rust_version(directory) {
                Some(version) => Some(RustVersion::parse(version).ok_or_else(|| {
                    format!("{name}: rust-version \"{version}\" is not a valid version")
                })?),
                None if package.is_none() => {
                    convention.min_version().map(|value| value.value().clone())
                }
                None if Self::writes_rust_version(topology, directory) => {
                    return Err(format!("{name}: cannot determine its rust-version").into());
                }
                None => None,
            };
            let resolver = Self::resolver(topology, &resolution, workspace)?;
            let origin = |what: &str| match what {
                "edition" => convention.edition().map_or_else(
                    || "native Cargo manifest".to_owned(),
                    |edition| edition.provenance(),
                ),
                _ => convention.min_version().map_or_else(
                    || "native Cargo manifest".to_owned(),
                    |version| version.provenance(),
                ),
            };

            let mut requirements = vec![(
                RustCompatibility::edition_requirement(edition),
                format!("edition {edition} ({})", origin("edition")),
            )];

            if let Some(resolver) = &resolver {
                let required = RustCompatibility::resolver_requirement(resolver).ok_or_else(|| {
                    format!(
                        "{name}: unknown resolver \"{resolver}\" of workspace {}, its compatibility cannot be verified",
                        RepositoryPath::display(workspace)
                    )
                })?;

                requirements.push((
                    required,
                    format!(
                        "resolver \"{resolver}\" of workspace {}",
                        RepositoryPath::display(workspace)
                    ),
                ));
            }

            if let Some(minimum) = &minimum {
                for (required, what) in &requirements {
                    if minimum < required {
                        return Err(format!(
                            "{name}: {what} requires Rust {required}, but rust-version is {minimum} ({})",
                            origin("rust-version")
                        )
                        .into());
                    }
                }

                requirements.push((
                    minimum.clone(),
                    format!("rust-version {minimum} ({})", origin("rust-version")),
                ));
            }

            let selected = convention
                .toolchain()
                .map(|toolchain| toolchain.value().clone());
            let toolchain_origin = convention.toolchain().map_or_else(
                || "native Rustup selection".to_owned(),
                |toolchain| toolchain.provenance(),
            );

            // Native Rustup selection may differ between directories.
            let version = installed
                .entry((
                    selected.clone(),
                    selected.is_none().then(|| directory.clone()),
                ))
                .or_insert_with(|| {
                    RustContext::new(root.join(directory), selected.clone(), None).rust_version()
                });

            for (required, what) in &requirements {
                let older = match (&version, &selected) {
                    (Some(version), _) => version < required,
                    (None, Some(selected)) => required.exceeds_toolchain(selected),
                    (None, None) => false,
                };

                if older {
                    return Err(format!(
                        "{name}: toolchain {} ({toolchain_origin}) does not support {what}, which requires Rust {required}",
                        selected.as_deref().unwrap_or("native")
                    )
                    .into());
                }
            }
        }

        Ok(())
    }

    /// The resolver Cargo will use for the workspace rooted in `directory`.
    fn resolver(
        topology: &CargoTopology,
        resolution: &RustResolution<'_>,
        directory: &Path,
    ) -> Result<Option<String>, Box<dyn Error>> {
        let Some(document) = topology
            .manifest(directory)
            .and_then(|manifest| manifest.document())
        else {
            return Ok(None);
        };

        for path in [["workspace", "resolver"], ["package", "resolver"]] {
            if let Some(item) = TomlProperty::item(document, &path) {
                return item
                    .as_str()
                    .map(|resolver| Some(resolver.to_owned()))
                    .ok_or_else(|| {
                        format!(
                            "{}: {} is not a string",
                            RepositoryPath::display(directory),
                            path.join(".")
                        )
                        .into()
                    });
            }
        }

        let edition = topology
            .packages()
            .contains_key(directory)
            .then(|| {
                resolution
                    .native_edition(directory)
                    .and_then(RustEdition::parse)
            })
            .flatten();

        Ok(Some(
            RustCompatibility::implicit_resolver(edition).to_owned(),
        ))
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
}
