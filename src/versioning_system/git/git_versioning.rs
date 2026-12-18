use crate::versioning_system::{GitIndexEntry, VersioningStatus};

pub(crate) struct GitVersioning {
    status: VersioningStatus,
    index_entry: Option<GitIndexEntry>,
}

impl GitVersioning {
    pub(crate) fn tracked(index_entry: GitIndexEntry) -> Self {
        Self {
            status: VersioningStatus::Tracked,
            index_entry: Some(index_entry),
        }
    }

    pub(crate) fn untracked(ignored: bool) -> Self {
        Self {
            status: if ignored {
                VersioningStatus::Ignored
            } else {
                VersioningStatus::Untracked
            },
            index_entry: None,
        }
    }

    pub(crate) fn status(&self) -> VersioningStatus {
        self.status
    }

    pub(crate) fn index_entry(&self) -> Option<&GitIndexEntry> {
        self.index_entry.as_ref()
    }
}
