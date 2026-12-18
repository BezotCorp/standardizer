use crate::{
    configuration::{RepositoryConfiguration, Resolved},
    project_file::RepositoryPath,
    rust_projects::{
        CargoManifest, CargoPackage, CargoWorkspace, InheritedValues, MemberDirectories,
        MemberPatterns, PathDependencies, TomlProperty,
    },
    versioning_system::GitRepository,
};
use std::{
    collections::{BTreeMap, BTreeSet},
    error::Error,
    path::{Path, PathBuf},
};
use toml_edit::{Array, Item, Value};

/// Workspaces and packages of a repository, native files and declarations
/// combined. Every directory is relative to the repository root.
pub(crate) struct CargoTopology {
    manifests: BTreeMap<PathBuf, CargoManifest>,
    workspaces: BTreeMap<PathBuf, CargoWorkspace>,
    packages: BTreeMap<PathBuf, CargoPackage>,
}

impl CargoTopology {
    pub(crate) fn build(
        repository: &GitRepository,
        configuration: &RepositoryConfiguration,
        manifests: BTreeMap<PathBuf, CargoManifest>,
    ) -> Result<Self, Box<dyn Error>> {
        let mut topology = Self {
            manifests,
            workspaces: BTreeMap::new(),
            packages: BTreeMap::new(),
        };
        let strict = configuration.declares_rust();

        if strict {
            topology.validate_manifests()?;
            topology.declare_workspaces(repository, configuration)?;
        }

        topology.build_workspaces(configuration)?;
        let standalone = topology.standalone(configuration)?;

        let native_owners = if standalone.is_empty() {
            BTreeMap::new()
        } else {
            topology.native_owners()?
        };

        topology.detach_standalone(configuration, &standalone, &native_owners)?;
        topology.build_packages(&standalone, strict)?;

        if strict {
            topology.validate_declarations(repository, configuration)?;
        }

        Ok(topology)
    }

    pub(crate) fn manifests(&self) -> &BTreeMap<PathBuf, CargoManifest> {
        &self.manifests
    }

    pub(crate) fn manifest(&self, directory: &Path) -> Option<&CargoManifest> {
        self.manifests.get(directory)
    }

    pub(crate) fn manifest_mut(
        &mut self,
        directory: &Path,
    ) -> Result<&mut CargoManifest, Box<dyn Error>> {
        self.manifests.get_mut(directory).ok_or_else(|| {
            format!(
                "missing Cargo manifest in {}",
                RepositoryPath::display(directory)
            )
            .into()
        })
    }

    pub(crate) fn workspaces(&self) -> &BTreeMap<PathBuf, CargoWorkspace> {
        &self.workspaces
    }

    pub(crate) fn packages(&self) -> &BTreeMap<PathBuf, CargoPackage> {
        &self.packages
    }

    pub(crate) fn nearest_workspace(&self, directory: &Path) -> Option<&Path> {
        directory
            .ancestors()
            .find_map(|ancestor| self.workspaces.get_key_value(ancestor))
            .map(|(path, _)| path.as_path())
    }

    fn validate_manifests(&self) -> Result<(), Box<dyn Error>> {
        for (directory, manifest) in &self.manifests {
            if let Some(document) = manifest.document() {
                for property in ["members", "exclude"] {
                    if let Some(item) = TomlProperty::item(document, &["workspace", property])
                        && !item
                            .as_array()
                            .is_some_and(|array| array.iter().all(|value| value.as_str().is_some()))
                    {
                        return Err(format!(
                            "{}: workspace.{property} must be an array of strings",
                            RepositoryPath::display(&directory.join("Cargo.toml"))
                        )
                        .into());
                    }
                }
            }

            if let Some(error) = manifest.parse_error() {
                return Err(format!(
                    "cannot parse {}: {error}",
                    RepositoryPath::display(&directory.join("Cargo.toml"))
                )
                .into());
            }
        }

        Ok(())
    }

    fn declare_workspaces(
        &mut self,
        repository: &GitRepository,
        configuration: &RepositoryConfiguration,
    ) -> Result<(), Box<dyn Error>> {
        for directory in configuration.rust_workspaces() {
            if self.manifests.contains_key(&directory) {
                continue;
            }

            let name = RepositoryPath::display(&directory);

            if !repository.contains_directory(&directory)? {
                return Err(format!(
                    "declared workspace {name} is not a directory of this repository"
                )
                .into());
            }

            if configuration
                .rust_members(&directory)
                .is_none_or(|members| members.value().is_empty())
            {
                return Err(format!(
                    "cannot create Cargo.toml for workspace {name}: declare its members"
                )
                .into());
            }

            self.manifests.insert(directory, CargoManifest::absent());
        }

        Ok(())
    }

