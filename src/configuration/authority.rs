use crate::configuration::StandardizerDirectory;
use std::fmt;

/// Origin of a configuration source. Sources are consulted in declaration
/// order, so a lower variant has more authority.
#[derive(Clone, Copy, Debug, Eq, Ord, PartialEq, PartialOrd)]
pub(crate) enum Authority {
    /// The technical and collective conventions of the repository.
    Team,
    /// The personal and local preferences of one developer.
    Developer,
}

impl Authority {
    /// Every authority, from the highest.
    pub(crate) const ALL: [Self; 2] = [Self::Team, Self::Developer];

    /// The file of the source, relative to the repository root.
    pub(crate) fn path(self) -> &'static str {
        match self {
            Self::Team => StandardizerDirectory::TEAM_PATH,
            Self::Developer => StandardizerDirectory::DEVELOPER_PATH,
        }
    }

    /// The root properties the schema of the source accepts. Conventions that
    /// shape the repository, such as Rust releases, editions or workspaces,
    /// belong to the team alone.
    pub(crate) fn properties(self) -> &'static [&'static str] {
        match self {
            Self::Team => &["versioning", "rust"],
            Self::Developer => &["versioning"],
        }
    }
}

impl fmt::Display for Authority {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        formatter.write_str(match self {
            Self::Team => "team",
            Self::Developer => "developer",
        })
    }
}
