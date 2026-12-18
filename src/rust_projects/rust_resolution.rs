use crate::{
    configuration::{RepositoryConfiguration, Resolved, RustProperties, Scope},
    rust_projects::{CargoTopology, TomlProperty},
};
use std::path::Path;

/// Conventions applying to the directories of a Cargo topology.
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

    pub(crate) fn property(
        &self,
        directory: &Path,
        property: impl Fn(&RustProperties) -> Option<&String>,
    ) -> Option<Resolved<String>> {
        let workspace = match self.topology.packages().get(directory) {
            Some(package) => package.owner(),
            None => self.topology.nearest_workspace(directory),
        };
        let mut scopes = vec![Scope::Project(directory.to_path_buf())];

        if let Some(workspace) = workspace {
            scopes.push(Scope::Workspace(workspace.to_path_buf()));
        }

        scopes.push(Scope::Language);

        self.configuration.rust_property(&scopes, property)
    }

    /// The value shared by a workspace, without project exceptions.
    pub(crate) fn workspace_property(
        &self,
        workspace: &Path,
        property: impl Fn(&RustProperties) -> Option<&String>,
    ) -> Option<Resolved<String>> {
        self.configuration.rust_property(
            &[Scope::Workspace(workspace.to_path_buf()), Scope::Language],
            property,
        )
    }

    /// The property for a directory that may lie inside a package, whose project
    /// declarations then apply to it.
    pub(crate) fn directory_property(
        &self,
        directory: &Path,
        property: impl Fn(&RustProperties) -> Option<&String>,
    ) -> Option<Resolved<String>> {
        self.property(self.governing(directory), property)
    }

    /// The package containing `directory`, or else `directory` itself.
    pub(crate) fn governing<'b>(&self, directory: &'b Path) -> &'b Path {
        directory
            .ancestors()
            .find(|ancestor| self.topology.manifest(ancestor).is_some())
            .filter(|ancestor| self.topology.packages().contains_key(*ancestor))
            .unwrap_or(directory)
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