    fn build_workspaces(
        &mut self,
        configuration: &RepositoryConfiguration,
    ) -> Result<(), Box<dyn Error>> {
        let declared = configuration.rust_workspaces();

        for (directory, manifest) in &self.manifests {
            if !manifest.has_workspace() && !declared.contains(directory) {
                continue;
            }

            let members = configuration.rust_members(directory);

            if members.is_none() {
                for member in manifest.workspace_members() {
                    if RepositoryPath::join(directory, &member).is_none() {
                        eprintln!(
                            "standardizer: member \"{member}\" of workspace {} is outside the repository and is not administered",
                            RepositoryPath::display(directory)
                        );
                    }
                }
            }

            let patterns = MemberPatterns::new(
                directory,
                &members
                    .as_ref()
                    .map(|members| members.value().clone())
                    .unwrap_or_else(|| manifest.workspace_members()),
            )?;
            let excluded = manifest
                .workspace_exclude()
                .iter()
                .filter_map(|path| RepositoryPath::join(directory, path))
                .collect();

            self.workspaces.insert(
                directory.clone(),
                CargoWorkspace::new(patterns, excluded, members),
            );
        }

        Ok(())
    }

    /// Native ownership must be resolved before declarations change
    /// membership or remove the source of inherited values.
    fn native_owners(&self) -> Result<BTreeMap<PathBuf, BTreeSet<PathBuf>>, Box<dyn Error>> {
        let mut owners: BTreeMap<PathBuf, BTreeSet<PathBuf>> = BTreeMap::new();

        for (root, manifest) in &self.manifests {
            if !manifest.has_workspace() {
                continue;
            }

            let patterns = MemberPatterns::new(root, &manifest.workspace_members())?;
            let excluded = manifest
                .workspace_exclude()
                .iter()
                .filter_map(|path| RepositoryPath::join(root, path))
                .collect();
            let workspace = CargoWorkspace::new(patterns, excluded, None);
            let dependencies = PathDependencies::of(&self.manifests, root, &workspace);

            for (directory, package) in &self.manifests {
                if directory == root || !package.has_package() || package.has_workspace() {
                    continue;
                }

                if let Some(explicit) = package.package_workspace() {
                    if RepositoryPath::join(directory, explicit).as_ref() == Some(root) {
                        owners
                            .entry(directory.clone())
                            .or_default()
                            .insert(root.clone());
                    }

                    continue;
                }

                if workspace.contains(directory) || dependencies.contains(directory) {
                    owners
                        .entry(directory.clone())
                        .or_default()
                        .insert(root.clone());
                }
            }
        }

        Ok(owners)
    }

    fn containing_workspaces(&self, package: &Path) -> Vec<&PathBuf> {
        self.workspaces
            .iter()
            .filter(|(directory, workspace)| *directory != package && workspace.contains(package))
            .map(|(directory, _)| directory)
            .collect()
    }

    /// Standalone declarations that are not overridden by a workspace whose
    /// member declaration has more authority.
    fn standalone(
        &self,
        configuration: &RepositoryConfiguration,
    ) -> Result<BTreeSet<PathBuf>, Box<dyn Error>> {
        let mut standalone = BTreeSet::new();

        let Some(declared) = configuration.rust_standalone() else {
            return Ok(standalone);
        };

        for directory in declared.value() {
            let name = RepositoryPath::display(directory);
            let manifest = self.manifests.get(directory);

            if !manifest.is_some_and(|manifest| manifest.has_package() || manifest.has_workspace())
            {
                return Err(format!("standalone project {name} has no Cargo package").into());
            }

            let containing: Vec<_> = self
                .containing_workspaces(directory)
                .into_iter()
                .filter_map(|workspace| {
                    Some((workspace, self.workspaces[workspace].declared_members()?))
                })
                .collect();

            if let Some((workspace, _)) = containing
                .iter()
                .find(|(_, members)| members.authority() == declared.authority())
            {
                return Err(format!(
                    "contradictory membership: {name} is standalone but is a declared member of workspace {} ({declared})",
                    RepositoryPath::display(workspace)
                )
                .into());
            }

            if containing
                .iter()
                .any(|(_, members)| members.authority() < declared.authority())
            {
                continue;
            }

            standalone.insert(directory.clone());
        }

        Ok(standalone)
    }

