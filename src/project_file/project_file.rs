use std::path::{Path, PathBuf};

use crate::{
    project_file::FileEntity,
    versioning_system::{GitIndexEntry, VersioningStatus},
};

pub(crate) struct ProjectFile {
    project_path: PathBuf,
    file: FileEntity,
}

impl ProjectFile {
    pub(crate) fn new(project_path: PathBuf, file: FileEntity) -> Self {
        Self { project_path, file }
    }

    pub(crate) fn project_path(&self) -> &Path {
        &self.project_path
    }

    pub(crate) fn file(&self) -> &FileEntity {
        &self.file
    }

    pub(crate) fn path(&self) -> &Path {
        self.file().location().path()
    }

    pub(crate) fn absolute_path(&self) -> PathBuf {
        self.project_path().join(self.path())
    }

    pub(crate) fn versioning_status(&self) -> Option<VersioningStatus> {
        self.file()
            .versioning()
            .map(|versioning| versioning.status())
    }

    pub(crate) fn is_tracked(&self) -> bool {
        self.versioning_status()
            .is_some_and(VersioningStatus::is_tracked)
    }

    pub(crate) fn git_index_entry(&self) -> Option<&GitIndexEntry> {
        self.file().versioning()?.git().index_entry()
    }
}
