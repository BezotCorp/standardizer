use std::{error::Error, fs, path::Path};

use crate::transactions::{
    ContentDigest, FileState, Publication, TemporaryFile, TransactionEntry, TransactionHost,
    TransactionStore,
};

/// Brings one file to the content its entry expects.
pub(crate) struct FilePublisher;

impl FilePublisher {
    pub(crate) fn publish(
        root: &Path,
        store: &TransactionStore,
        host: &dyn TransactionHost,
        number: usize,
        entry: &TransactionEntry,
    ) -> Publication {
        Self::try_publish(root, store, host, number, entry)
            .unwrap_or_else(|error| Publication::Failed(error.to_string()))
    }

    pub(crate) fn verify(
        root: &Path,
        host: &dyn TransactionHost,
        entry: &TransactionEntry,
    ) -> Publication {
        let result = (|| {
            if !host.contains(entry.path())? {
                return Ok(Publication::Failed(
                    "its directory changed or leaves the repository".to_owned(),
                ));
            }

            let current = FileState::read(&root.join(entry.path()))?;

            if current.holds(entry.after()) {
                Ok(Publication::AlreadyPublished)
            } else {
                Ok(Publication::Diverged)
            }
        })();

        result.unwrap_or_else(|error: Box<dyn Error>| Publication::Failed(error.to_string()))
    }

    fn try_publish(
        root: &Path,
        store: &TransactionStore,
        host: &dyn TransactionHost,
        number: usize,
        entry: &TransactionEntry,
    ) -> Result<Publication, Box<dyn Error>> {
        if !host.contains(entry.path())? {
            return Ok(Publication::Failed(
                "its directory changed or leaves the repository".to_owned(),
            ));
        }

        let path = root.join(entry.path());
        let current = FileState::read(&path)?;

        if current.holds(entry.after()) {
            Self::sync_parent(&path)?;

            let prepared = store.prepared_content(number)?;

            if let Some(parent) = prepared.parent() {
                TransactionStore::sync_directory(parent)?;
            }

            return Ok(Publication::AlreadyPublished);
        }

        if !current.holds(entry.before()) || !host.can_publish(entry)? {
            return Ok(Publication::Diverged);
        }

        let Some(expected) = entry.after() else {
            if !host.contains(entry.path())? {
                return Ok(Publication::Failed(
                    "its directory changed or leaves the repository".to_owned(),
                ));
            }

            if !host.can_publish(entry)? || !FileState::read(&path)?.holds(entry.before()) {
                return Ok(Publication::Diverged);
            }

            fs::remove_file(&path)?;
            Self::sync_parent(&path)?;

            if !FileState::read(&path)?.holds(None) {
                return Ok(Publication::Diverged);
            }

            return Ok(Publication::Published);
        };
        let result = store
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
            TemporaryFile::create(store.prepared_content(number)?, &result, permissions)?;
        drop(result);

        // Checked again as late as possible before the replacement.
        if !host.contains(entry.path())? {
            return Ok(Publication::Failed(
                "its directory changed or leaves the repository".to_owned(),
            ));
        }

        if !host.can_publish(entry)? || !FileState::read(&path)?.holds(entry.before()) {
            return Ok(Publication::Diverged);
        }

        temporary.replace(&path)?;

        if !FileState::read(&path)?.holds(Some(expected)) {
            return Ok(Publication::Diverged);
        }

        Ok(Publication::Published)
    }

    fn sync_parent(path: &Path) -> Result<(), Box<dyn Error>> {
        if let Some(parent) = path.parent() {
            TransactionStore::sync_directory(parent)?;
        }

        Ok(())
    }
}
