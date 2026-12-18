use crate::{
    project_file::RepositoryPath,
    rust_projects::{CargoManifest, CargoWorkspace},
};
use std::{
    collections::{BTreeMap, BTreeSet},
    path::{Path, PathBuf},
};

/// The packages Cargo makes members of a workspace because a member depends on
/// them by path.
pub(crate) struct PathDependencies;

impl PathDependencies {
    /// As in Cargo, only dependencies inside the workspace directory count, and
    /// neither `exclude`d packages nor `[patch]` entries are followed.
    pub(crate) fn of(
        manifests: &BTreeMap<PathBuf, CargoManifest>,
        directory: &Path,
        workspace: &CargoWorkspace,
    ) -> BTreeSet<PathBuf> {
        let root = manifests.get(directory);
        let mut pending: Vec<PathBuf> = manifests
            .iter()
            .filter(|(member, manifest)| {
                manifest.has_package() && (*member == directory || workspace.contains(member))
            })
            .map(|(member, _)| member.clone())
            .collect();
        let mut visited: BTreeSet<PathBuf> = pending.iter().cloned().collect();
        let mut reached = BTreeSet::new();

        while let Some(package) = pending.pop() {
            let Some(manifest) = manifests.get(&package) else {
                continue;
            };

            for (path, inherited) in manifest.path_dependencies(root) {
                let base = if inherited { directory } else { &package };
                let Some(dependency) = RepositoryPath::join(base, &path) else {
                    continue;
                };
                let eligible = dependency.starts_with(directory)
                    && !workspace.excludes(&dependency)
                    && manifests.get(&dependency).is_some_and(|manifest| {
                        manifest.has_package()
                            && !manifest.has_workspace()
                            && manifest.package_workspace().is_none()
                    });

                if eligible && visited.insert(dependency.clone()) {
                    pending.push(dependency.clone());
                    reached.insert(dependency);
                }
            }
        }

        reached
    }
}
