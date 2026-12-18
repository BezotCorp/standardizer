use crate::project_files::RepositoryPath;
use std::{
    fmt,
    path::{Path, PathBuf},
};

/// Level at which a convention is declared inside one configuration source.
#[derive(Clone, Debug, Eq, PartialEq)]
pub(crate) enum Scope {
    Project(PathBuf),
    Workspace(PathBuf),
    Language,
}

impl Scope {
    /// Where a convention is declared, the root for the language.
    pub(crate) fn directory(&self) -> &Path {
        match self {
            Self::Project(path) | Self::Workspace(path) => path,
            Self::Language => Path::new(""),
        }
    }

    pub(crate) fn is_project(&self) -> bool {
        matches!(self, Self::Project(_))
    }
}

impl fmt::Display for Scope {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Project(path) => {
                write!(formatter, "project {}", RepositoryPath::display(path))
            }
            Self::Workspace(path) => {
                write!(formatter, "workspace {}", RepositoryPath::display(path))
            }
            Self::Language => formatter.write_str("language"),
        }
    }
}