    /// Rewrites the native memberships contradicting standalone declarations,
    /// without touching anything else of the workspaces.
    fn detach_standalone(
        &mut self,
        configuration: &RepositoryConfiguration,
        standalone: &BTreeSet<PathBuf>,
        native_owners: &BTreeMap<PathBuf, BTreeSet<PathBuf>>,
    ) -> Result<(), Box<dyn Error>> {
        let Some(declared) = configuration.rust_standalone() else {
            return Ok(());
        };
        let roots: Vec<PathBuf> = self.workspaces.keys().cloned().collect();

        let mut dependencies: BTreeMap<PathBuf, BTreeSet<PathBuf>> = self
            .workspaces
            .iter()
            .map(|(root, workspace)| {
                (
                    root.clone(),
                    PathDependencies::of(&self.manifests, root, workspace)
                        .into_iter()
                        .collect(),
                )
            })
            .collect();

        for directory in standalone {
            self.manifest_mut(directory)?
                .administer(declared.authority());

            let name = RepositoryPath::display(directory);
            let mut detaching = false;
            let mut changed_workspaces = BTreeSet::new();

            // What the package inherits comes from the workspace it belongs to.
            let mut source = self.manifests[directory]
                .package_workspace()
                .and_then(|workspace| RepositoryPath::join(directory, workspace));

            if self.manifests[directory].package_workspace().is_some() {
                if source.is_none() {
                    return Err(format!(
                        "cannot make {name} standalone: its native workspace is outside the repository"
                    ).into());
                }

                let manifest = self.manifest_mut(directory)?;

                TomlProperty::table(manifest.document_mut()?, &["package"])?.remove("workspace");
                manifest.add_reason(format!(
                    "'package.workspace' must be removed from a standalone project ({declared})"
                ));
                detaching = true;
            }

            for root in roots.iter().filter(|root| *root != directory) {
                let workspace = &self.workspaces[root];
                let literal = workspace.patterns().matches_literal(directory);
                let implicit = dependencies[root].contains(directory);
                let globbed =
                    workspace.patterns().matches_glob(directory) && !workspace.excludes(directory);

                if !(literal || implicit || globbed) {
                    if workspace.excludes(directory) {
                        self.manifest_mut(root)?.administer(declared.authority());
                    }

                    continue;
                }

                detaching = true;
                changed_workspaces.insert(root.clone());

                // Projected membership does not identify the original
                // source of inherited Cargo properties.

                if literal {
                    self.remove_member(root, directory, &declared)?;
                }

                if implicit || globbed {
                    self.exclude_member(root, directory, &declared)?;
                }
            }

            if source.is_none()
                && let Some(owners) = native_owners.get(directory)
            {
                if owners.len() != 1 {
                    return Err(format!(
                        "cannot make {name} standalone: ambiguous native workspace ownership"
                    )
                    .into());
                }

                source = owners.first().cloned();
                detaching = true;
            }

            if detaching && let Some(source) = source {
                InheritedValues::materialize(self, directory, &source, &declared)
                    .map_err(|error| format!("cannot make {name} standalone: {error}"))?;

                changed_workspaces.extend(roots.iter().cloned());
            }

            for root in changed_workspaces {
                dependencies.insert(
                    root.clone(),
                    PathDependencies::of(&self.manifests, &root, &self.workspaces[&root])
                        .into_iter()
                        .collect(),
                );
            }
        }

        Ok(())
    }

