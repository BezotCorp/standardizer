use std::{
    fs::{self, OpenOptions, Permissions},
    io::{self, ErrorKind, Write},
    path::{Path, PathBuf},
};

use crate::durable_filesystem;

/// Complete content prepared in a dedicated file, such as the content file of
/// a persisted transaction entry, which owns it even after an interruption.
/// It is published through a native rename and is never written directly
/// into the destination.
///
/// The prepared directory and the destination must currently belong
/// to the same filesystem.
pub(crate) struct TemporaryFile {
    path: PathBuf,
}

impl TemporaryFile {
    /// Rebuilds the prepared content from the validated transaction patch.
    ///
    /// An interrupted preparation may have left incomplete content.
    /// Only the dedicated content file of this entry may be replaced.
    pub(crate) fn create(
        path: PathBuf,
        content: &[u8],
        permissions: Option<Permissions>,
    ) -> io::Result<Self> {
        let parent = path
            .parent()
            .ok_or_else(|| io::Error::other("missing prepared directory"))?;

        match fs::symlink_metadata(&path) {
            Ok(metadata) if metadata.file_type().is_file() => {
                fs::remove_file(&path)?;
                durable_filesystem::sync_directory(parent)?;
            }
            Ok(_) => {
                return Err(io::Error::other(format!(
                    "invalid prepared content: {}",
                    path.display()
                )));
            }
            Err(error) if error.kind() == ErrorKind::NotFound => {}
            Err(error) => return Err(error),
        }

        Self::create_new(path, content, permissions)
    }

    /// Creates a new dedicated file without removing any existing file.
    pub(crate) fn create_new(
        path: PathBuf,
        content: &[u8],
        permissions: Option<Permissions>,
    ) -> io::Result<Self> {
        let parent = path
            .parent()
            .ok_or_else(|| io::Error::other("missing prepared directory"))?;

        let mut file = OpenOptions::new()
            .write(true)
            .create_new(true)
            .open(&path)?;

        file.write_all(content)?;

        if let Some(permissions) = permissions {
            file.set_permissions(permissions)?;
        }

        file.sync_all()?;
        drop(file);

        durable_filesystem::sync_directory(parent)?;

        Ok(Self { path })
    }

    /// Discards an unpublished file owned by the caller.
    pub(crate) fn discard(self) -> io::Result<()> {
        fs::remove_file(&self.path)?;

        if let Some(parent) = self.path.parent() {
            durable_filesystem::sync_directory(parent)?;
        }

        Ok(())
    }

    /// Publishes the complete content through the native filesystem rename.
    ///
    /// Both affected directories are synchronized where supported.
    /// Cross-filesystem publication is not currently supported.
    pub(crate) fn replace(self, destination: &Path) -> io::Result<()> {
        let source_parent = self
            .path
            .parent()
            .ok_or_else(|| io::Error::other("missing prepared directory"))?;

        let destination_parent = destination
            .parent()
            .ok_or_else(|| io::Error::other("missing destination directory"))?;

        match fs::rename(&self.path, destination) {
            Ok(()) => {}
            Err(error) if error.kind() == ErrorKind::CrossesDevices => {
                return Err(io::Error::new(
                    ErrorKind::CrossesDevices,
                    format!(
                        "cannot publish {}: prepared content and destination must belong to the same filesystem; transaction data retained",
                        destination.display()
                    ),
                ));
            }
            Err(error) => return Err(error),
        }

        durable_filesystem::sync_directory(destination_parent)?;

        if source_parent != destination_parent {
            durable_filesystem::sync_directory(source_parent)?;
        }

        Ok(())
    }
}
