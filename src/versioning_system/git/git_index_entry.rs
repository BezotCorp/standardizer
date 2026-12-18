use crate::versioning_system::{GitFileMode, GitObjectId};

#[derive(Clone, Debug, Eq, PartialEq)]
pub(crate) struct GitIndexEntry {
    object_id: GitObjectId,
    mode: GitFileMode,
}

impl GitIndexEntry {
    pub(crate) fn new(object_id: GitObjectId, mode: GitFileMode) -> Self {
        Self { object_id, mode }
    }

    pub(crate) fn object_id(&self) -> &GitObjectId {
        &self.object_id
    }

    pub(crate) fn mode(&self) -> GitFileMode {
        self.mode
    }
}
