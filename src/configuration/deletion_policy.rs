#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub(crate) enum DeletionPolicy {
    Never,
    #[default]
    OnlyDeletionsRemaining,
    Always,
}

impl DeletionPolicy {
    /// The value as written in a configuration file.
    pub(crate) fn parse(value: &str) -> Option<Self> {
        match value {
            "never" => Some(Self::Never),
            "only_deletions_remaining" => Some(Self::OnlyDeletionsRemaining),
            "always" => Some(Self::Always),
            _ => None,
        }
    }
}
