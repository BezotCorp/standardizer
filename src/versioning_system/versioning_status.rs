#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub(crate) enum VersioningStatus {
    Tracked,
    Untracked,
    Ignored,
}

impl VersioningStatus {
    /// Status of a file that is not in the index.
    pub(crate) fn not_tracked(ignored: bool) -> Self {
        if ignored {
            Self::Ignored
        } else {
            Self::Untracked
        }
    }

    pub(crate) fn is_tracked(self) -> bool {
        self == Self::Tracked
    }

    pub(crate) fn is_untracked(self) -> bool {
        self == Self::Untracked
    }

    pub(crate) fn is_ignored(self) -> bool {
        self == Self::Ignored
    }
}
