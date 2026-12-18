use crate::configuration::{
    Authority, DeletionPolicy, DeveloperConfiguration, Resolved, RustProperties, Scope,
    configuration_source::ConfigurationSource, settings::Settings,
};
use std::{
    collections::BTreeSet,
    error::Error,
    path::{Path, PathBuf},
};

pub(crate) struct RepositoryConfiguration {
    sources: Vec<ConfigurationSource>,
}

impl RepositoryConfiguration {
    const TEAM_PATH: &str = ".standardizer/team.json";

    pub(crate) fn load(root: &Path) -> Result<Self, Box<dyn Error>> {
        let sources = [
            (Authority::Team, Self::TEAM_PATH),
            (Authority::Developer, DeveloperConfiguration::PATH),
        ]
        .into_iter()
        .map(|(authority, path)| {
            Ok(ConfigurationSource::new(
                authority,
                Settings::load(&root.join(path))?,
            ))
        })
        .collect::<Result<Vec<_>, Box<dyn Error>>>()?;

        Ok(Self { sources })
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

    pub(crate) fn automatic_deletions(&self) -> DeletionPolicy {
        self.resolve(&[Scope::Language], |settings, _| {
            settings.versioning().automatic_deletions()
        })
        .map(|resolved| *resolved.value())
        .unwrap_or_default()
    }

    pub(crate) fn declares_rust(&self) -> bool {
        self.sources
            .iter()
            .any(|source| source.settings().rust().declared())
    }

    pub(crate) fn rust_property(
        &self,
        scopes: &[Scope],
        property: impl Fn(&RustProperties) -> Option<&String>,
    ) -> Option<Resolved<String>> {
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