    fn remove_member(
        &mut self,
        root: &Path,
        directory: &Path,
        declared: &Resolved<Vec<PathBuf>>,
    ) -> Result<(), Box<dyn Error>> {
        self.manifest_mut(root)?.administer(declared.authority());

        let names =
            |member: &str| RepositoryPath::join(root, member).is_some_and(|path| path == directory);
        let workspace = self
            .workspaces
            .get_mut(root)
            .ok_or("missing Cargo workspace")?;

        workspace.remove_literal(directory);

        if let Some(members) = workspace.declared_members() {
            let remaining = members
                .value()
                .iter()
                .filter(|member| !names(member))
                .cloned()
                .collect();
            let members = Resolved::new(remaining, members.authority(), members.scope().clone());

            workspace.declare_members(members);

            // The declared list is written back by the planner.
            return Ok(());
        }

        let manifest = self.manifest_mut(root)?;
        let table = TomlProperty::table(manifest.document_mut()?, &["workspace"])?;

        if let Some(members) = table.get_mut("members").and_then(Item::as_array_mut) {
            members.retain(|value| !value.as_str().is_some_and(names));
            manifest.add_reason(format!(
                "{} must not be a member, being standalone ({declared})",
                RepositoryPath::display(directory)
            ));
        }

        Ok(())
    }

    fn exclude_member(
        &mut self,
        root: &Path,
        directory: &Path,
        declared: &Resolved<Vec<PathBuf>>,
    ) -> Result<(), Box<dyn Error>> {
        let name = RepositoryPath::display(directory);
        let workspace = self
            .workspaces
            .get_mut(root)
            .ok_or("missing Cargo workspace")?;

        if workspace.excludes(directory) {
            self.manifest_mut(root)?.administer(declared.authority());
            return Ok(());
        }

        workspace.exclude(directory.to_path_buf());

        // Cargo ignores `exclude` below a literal member or outside its root.
        let relative = directory.strip_prefix(root).ok();
        let Some(relative) = relative.filter(|_| workspace.excludes(directory)) else {
            return Err(format!(
                "cannot make {name} standalone: Cargo cannot exclude it from workspace {}",
                RepositoryPath::display(root)
            )
            .into());
        };
        let relative = RepositoryPath::display(relative);
        let manifest = self.manifest_mut(root)?;
        manifest.administer(declared.authority());

        let table = TomlProperty::table(manifest.document_mut()?, &["workspace"])?;

        if !table.contains_key("exclude") {
            table.insert("exclude", Item::Value(Value::Array(Array::new())));
        }

        table
            .get_mut("exclude")
            .and_then(Item::as_array_mut)
            .ok_or("'workspace.exclude' is not a TOML array")?
            .push(relative.as_str());

        manifest.add_reason(format!(
            "exclude must list {relative}, which is standalone ({declared})"
        ));

        Ok(())
    }

    fn build_packages(
        &mut self,
        standalone: &BTreeSet<PathBuf>,
        strict: bool,
    ) -> Result<(), Box<dyn Error>> {
        let mut dependencies: BTreeMap<PathBuf, PathBuf> = BTreeMap::new();

        for (root, workspace) in &self.workspaces {
            for package in PathDependencies::of(&self.manifests, root, workspace) {
                if let Some(previous) = dependencies.insert(package.clone(), root.clone())
                    && previous != *root
                    && strict
                    && !standalone.contains(&package)
                {
                    return Err(format!(
                        "contradictory membership: {} is a path dependency member of workspaces {} and {}",
                        RepositoryPath::display(&package),
                        RepositoryPath::display(&previous),
                        RepositoryPath::display(root)
                    )
                    .into());
                }
            }
        }

        let mut packages = BTreeMap::new();

        for (directory, manifest) in &self.manifests {
            if !manifest.has_package() {
                continue;
            }

            let name = RepositoryPath::display(directory);
            let containing = self.containing_workspaces(directory);

            let package = if self.workspaces.contains_key(directory) {
                CargoPackage::new(Some(directory.clone()), true, false)
            } else if standalone.contains(directory) {
                let nested = directory.ancestors().skip(1).any(|ancestor| {
                    self.workspaces
                        .get(ancestor)
                        .is_some_and(|workspace| !workspace.excludes(directory))
                });

                if nested {
                    CargoPackage::new(Some(directory.clone()), true, true)
                } else {
                    CargoPackage::new(None, false, false)
                }
            } else if let Some(workspace) = manifest.package_workspace() {
                let owner = RepositoryPath::join(directory, workspace)
                    .filter(|owner| self.workspaces.contains_key(owner));

                if owner.is_none() && strict {
                    return Err(
                        format!("{name}: 'package.workspace' does not name a workspace").into(),
                    );
                }

                if strict {
                    for other in containing
                        .iter()
                        .copied()
                        .chain(dependencies.get(directory))
                    {
                        if owner.as_ref() != Some(other) {
                            return Err(format!(
                                "contradictory membership: {name} declares package.workspace but also belongs to workspace {}",
                                RepositoryPath::display(other)
                            )
                            .into());
                        }
                    }
                }

                let member = owner.is_some();

                CargoPackage::new(owner, member, false)
            } else if let Some(owner) = containing.first() {
                if let Some(other) = containing.get(1)
                    && strict
                {
                    return Err(format!(
                        "contradictory membership: {name} is a member of workspaces {} and {}",
                        RepositoryPath::display(owner),
                        RepositoryPath::display(other)
                    )
                    .into());
                }

                if strict
                    && dependencies
                        .get(directory)
                        .is_some_and(|dependency_owner| dependency_owner != *owner)
                {
                    return Err(format!(
                        "contradictory membership: {name} has different explicit and implicit workspace owners"
                    )
                    .into());
                }

                CargoPackage::new(Some((*owner).clone()), true, false)
            } else if let Some(owner) = dependencies.get(directory) {
                CargoPackage::new(Some(owner.clone()), true, false)
            } else {
                let owner = directory
                    .ancestors()
                    .skip(1)
                    .find(|ancestor| {
                        self.workspaces
                            .get(*ancestor)
                            .is_some_and(|workspace| !workspace.excludes(directory))
                    })
                    .map(Path::to_path_buf);

                CargoPackage::new(owner, false, false)
            };

            packages.insert(directory.clone(), package);
        }

        self.packages = packages;

        Ok(())
    }

