use crate::configuration::{
    Authority, DeletionPolicy, Resolved, RustProperties, Scope,
    configuration_source::ConfigurationSource, settings::Settings,
};
use std::{
    collections::BTreeSet,
    error::Error,
    path::{Path, PathBuf},
};

/// The configuration sources of a repository, and the single engine resolving
/// a property from them.
pub(crate) struct RepositoryConfiguration {
    sources: Vec<ConfigurationSource>,
}

impl RepositoryConfiguration {
    pub(crate) fn load(root: &Path) -> Result<Self, Box<dyn Error>> {
        Authority::ALL
            .into_iter()
            .map(|authority| Ok((authority, Settings::load(root, authority)?)))
            .collect::<Result<Vec<_>, Box<dyn Error>>>()
            .map(Self::new)
    }

    /// The configuration made of these sources, whatever their order.
    pub(crate) fn new(sources: Vec<(Authority, Settings)>) -> Self {
        let mut sources: Vec<ConfigurationSource> = sources
            .into_iter()
            .map(|(authority, settings)| ConfigurationSource::new(authority, settings))
            .collect();

        sources.sort_by_key(ConfigurationSource::authority);

        Self { sources }
    }

    /// Authority comes first: every scope of a source is consulted, from the
    /// most specific to the least, before looking at the next source.
    fn resolve<T>(
        &self,
        scopes: &[Scope],
        property: impl Fn(&Settings, &Scope) -> Option<T>,
    ) -> Option<Resolved<T>> {
        self.sources.iter().find_map(|source| {
            scopes.iter().find_map(|scope| {
                property(source.settings(), scope)
                    .map(|value| Resolved::new(value, source.authority(), scope.clone()))
            })
        })
    }

    /// The declared policy, `None` when the default applies.
    pub(crate) fn automatic_deletions(&self) -> Option<Resolved<DeletionPolicy>> {
        self.resolve(&[Scope::Language], |settings, _| {
            settings.versioning().automatic_deletions()
        })
    }

    pub(crate) fn declares_rust(&self) -> bool {
        self.sources
            .iter()
            .any(|source| source.settings().rust().declared())
    }

    pub(crate) fn rust_property<T: Clone>(
        &self,
        scopes: &[Scope],
        property: impl Fn(&RustProperties) -> Option<&T>,
    ) -> Option<Resolved<T>> {
        self.resolve(scopes, |settings, scope| {
            settings
                .rust()
                .properties(scope)
                .and_then(&property)
                .cloned()
        })
    }

    pub(crate) fn rust_workspaces(&self) -> BTreeSet<PathBuf> {
        self.sources
            .iter()
            .flat_map(|source| source.settings().rust().workspaces().keys().cloned())
            .collect()
    }

    pub(crate) fn rust_projects(&self) -> BTreeSet<PathBuf> {
        self.sources
            .iter()
            .flat_map(|source| source.settings().rust().projects().keys().cloned())
            .collect()
    }

    pub(crate) fn rust_members(&self, workspace: &Path) -> Option<Resolved<Vec<String>>> {
        self.resolve(
            &[Scope::Workspace(workspace.to_path_buf())],
            |settings, _| {
                settings
                    .rust()
                    .workspaces()
                    .get(workspace)
                    .and_then(|workspace| workspace.members())
                    .cloned()
            },
        )
    }

    pub(crate) fn rust_standalone(&self) -> Option<Resolved<Vec<PathBuf>>> {
        self.resolve(&[Scope::Language], |settings, _| {
            settings.rust().standalone().cloned()
        })
    }
}
