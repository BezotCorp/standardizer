#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub(crate) enum DeletionPolicy {
    Never,
    #[default]
    OnlyDeletionsRemaining,
    Always,
}

impl DeletionPolicy {
    /// The accepted values, as described in an invalid configuration error.
    pub(crate) const EXPECTED: &str = "\"never\", \"only_deletions_remaining\" or \"always\"";

    /// The value as written in a configuration file.
    pub(crate) fn parse(value: &str) -> Option<Self> {
        match value {
            "never" => Some(Self::Never),
            "only_deletions_remaining" => Some(Self::OnlyDeletionsRemaining),
            "always" => Some(Self::Always),
            _ => None,
        }
    }

    /// The value as written in a configuration file.
    pub(crate) fn as_str(self) -> &'static str {
        match self {
            Self::Never => "never",
            Self::OnlyDeletionsRemaining => "only_deletions_remaining",
            Self::Always => "always",
        }
    }

    /// Whether deletions may be staged automatically at all.
    pub(crate) fn stages_deletions(self) -> bool {
        self != Self::Never
    }

    /// Whether deletions are staged only when no other change is left unstaged.
    pub(crate) fn requires_isolation(self) -> bool {
        self == Self::OnlyDeletionsRemaining
    }
}