    fn validate_declarations(
        &self,
        repository: &GitRepository,
        configuration: &RepositoryConfiguration,
    ) -> Result<(), Box<dyn Error>> {
        for directory in configuration.rust_projects() {
            if !self.packages.contains_key(&directory) {
                return Err(format!(
                    "declared project {} has no Cargo package",
                    RepositoryPath::display(&directory)
                )
                .into());
            }
        }

        for directory in self.workspaces.keys() {
            if let Some(workspace) = self.containing_workspaces(directory).first() {
                return Err(format!(
                    "contradictory membership: workspace {} is also a member of workspace {}",
                    RepositoryPath::display(directory),
                    RepositoryPath::display(workspace)
                )
                .into());
            }
        }

        for (directory, workspace) in &self.workspaces {
            let Some(members) = workspace.declared_members() else {
                continue;
            };

            for member in members.value() {
                if MemberPatterns::is_glob(member) {
                    let patterns = MemberPatterns::new(directory, std::slice::from_ref(member))?;

                    // Cargo refuses a matched directory without a manifest.
                    if let Some(path) = MemberDirectories::of(repository, directory, member)?
                        .into_iter()
                        .find(|path| {
                            patterns.matches(path)
                                && !workspace.excludes(path)
                                && !self.manifests.contains_key(path)
                        })
                    {
                        return Err(format!(
                            "member \"{member}\" of workspace {} matches {}, which has no Cargo.toml ({})",
                            RepositoryPath::display(directory),
                            RepositoryPath::display(&path),
                            members.provenance()
                        )
                        .into());
                    }

                    if !self
                        .manifests
                        .iter()
                        .any(|(path, manifest)| manifest.has_package() && patterns.matches(path))
                    {
                        return Err(format!(
                            "member \"{member}\" of workspace {} matches no Cargo package ({})",
                            RepositoryPath::display(directory),
                            members.provenance()
                        )
                        .into());
                    }

                    for (path, package) in &self.packages {
                        if !patterns.matches(path) || workspace.excludes(path) {
                            continue;
                        }

                        if !package.member() || package.owner() != Some(directory.as_path()) {
                            return Err(format!(
                                "member \"{member}\" of workspace {} matches {}, which does not belong to this workspace ({})",
                                RepositoryPath::display(directory),
                                RepositoryPath::display(path),
                                members.provenance()
                            )
                            .into());
                        }
                    }

                    continue;
                }

                let path = RepositoryPath::join(directory, member);

                if !path.is_some_and(|path| {
                    self.packages.get(&path).is_some_and(|package| {
                        package.member() && package.owner() == Some(directory.as_path())
                    })
                }) {
                    return Err(format!(
                        "member \"{member}\" of workspace {} has no Cargo package belonging to this workspace ({})",
                        RepositoryPath::display(directory),
                        members.provenance()
                    )
                    .into());
                }
            }
        }

        Ok(())
    }
}
