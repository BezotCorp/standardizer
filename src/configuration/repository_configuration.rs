use crate::configuration::{DeletionPolicy, DeveloperConfiguration, settings::Settings};
use std::{error::Error, path::Path};

pub(crate) struct RepositoryConfiguration {
    sources: Vec<Settings>,
}

impl RepositoryConfiguration {
    const TEAM_PATH: &str = ".standardizer/team.json";

    pub(crate) fn load(root: &Path) -> Result<Self, Box<dyn Error>> {
        let sources = [Self::TEAM_PATH, DeveloperConfiguration::PATH]
            .into_iter()
            .map(|path| Settings::load(&root.join(path)))
            .collect::<Result<Vec<_>, _>>()?;

        Ok(Self { sources })
    }

    fn resolve<T>(&self, property: impl FnMut(&Settings) -> Option<T>) -> Option<T> {
        self.sources.iter().find_map(property)
    }

    pub(crate) fn automatic_deletions(&self) -> DeletionPolicy {
        self.resolve(|settings| settings.versioning().automatic_deletions())
            .unwrap_or_default()
    }
}
