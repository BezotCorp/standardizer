use std::path::{Path, PathBuf};

pub(crate) enum FileLocation {
    Local(PathBuf),
}

impl FileLocation {
    pub(crate) fn path(&self) -> &Path {
        match self {
            Self::Local(path) => path,
        }
    }
}
