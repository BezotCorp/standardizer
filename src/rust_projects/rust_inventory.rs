use crate::{
    configuration::{RepositoryConfiguration, Scope},
    rust_projects::{CargoTopology, RustConvention, RustLayout, RustResolution},
    versioning_system::GitRepository,
};
use std::error::Error;

/// The configuration of a repository and its Cargo topology, as they are on
/// disk: what displaying conventions and resolving tools start from, without
/// planning any correction.
pub(crate) struct RustInventory {
    configuration: RepositoryConfiguration,
    topology: CargoTopology,
}

impl RustInventory {
    pub(crate) fn load(repository: &GitRepository) -> Result<Self, Box<dyn Error>> {
        let configuration = RepositoryConfiguration::load(repository.root())?;
        let (manifests, _, _) = RustLayout::discover(repository, &configuration)?.into_parts();
        let topology = CargoTopology::build(repository, &configuration, manifests)?;

        Ok(Self {
            configuration,
            topology,
        })
    }

    pub(crate) fn configuration(&self) -> &RepositoryConfiguration {
        &self.configuration
    }

    pub(crate) fn resolution(&self) -> RustResolution<'_> {
        RustResolution::new(&self.configuration, &self.topology)
    }

    /// The scopes conventions may target: the language, then every workspace,
    /// then every package.
    pub(crate) fn scopes(&self) -> Vec<Scope> {
        let mut scopes = vec![Scope::Language];

        scopes.extend(
            self.topology
                .workspaces()
                .keys()
                .cloned()
                .map(Scope::Workspace),
        );
        scopes.extend(self.topology.packages().keys().cloned().map(Scope::Project));
        scopes
    }

    /// The conventions applying at `scope`.
    pub(crate) fn convention(&self, scope: &Scope) -> RustConvention {
        match scope {
            Scope::Language => RustConvention::resolve(&self.configuration, &[Scope::Language]),
            Scope::Workspace(directory) => self.resolution().workspace_convention(directory),
            Scope::Project(directory) => self.resolution().convention(directory),
        }
    }
}
