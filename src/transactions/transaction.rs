use crate::transactions::{
    FilePublisher, PlannedChange, Publication, TransactionEntry, TransactionHost, TransactionPhase,
    TransactionStore,
};
use std::{
    error::Error,
    path::{Path, PathBuf},
};

/// The common engine modifying files. A transaction is persisted before the
/// first file changes, so that an interrupted one can be completed. It is not
/// atomic across files.
pub(crate) struct Transaction {
    root: PathBuf,
    store: TransactionStore,
}

impl Transaction {
    /// Starts the preparation in memory. The caller holds the correction lock
    /// and has recovered any interrupted transaction.
    pub(crate) fn begin(root: &Path) -> Result<Self, Box<dyn Error>> {
        let store = TransactionStore::new(root);

        store.advance(TransactionPhase::PreparingInMemory)?;

        Ok(Self {
            root: root.to_path_buf(),
            store,
        })
    }

    /// Ends a transaction that modified nothing.
    pub(crate) fn discard(self) -> Result<(), Box<dyn Error>> {
        Self::clean(&self.store)
    }

    /// Persists, applies and versions `changes`. Returns what happened to each
    /// of them, in the same order.
    pub(crate) fn commit(
        self,
        host: &dyn TransactionHost,
        changes: Vec<PlannedChange>,
    ) -> Result<Vec<Publication>, Box<dyn Error>> {
        if changes.is_empty() {
            self.discard()?;

            return Ok(Vec::new());
        }

        let mut paths = std::collections::BTreeSet::new();

        for entry in &changes {
            TransactionStore::validate_destination(entry.path())?;

            if !paths.insert(entry.path()) {
                return Err(format!(
                    "multiple transaction entries for {}",
                    entry.path().display()
                )
                .into());
            }
        }

        self.store.advance(TransactionPhase::PreparedInMemory)?;
        self.store
            .advance(TransactionPhase::PersistingTransaction)?;
        drop(paths);

        self.store.persist(changes)?;

        let entries = self.store.load()?;

        self.store.advance(TransactionPhase::TransactionPersisted)?;

        Self::complete(
            &self.root,
            &self.store,
            host,
            &entries,
            TransactionPhase::TransactionPersisted,
        )
    }

    /// The single recovery of an interrupted transaction, used by `resume` and
    /// by `fix`. The caller holds the correction lock. Returns whether every
    /// file could be written.
    pub(crate) fn recover(root: &Path, host: &dyn TransactionHost) -> Result<bool, Box<dyn Error>> {
        let store = TransactionStore::new(root);
        let Some(phase) = store.phase()? else {
            // Possibly empty directories left by an interrupted end.
            let pending = store.reprojection_required()?;
            Self::clean(&store)?;

            return Ok(!pending);
        };

        eprintln!(
            "standardizer: recovering the interrupted transaction ({})",
            phase.marker()
        );

        // Before this phase no file was modified and the preparation, held in
        // memory, is lost.
        if phase.modified_nothing() {
            store.require_reprojection()?;
            Self::clean(&store)?;
            eprintln!("standardizer: its incomplete preparation will be recomputed");

            return Ok(false);
        }

        let mut corrected = true;

        if phase.is_versioned() {
            store.require_reprojection()?;

            if !phase.is_completed() {
                store.advance(TransactionPhase::TransactionCompleted)?;
            }

            Self::clean(&store)?;
        } else {
            let entries = store.load()?;
            let publications = Self::complete(root, &store, host, &entries, phase)?;

            for (entry, publication) in entries.iter().zip(publications) {
                publication.report(
                    entry.path(),
                    "changed since the interruption; evaluating it again",
                );
                corrected &= !publication.is_failed() && !publication.is_diverged();
            }
        }

        corrected &= !store.reprojection_required()?;

        if corrected {
            eprintln!("standardizer: recovery completed");
        } else {
            eprintln!("standardizer: recovery requires a fresh projection");
        }

        Ok(corrected)
    }

    fn complete(
        root: &Path,
        store: &TransactionStore,
        host: &dyn TransactionHost,
        entries: &[TransactionEntry],
        phase: TransactionPhase,
    ) -> Result<Vec<Publication>, Box<dyn Error>> {
        for entry in entries {
            host.validate_entry(entry).map_err(|error| {
                format!(
                    "invalid versioning instructions for {}: {error}",
                    entry.path().display()
                )
            })?;
        }

        let publications: Vec<Publication>;

        if !phase.is_applied() {
            store.advance(TransactionPhase::ApplyingChanges)?;
            publications = entries
                .iter()
                .enumerate()
                .map(|(number, entry)| FilePublisher::publish(root, store, host, number, entry))
                .collect();

            if !publications.iter().any(Publication::is_failed) {
                store.advance(TransactionPhase::ChangesApplied)?;
            }
        } else {
            publications = entries
                .iter()
                .map(|entry| FilePublisher::verify(root, host, entry))
                .collect::<Vec<_>>();
        }

        let failed = publications.iter().any(Publication::is_failed);

        if publications.iter().any(Publication::is_diverged) {
            store.require_reprojection()?;
        }

        if !failed {
            store.advance(TransactionPhase::UpdatingVersioning)?;
        }

        let eligible = entries
            .iter()
            .zip(&publications)
            .filter(|(_, publication)| !publication.is_failed() && !publication.is_diverged())
            .map(|(entry, _)| entry)
            .collect::<Vec<_>>();

        if failed {
            for (entry, publication) in entries.iter().zip(&publications) {
                publication.report(entry.path(), "changed since preparation");
            }
        }

        if !eligible.is_empty() {
            host.update_versioning(&eligible)?;
        }

        if host.requires_reprojection() {
            store.require_reprojection()?;
        }

        if failed {
            return Err("transaction incomplete; run standardizer resume".into());
        }

        store.advance(TransactionPhase::VersioningUpdated)?;
        store.advance(TransactionPhase::TransactionCompleted)?;
        Self::clean(store)?;

        Ok(publications)
    }

    /// Removes the data, then the marker. The next transaction only starts once
    /// this thread has finished, so it cannot remove newer data.
    fn clean(store: &TransactionStore) -> Result<(), Box<dyn Error>> {
        store.clean_entries()?;

        Ok(store.close()?)
    }
}
