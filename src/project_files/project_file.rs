use std::path::{Path, PathBuf};

use crate::versioning_system::{GitIndexEntry, Versioning};

/// A file of the repository, designated relative to its root.
pub(crate) struct ProjectFile {
    path: PathBuf,
    versioning: Versioning,
}

impl ProjectFile {
    pub(crate) fn new(path: PathBuf, versioning: Versioning) -> Self {
        Self { path, versioning }
    }

    pub(crate) fn path(&self) -> &Path {
        &self.path
    }

    pub(crate) fn is_tracked(&self) -> bool {
        self.versioning.status().is_tracked()
    }

    pub(crate) fn git_index_entry(&self) -> Option<&GitIndexEntry> {
        self.versioning.git().index_entry()
    }
}
