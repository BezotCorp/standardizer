use std::{error::Error, fs, path::Path};

use crate::{
    durable_filesystem,
    transactions::{
        ContentDigest, FileState, Publication, TemporaryFile, TransactionEntry, TransactionHost,
        TransactionStore,
    },
};

/// Brings the files of a transaction to the content their entries expect.
pub(crate) struct FilePublisher<'a> {
    root: &'a Path,
    store: &'a TransactionStore,
    host: &'a dyn TransactionHost,
}

impl<'a> FilePublisher<'a> {
    pub(crate) fn new(
        root: &'a Path,
        store: &'a TransactionStore,
        host: &'a dyn TransactionHost,
    ) -> Self {
        Self { root, store, host }
    }

    pub(crate) fn publish(&self, number: usize, entry: &TransactionEntry) -> Publication {
        self.try_publish(number, entry)
            .unwrap_or_else(|error| Publication::Failed(error.to_string()))
    }

    pub(crate) fn verify(&self, entry: &TransactionEntry) -> Publication {
        self.try_verify(entry)
            .unwrap_or_else(|error| Publication::Failed(error.to_string()))
    }

    fn try_verify(&self, entry: &TransactionEntry) -> Result<Publication, Box<dyn Error>> {
        if !self.host.contains(entry.path())? {
            return Ok(Publication::directory_changed());
        }

        let current = FileState::read(&self.root.join(entry.path()))?;

        if current.holds(entry.after()) {
            Ok(Publication::AlreadyPublished)
        } else {
            Ok(Publication::Diverged)
        }
    }

    fn try_publish(
        &self,
        number: usize,
        entry: &TransactionEntry,
    ) -> Result<Publication, Box<dyn Error>> {
        if !self.host.contains(entry.path())? {
            return Ok(Publication::directory_changed());
        }

        let path = self.root.join(entry.path());
        let current = FileState::read(&path)?;

        if current.holds(entry.after()) {
            Self::sync_parent(&path)?;

            let prepared = self.store.prepared_content(number)?;

            if let Some(parent) = prepared.parent() {
                durable_filesystem::sync_directory(parent)?;
            }

            return Ok(Publication::AlreadyPublished);
        }

        if !current.holds(entry.before()) || !self.host.can_publish(entry)? {
            return Ok(Publication::Diverged);
        }

        let Some(expected) = entry.after() else {
            return self.delete(entry, &path);
        };
        let result = self
            .store
            .load_patch(number)?
            .apply(current.content())
            .filter(|result| ContentDigest::of(result) == expected)
            .ok_or("the persisted patch does not produce the expected content")?;
        let permissions = current.permissions().cloned();
        drop(current);

        if permissions
            .as_ref()
            .is_some_and(|permissions| permissions.readonly())
        {
            return Ok(Publication::Failed("it is read-only".to_owned()));
        }

        let temporary =
            TemporaryFile::create(self.store.prepared_content(number)?, &result, permissions)?;
        drop(result);

        // Checked again as late as possible before the replacement.
        if let Some(obstacle) = self.obstacle(entry, &path)? {
            return Ok(obstacle);
        }

        temporary.replace(&path)?;

        if !FileState::read(&path)?.holds(Some(expected)) {
            return Ok(Publication::Diverged);
        }

        Ok(Publication::Published)
    }

    /// Removes a file the transaction deletes.
    fn delete(&self, entry: &TransactionEntry, path: &Path) -> Result<Publication, Box<dyn Error>> {
        if let Some(obstacle) = self.obstacle(entry, path)? {
            return Ok(obstacle);
        }

        fs::remove_file(path)?;
        Self::sync_parent(path)?;

        if !FileState::read(path)?.holds(None) {
            return Ok(Publication::Diverged);
        }

        Ok(Publication::Published)
    }

    /// What forbids replacing the file now, if anything: its directory, the
    /// authorization of the host, or a content that is no longer the original.
    fn obstacle(
        &self,
        entry: &TransactionEntry,
        path: &Path,
    ) -> Result<Option<Publication>, Box<dyn Error>> {
        if !self.host.contains(entry.path())? {
            return Ok(Some(Publication::directory_changed()));
        }

        if !self.host.can_publish(entry)? || !FileState::read(path)?.holds(entry.before()) {
            return Ok(Some(Publication::Diverged));
        }

        Ok(None)
    }

    fn sync_parent(path: &Path) -> Result<(), Box<dyn Error>> {
        if let Some(parent) = path.parent() {
            durable_filesystem::sync_directory(parent)?;
        }

        Ok(())
    }
}
