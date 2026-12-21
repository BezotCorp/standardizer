use crate::transactions::{ContentDigest, PlannedChange};
use std::path::{Path, PathBuf};

/// The persisted data of one file of a transaction.
pub(crate) struct TransactionEntry {
    path: PathBuf,
    before: Option<ContentDigest>,
    after: Option<ContentDigest>,
    versioning: Vec<u8>,
}

impl TransactionEntry {
    pub(crate) fn new(
        path: PathBuf,
        before: Option<ContentDigest>,
        after: Option<ContentDigest>,
        versioning: Vec<u8>,
    ) -> Self {
        Self {
            path,
            before,
            after,
            versioning,
        }
    }

    pub(crate) fn from_change(change: &PlannedChange) -> Self {
        Self::new(
            change.path().to_path_buf(),
            change.before().map(ContentDigest::of),
            change.after().map(ContentDigest::of),
            change.versioning().to_vec(),
        )
    }

    pub(crate) fn path(&self) -> &Path {
        &self.path
    }

    pub(crate) fn before(&self) -> Option<ContentDigest> {
        self.before
    }

    pub(crate) fn after(&self) -> Option<ContentDigest> {
        self.after
    }

    pub(crate) fn versioning(&self) -> &[u8] {
        &self.versioning
    }
}
