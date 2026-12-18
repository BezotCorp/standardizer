use crate::project_files::RepositoryPath;
use std::{
    error::Error,
    path::{Path, PathBuf},
};

/// A directory or member pattern written in a Standardizer configuration.
pub(crate) struct ConfigurationPath;

impl ConfigurationPath {
    pub(crate) fn directory(property: &str, value: &str) -> Result<PathBuf, Box<dyn Error>> {
        if value.contains(['*', '?', '[', '{']) {
            return Err(Self::invalid(property, value, "globs are not allowed here"));
        }

        Self::parse(property, value)
    }

    pub(crate) fn pattern(property: &str, value: &str) -> Result<String, Box<dyn Error>> {
        if value.contains(['{', '}']) {
            return Err(Self::invalid(
                property,
                value,
                "Cargo does not expand braces",
            ));
        }

        let path = Self::parse(property, value)?;

        Ok(RepositoryPath::display(&path))
    }

    fn parse(property: &str, value: &str) -> Result<PathBuf, Box<dyn Error>> {
        if value.is_empty()
            || value.contains('\\')
            || value.split('/').any(|part| part == "..")
            || Path::new(value).has_root()
        {
            return Err(Self::invalid(
                property,
                value,
                "expected a relative path inside its directory, using '/'",
            ));
        }

        RepositoryPath::join(Path::new(""), value)
            .ok_or_else(|| Self::invalid(property, value, "expected a path inside the repository"))
    }

    fn invalid(property: &str, value: &str, reason: &str) -> Box<dyn Error> {
        format!("invalid path \"{value}\" in '{property}': {reason}").into()
    }
}
