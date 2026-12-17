#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub(crate) enum VersioningStatus {
    Tracked,
    Untracked,
    Ignored,
}
