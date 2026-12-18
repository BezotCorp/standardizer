use std::{
    collections::HashMap,
    error::Error,
    fs, io,
    path::{Path, PathBuf},
};

use crate::{
    configuration::StandardizerDirectory,
    durable_filesystem,
    transactions::TransactionStore,
    versioning_system::{GitIndexEntry, GitRepository},
};

/// Transaction storage originating from Git rather than this working copy.
/// Only the initially observed, unchanged entries may be discarded.
pub(crate) struct TrackedStorage<'a> {
    repository: &'a GitRepository,
    delivered: HashMap<PathBuf, GitIndexEntry>,
    files: Vec<PathBuf>,
    /// In postorder: a directory comes after what it contains.
    directories: Vec<PathBuf>,
}

impl<'a> TrackedStorage<'a> {
    fn locations() -> [&'static Path; 2] {
        [
            Path::new(StandardizerDirectory::TRANSACTIONS_PATH),
            Path::new(StandardizerDirectory::PREPARED_PATH),
        ]
    }

    pub(crate) fn inspect(repository: &'a GitRepository) -> Result<Option<Self>, Box<dyn Error>> {
        let mut delivered = HashMap::new();

        for location in Self::locations() {
            for path in repository.tracked_paths(location)? {
                let observed = repository.index_entry(&path)?.ok_or_else(|| {
                    format!("missing transaction index entry: {}", path.display())
                })?;

                delivered.insert(path, observed);
            }
        }

        if delivered.is_empty() {
            return Ok(None);
        }

        let mut storage = Self {
            repository,
            delivered,
            files: Vec::new(),
            directories: Vec::new(),
        };

        for location in Self::locations() {
            storage.collect(location)?;
        }

        storage.ensure_index_unchanged()?;

        Ok(Some(storage))
    }

    /// Discards only the inspected storage and requires a fresh projection.
    pub(crate) fn discard(self) -> Result<(), Box<dyn Error>> {
        let root = self.repository.root();

        StandardizerDirectory::new(self.repository).ensure_excluded()?;

        self.ensure_index_unchanged()?;

        for path in &self.files {
            self.ensure_unchanged(path)?;
        }

        for path in &self.files {
            self.ensure_unchanged(path)?;

            let absolute = root.join(path);
            fs::remove_file(&absolute)?;

            if let Some(parent) = absolute.parent() {
                durable_filesystem::sync_directory(parent)?;
            }
        }

        for directory in &self.directories {
            if !self.repository.contains_directory(directory)? {
                return Err(
                    format!("transaction directory changed: {}", directory.display()).into(),
                );
            }

            let absolute = root.join(directory);
            fs::remove_dir(&absolute)?;

            if let Some(parent) = absolute.parent() {
                durable_filesystem::sync_directory(parent)?;
            }
        }

        self.ensure_index_unchanged()?;

        TransactionStore::new(root).require_reprojection()?;

        for (path, observed) in &self.delivered {
            self.repository.untrack_observed(path, observed)?;
        }

        for location in Self::locations() {
            if self.repository.tracks(location)? {
                return Err(format!("new tracked transaction data: {}", location.display()).into());
            }
        }

        Ok(())
    }

    /// Checks the identity of every tracked entry, including missing files.
    fn ensure_index_unchanged(&self) -> Result<(), Box<dyn Error>> {
        let mut count = 0;

        for location in Self::locations() {
            for path in self.repository.tracked_paths(location)? {
                let observed = self.delivered.get(&path);
                let current = self.repository.index_entry(&path)?;

                if observed.is_none() || current.as_ref() != observed {
                    return Err(format!("transaction index changed: {}", path.display()).into());
                }

                count += 1;
            }
        }

        if count != self.delivered.len() {
            return Err("transaction index entries changed".into());
        }

        Ok(())
    }

    fn ensure_unchanged(&self, path: &Path) -> Result<(), Box<dyn Error>> {
        let changed = || format!("transaction storage changed: {}", path.display());

        let observed = self.delivered.get(path).ok_or_else(changed)?;

        if !self.repository.contains_file(path)?
            || self.repository.index_entry(path)?.as_ref() != Some(observed)
            || !self.repository.matches_entry(path, observed)?
        {
            return Err(changed().into());
        }

        Ok(())
    }

    fn collect(&mut self, directory: &Path) -> Result<(), Box<dyn Error>> {
        let absolute = self.repository.root().join(directory);

        match fs::symlink_metadata(&absolute) {
            Ok(metadata) => {
                if !metadata.file_type().is_dir()
                    || !self.repository.contains_directory(directory)?
                {
                    return Err(
                        format!("invalid transaction storage: {}", directory.display()).into(),
                    );
                }
            }
            Err(error) if error.kind() == io::ErrorKind::NotFound => return Ok(()),
            Err(error) => return Err(error.into()),
        }

        if !self
            .delivered
            .keys()
            .any(|path| path.starts_with(directory))
        {
            return Err(format!("local transaction directory: {}", directory.display()).into());
        }

        for entry in fs::read_dir(&absolute)? {
            let entry = entry?;
            let path = directory.join(entry.file_name());
            let kind = entry.file_type()?;

            if kind.is_dir() {
                self.collect(&path)?;
                continue;
            }

            if !kind.is_file() || !self.delivered.contains_key(&path) {
                return Err(format!("local transaction data: {}", path.display()).into());
            }

            self.ensure_unchanged(&path)?;
            self.files.push(path);
        }

        self.directories.push(directory.to_path_buf());

        Ok(())
    }
}
