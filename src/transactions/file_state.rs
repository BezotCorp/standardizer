use std::{
    fs::{self, Permissions},
    io::{self, ErrorKind},
    path::Path,
};

use crate::transactions::ContentDigest;

/// What currently takes the place of a file of a transaction.
pub(crate) enum FileState {
    Absent,
    Regular {
        content: Vec<u8>,
        permissions: Permissions,
    },
    /// A directory, a symbolic link or anything else that is not to be written.
    Other,
}

impl FileState {
    pub(crate) fn read(path: &Path) -> io::Result<Self> {
        let metadata = match fs::symlink_metadata(path) {
            Ok(metadata) => metadata,
            Err(error) if error.kind() == ErrorKind::NotFound => return Ok(Self::Absent),
            Err(error) => return Err(error),
        };

        if !metadata.is_file() {
            return Ok(Self::Other);
        }

        Ok(Self::Regular {
            content: fs::read(path)?,
            permissions: metadata.permissions(),
        })
    }

    /// Whether this is the file, or the absence of file, that `digest` stands for.
    pub(crate) fn holds(&self, digest: Option<ContentDigest>) -> bool {
        match self {
            Self::Absent => digest.is_none(),
            Self::Regular { content, .. } => digest == Some(ContentDigest::of(content)),
            Self::Other => false,
        }
    }

    pub(crate) fn content(&self) -> &[u8] {
        match self {
            Self::Regular { content, .. } => content,
            Self::Absent | Self::Other => &[],
        }
    }

    pub(crate) fn permissions(&self) -> Option<&Permissions> {
        match self {
            Self::Regular { permissions, .. } => Some(permissions),
            Self::Absent | Self::Other => None,
        }
    }
}
