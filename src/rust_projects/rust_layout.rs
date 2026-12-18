use crate::{
    configuration::RepositoryConfiguration,
    project_file::RepositoryPath,
    rust_projects::{CargoManifest, MemberDirectories, MemberPatterns},
    versioning_system::GitRepository,
};
use std::{
    collections::{BTreeMap, BTreeSet},
    error::Error,
    ffi::OsStr,
    fs,
    path::{Path, PathBuf},
};

/// The native Rust configuration files of a repository.
pub(crate) struct RustLayout {
    manifests: BTreeMap<PathBuf, CargoManifest>,
    toolchain_files: BTreeMap<PathBuf, String>,
    rustfmt_files: BTreeMap<PathBuf, String>,
}

impl RustLayout {
    const MANIFEST: &str = "Cargo.toml";
    const TOOLCHAIN_FILES: [&str; 2] = ["rust-toolchain", "rust-toolchain.toml"];
    const RUSTFMT_FILES: [&str; 2] = ["rustfmt.toml", ".rustfmt.toml"];

    /// Discovery starts with the repository inventory and declared paths.
    /// Native workspace members and local dependencies are then discovered
    /// without crossing repository boundaries.
    pub(crate) fn discover(
        repository: &GitRepository,
        configuration: &RepositoryConfiguration,
    ) -> Result<Self, Box<dyn Error>> {
        let mut manifests = BTreeSet::new();
        let mut configurations = BTreeSet::new();
        let mut sources = BTreeSet::new();

        for file in repository.inventory()? {
            let path = file.path();
            let Some(name) = path.file_name().and_then(OsStr::to_str) else {
                continue;
            };
            let directory = path.parent().unwrap_or(Path::new("")).to_path_buf();

            if name == Self::MANIFEST {
                manifests.insert(directory);
            } else if Self::TOOLCHAIN_FILES.contains(&name) || Self::RUSTFMT_FILES.contains(&name) {
                configurations.insert(path.to_path_buf());
            } else if path.extension().and_then(OsStr::to_str) == Some("rs") {
                sources.insert(directory);
            }
        }

        manifests.extend(
            sources
                .iter()
                .flat_map(|directory| directory.ancestors())
                .map(Path::to_path_buf),
        );
        manifests.extend(Self::declared(repository, configuration)?);

        let mut layout = Self {
            manifests: BTreeMap::new(),
            toolchain_files: BTreeMap::new(),
            rustfmt_files: BTreeMap::new(),
        };

        let mut visited = BTreeSet::new();

        while let Some(directory) = manifests.pop_first() {
            if !visited.insert(directory.clone()) {
                continue;
            }

            let path = directory.join(Self::MANIFEST);

            if !repository.contains_file(&path)? {
                continue;
            }

            let content = fs::read_to_string(repository.root().join(&path))
                .map_err(|error| format!("{}: {error}", path.display()))?;
            let manifest = CargoManifest::new(content);

            if manifest.has_workspace() {
                Self::discover_members(
                    repository,
                    &directory,
                    &manifest.workspace_members(),
                    &mut manifests,
                )?;
            }

            if let Some(workspace) = manifest.package_workspace()
                && let Some(workspace) = RepositoryPath::join(&directory, workspace)
            {
                manifests.insert(workspace);
            }

            for dependency in manifest.workspace_dependency_paths() {
                if let Some(dependency) = RepositoryPath::join(&directory, &dependency) {
                    manifests.insert(dependency);
                }
            }

            for (dependency, _) in manifest.path_dependencies(None) {
                if let Some(dependency) = RepositoryPath::join(&directory, &dependency) {
                    manifests.insert(dependency);
                }
            }

            manifests.extend(directory.ancestors().skip(1).map(Path::to_path_buf));

            layout.manifests.insert(directory, manifest);
        }

        let ancestors: BTreeSet<PathBuf> = layout
            .manifests
            .keys()
            .chain(sources.iter())
            .flat_map(|directory| directory.ancestors())
            .map(Path::to_path_buf)
            .collect();

        for directory in ancestors {
            for name in Self::TOOLCHAIN_FILES.iter().chain(&Self::RUSTFMT_FILES) {
                configurations.insert(directory.join(name));
            }
        }

        if configuration.declares_rust() {
            for path in configurations {
                if !repository.contains_file(&path)? {
                    continue;
                }

                let content = fs::read_to_string(repository.root().join(&path))
                    .map_err(|error| format!("{}: {error}", path.display()))?;
                let name = path.file_name().and_then(OsStr::to_str).unwrap_or_default();

                if Self::TOOLCHAIN_FILES.contains(&name) {
                    layout.toolchain_files.insert(path, content);
                } else {
                    layout.rustfmt_files.insert(path, content);
                }
            }
        }

        Ok(layout)
    }

    fn declared(
        repository: &GitRepository,
        configuration: &RepositoryConfiguration,
    ) -> Result<BTreeSet<PathBuf>, Box<dyn Error>> {
        let mut directories = configuration.rust_projects();

        if let Some(standalone) = configuration.rust_standalone() {
            directories.extend(standalone.value().iter().cloned());
        }

        for workspace in configuration.rust_workspaces() {
            if let Some(members) = configuration.rust_members(&workspace) {
                Self::discover_members(repository, &workspace, members.value(), &mut directories)?;
            }

            directories.insert(workspace);
        }

        Ok(directories)
    }

    fn discover_members(
        repository: &GitRepository,
        workspace: &Path,
        members: &[String],
        directories: &mut BTreeSet<PathBuf>,
    ) -> Result<(), Box<dyn Error>> {
        for member in members {
            if MemberPatterns::is_glob(member) {
                let patterns = MemberPatterns::new(workspace, std::slice::from_ref(member))?;

                directories.extend(
                    MemberDirectories::of(repository, workspace, member)?
                        .into_iter()
                        .filter(|directory| patterns.matches_glob(directory)),
                );
            } else if let Some(directory) = RepositoryPath::join(workspace, member) {
                directories.insert(directory);
            }
        }

        Ok(())
    }

    pub(crate) fn into_parts(
        self,
    ) -> (
        BTreeMap<PathBuf, CargoManifest>,
        BTreeMap<PathBuf, String>,
        BTreeMap<PathBuf, String>,
    ) {
        (self.manifests, self.toolchain_files, self.rustfmt_files)
    }
}
