#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub(crate) enum DeletionPolicy {
    Never,
    #[default]
    OnlyDeletionsRemaining,
    Always,
}
