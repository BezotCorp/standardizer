use std::fmt;

/// Origin of a configuration source. Sources are consulted in declaration
/// order, so a lower variant has more authority.
#[derive(Clone, Copy, Debug, Eq, Ord, PartialEq, PartialOrd)]
pub(crate) enum Authority {
    Team,
    Developer,
}

impl Authority {
    pub(crate) fn is_team(self) -> bool {
        self == Self::Team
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
