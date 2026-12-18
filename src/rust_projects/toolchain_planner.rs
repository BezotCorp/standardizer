use crate::{
    configuration::{Authority, RustProperties},
    native_correction::NativeCorrection,
    project_file::RepositoryPath,
    rust_projects::{CargoTopology, RustResolution, ToolchainFile},
};
use std::{
    collections::{BTreeMap, BTreeSet},
    error::Error,
    path::{Path, PathBuf},
};

pub(crate) struct ToolchainPlanner;

impl ToolchainPlanner {
    pub(crate) fn plan(
        resolution: &RustResolution<'_>,
        topology: &CargoTopology,
        files: &BTreeMap<PathBuf, String>,
        administered: &mut BTreeSet<PathBuf>,
    ) -> Result<Vec<NativeCorrection>, Box<dyn Error>> {
        let mut corrections = Vec::new();
        let mut channels: BTreeMap<PathBuf, Option<String>> = BTreeMap::new();
        let mut authorities: BTreeMap<PathBuf, Authority> = BTreeMap::new();

        for (path, content) in files {
            let directory = path.parent().unwrap_or(Path::new(""));
            let legacy = path.ends_with(ToolchainFile::LEGACY_NAME);
            let context =
                |error| format!("cannot parse {}: {error}", RepositoryPath::display(path));
            let desired = resolution.directory_property(directory, RustProperties::toolchain);

            let current = match ToolchainFile::channel(content, legacy) {
                Ok(current) => current,
                Err(error) if desired.is_some() => return Err(context(error).into()),
                Err(_) => {
                    // Without an applicable convention, Rustup remains
                    // responsible for interpreting its native configuration.
                    channels.entry(directory.to_path_buf()).or_insert(None);
                    continue;
                }
            };

            if desired
                .as_ref()
                .is_some_and(|desired| desired.authority() == Authority::Team)
            {
                administered.insert(path.clone());
            }

            // Rustup reads the legacy file first, which sorts first here too.
            if !channels.contains_key(directory)
                && let Some(desired) = &desired
            {
                authorities.insert(directory.to_path_buf(), desired.authority());
            }

            channels.entry(directory.to_path_buf()).or_insert_with(|| {
                desired
                    .as_ref()
                    .map(|desired| desired.value().clone())
                    .or_else(|| current.clone())
            });

            if let Some(desired) = desired
                && current.as_ref() != Some(desired.value())
            {
                corrections.push(NativeCorrection::new(
                    path.clone(),
                    Some(content.clone()),
                    ToolchainFile::with_channel(content, legacy, desired.value())
                        .map_err(context)?,
                    vec![format!(
                        "toolchain must be \"{}\" ({desired})",
                        desired.value()
                    )],
                ));
            }
        }

        let targets: BTreeSet<(usize, &PathBuf)> = topology
            .packages()
            .keys()
            .chain(topology.workspaces().keys())
            .map(|directory| (directory.components().count(), directory))
            .collect();

        for (_, directory) in targets {
            let Some(desired) = resolution.property(directory, RustProperties::toolchain) else {
                continue;
            };

            let effective = directory
                .ancestors()
                .find_map(|ancestor| channels.get(ancestor).map(|channel| (ancestor, channel)));

            if effective.is_some_and(|(anchor, channel)| {
                channel.as_ref() == Some(desired.value())
                    && (desired.authority() != Authority::Team
                        || authorities
                            .get(anchor)
                            .is_some_and(|authority| *authority <= desired.authority()))
            }) {
                continue;
            }

            // Prefer the directory where the convention is declared.
            let declared = desired.scope().directory().to_path_buf();
            let shared = !channels.contains_key(&declared)
                && resolution
                    .property(&declared, RustProperties::toolchain)
                    .is_some_and(|value| {
                        value.value() == desired.value() && value.authority() == desired.authority()
                    });
            let anchor = if shared { declared } else { directory.clone() };

            let path = anchor.join(ToolchainFile::PREFERRED_NAME);

            if desired.authority() == Authority::Team {
                administered.insert(path.clone());
            }

            corrections.push(NativeCorrection::new(
                path,
                None,
                ToolchainFile::create(desired.value())?,
                vec![format!(
                    "toolchain must be \"{}\" ({desired})",
                    desired.value()
                )],
            ));
            authorities.insert(anchor.clone(), desired.authority());
            channels.insert(anchor, Some(desired.value().clone()));
        }

        Ok(corrections)
    }
}
