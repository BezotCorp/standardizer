use crate::{
    configuration::Resolved,
    project_files::RepositoryPath,
    rust_projects::{CargoManifest, MemberPatterns},
};
use std::{
    collections::{BTreeMap, BTreeSet},
    error::Error,
    path::{Path, PathBuf},
};

pub(crate) struct CargoWorkspace {
    patterns: MemberPatterns,
    excluded: Vec<PathBuf>,
    declared_members: Option<Resolved<Vec<String>>>,
}

impl CargoWorkspace {
    /// The workspace `manifest` describes in `directory`. Its members are the
    /// `declared_members` when there are some, those the manifest writes if not.
    pub(crate) fn of(
        directory: &Path,
        manifest: &CargoManifest,
        declared_members: Option<Resolved<Vec<String>>>,
    ) -> Result<Self, Box<dyn Error>> {
        let patterns = MemberPatterns::new(
            directory,
            &declared_members
                .as_ref()
                .map(|members| members.value().clone())
                .unwrap_or_else(|| manifest.workspace_members()),
        )?;
        let excluded = manifest
            .workspace_exclude()
            .iter()
            .filter_map(|path| RepositoryPath::join(directory, path))
            .collect();

        Ok(Self {
            patterns,
            excluded,
            declared_members,
        })
    }

    pub(crate) fn declared_members(&self) -> Option<&Resolved<Vec<String>>> {
        self.declared_members.as_ref()
    }

    /// Cargo exclusions are literal path prefixes and do not override literal members.
    pub(crate) fn excludes(&self, package: &Path) -> bool {
        self.excluded
            .iter()
            .any(|excluded| package.starts_with(excluded))
            && !self
                .patterns
                .literals()
                .iter()
                .any(|literal| package.starts_with(literal))
    }

    pub(crate) fn contains(&self, package: &Path) -> bool {
        self.patterns.matches(package) && !self.excludes(package)
    }

    /// The packages Cargo makes members of this workspace, rooted in `directory`,
    /// because a member depends on them by path.
    ///
    /// As in Cargo, only dependencies inside the workspace directory count, and
    /// neither `exclude`d packages nor `[patch]` entries are followed.
    pub(crate) fn path_dependencies(
        &self,
        manifests: &BTreeMap<PathBuf, CargoManifest>,
        directory: &Path,
    ) -> BTreeSet<PathBuf> {
        let root = manifests.get(directory);
        let mut pending: Vec<PathBuf> = manifests
            .iter()
            .filter(|(member, manifest)| {
                manifest.has_package() && (*member == directory || self.contains(member))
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
                    && !self.excludes(&dependency)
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

    pub(crate) fn patterns(&self) -> &MemberPatterns {
        &self.patterns
    }

    pub(crate) fn remove_literal(&mut self, package: &Path) {
        self.patterns.remove_literal(package);
    }

    pub(crate) fn declare_members(&mut self, members: Resolved<Vec<String>>) {
        self.declared_members = Some(members);
    }

    pub(crate) fn exclude(&mut self, package: PathBuf) {
        self.excluded.push(package);
    }
}
