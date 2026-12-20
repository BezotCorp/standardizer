use crate::{
    configuration::{RepositoryConfiguration, Scope},
    rust_projects::{CargoTopology, RustContext, RustConvention, RustEdition, TomlProperty},
};
use std::path::Path;

/// The conventions applying to the directories of a Cargo topology, resolved
/// in one place for planning, checking, formatting and displaying them.
pub(crate) struct RustResolution<'a> {
    configuration: &'a RepositoryConfiguration,
    topology: &'a CargoTopology,
}

impl<'a> RustResolution<'a> {
    pub(crate) fn new(
        configuration: &'a RepositoryConfiguration,
        topology: &'a CargoTopology,
    ) -> Self {
        Self {
            configuration,
            topology,
        }
    }

    /// The conventions of the package or workspace in `directory`: its own,
    /// then those of its workspace, then those of the language.
    pub(crate) fn convention(&self, directory: &Path) -> RustConvention {
        let workspace = match self.topology.packages().get(directory) {
            Some(package) => package.owner(),
            None => self.topology.nearest_workspace(directory),
        };
        let mut scopes = vec![Scope::Project(directory.to_path_buf())];

        if let Some(workspace) = workspace {
            scopes.push(Scope::Workspace(workspace.to_path_buf()));
        }

        scopes.push(Scope::Language);

        RustConvention::resolve(self.configuration, &scopes)
    }

    /// The conventions a workspace shares, without project exceptions.
    pub(crate) fn workspace_convention(&self, workspace: &Path) -> RustConvention {
        RustConvention::resolve(
            self.configuration,
            &[Scope::Workspace(workspace.to_path_buf()), Scope::Language],
        )
    }

    /// The conventions of a directory that may lie inside a package, whose
    /// project declarations then apply to it.
    pub(crate) fn directory_convention(&self, directory: &Path) -> RustConvention {
        self.convention(self.governing(directory))
    }

    /// The package containing `directory`, or else `directory` itself.
    pub(crate) fn governing<'b>(&self, directory: &'b Path) -> &'b Path {
        directory
            .ancestors()
            .find(|ancestor| self.topology.manifest(ancestor).is_some())
            .filter(|ancestor| self.topology.packages().contains_key(*ancestor))
            .unwrap_or(directory)
    }

    /// How a Rust tool runs for `directory`, relative to the repository at
    /// `root`: with the selected toolchain, and the administered edition or
    /// else the edition of its package. A directory outside any package only
    /// receives an administered edition: otherwise Rustfmt keeps its own
    /// configuration.
    pub(crate) fn context(&self, root: &Path, directory: &Path) -> RustContext {
        let governing = self.governing(directory);
        let convention = self.convention(governing);
        let edition = convention
            .edition()
            .map(|edition| *edition.value())
            .or_else(|| self.native_edition(governing).and_then(RustEdition::parse));

        RustContext::new(
            root.join(directory),
            convention
                .toolchain()
                .map(|toolchain| toolchain.value().clone()),
            edition,
        )
    }

    /// The edition Cargo gives to a package, `2015` when none is written.
    pub(crate) fn native_edition(&self, directory: &Path) -> Option<&'a str> {
        self.native(directory, "edition", Some("2015"))
    }

    pub(crate) fn native_rust_version(&self, directory: &Path) -> Option<&'a str> {
        self.native(directory, "rust-version", None)
    }

    fn native(&self, directory: &Path, key: &str, implicit: Option<&'a str>) -> Option<&'a str> {
        let package = self.topology.packages().get(directory)?;
        let document = self.topology.manifest(directory)?.document()?;

        if TomlProperty::inherited(document, key) {
            let owner = self.topology.manifest(package.owner()?)?.document()?;

            return TomlProperty::string(owner, &["workspace", "package", key]);
        }

        match TomlProperty::item(document, &["package", key]) {
            Some(value) => value.as_str(),
            None => implicit,
        }
    }
}
