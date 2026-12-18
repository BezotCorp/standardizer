use std::path::{Path, PathBuf};

/// One file of a transaction, as projected in memory before anything is written.
pub(crate) struct PlannedChange {
    path: PathBuf,
    before: Option<Vec<u8>>,
    after: Option<Vec<u8>>,
    versioning: Vec<u8>,
}

impl PlannedChange {
    /// `None` stands for an absent file. `versioning` is opaque to the engine.
    pub(crate) fn new(
        path: PathBuf,
        before: Option<Vec<u8>>,
        after: Option<Vec<u8>>,
        versioning: Vec<u8>,
    ) -> Self {
        Self {
            path,
            before,
            after,
            versioning,
        }
    }

    pub(crate) fn path(&self) -> &Path {
        &self.path
    }

    pub(crate) fn before(&self) -> Option<&[u8]> {
        self.before.as_deref()
    }

    pub(crate) fn after(&self) -> Option<&[u8]> {
        self.after.as_deref()
    }

    pub(crate) fn replace_after(&mut self, content: Vec<u8>) {
        self.after = Some(content);
    }

    pub(crate) fn replace_versioning(&mut self, versioning: Vec<u8>) {
        self.versioning = versioning;
    }

    pub(crate) fn versioning(&self) -> &[u8] {
        &self.versioning
    }
}
