use std::{error::Error, path::Path};

use crate::transactions::{
    FilePublisher, PlannedChange, Publication, TransactionEntry, TransactionHost, TransactionPhase,
    TransactionStore,
};

/// The common engine modifying files. A transaction is persisted before the
/// first file changes, so that an interrupted one can be completed. It is not
/// atomic across files.
pub(crate) struct Transaction {
    store: TransactionStore,
}

impl Transaction {
    /// Starts the preparation in memory. The caller holds the correction lock
    /// and has recovered any interrupted transaction.
    pub(crate) fn begin(store: TransactionStore) -> Result<Self, Box<dyn Error>> {
        store.advance(TransactionPhase::PreparingInMemory)?;

        Ok(Self { store })
    }

    /// Ends a transaction that modified nothing.
    pub(crate) fn discard(self) -> Result<(), Box<dyn Error>> {
        Ok(self.store.clean()?)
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

        self.store.validate_changes(&changes)?;

        for change in &changes {
            host.validate(change.path(), change.versioning())
                .map_err(|error| Self::invalid(change.path(), error))?;
        }

        let entries = self.persist(changes)?;

        self.complete(host, &entries, TransactionPhase::TransactionPersisted)
    }

    /// The single recovery of an interrupted transaction, used by `resume` and
    /// by `fix`. The caller holds the correction lock. Returns whether every
    /// file could be written.
    pub(crate) fn recover(
        store: TransactionStore,
        host: &dyn TransactionHost,
    ) -> Result<bool, Box<dyn Error>> {
        Self { store }.resume(host)
    }

    fn invalid(path: &Path, error: Box<dyn Error>) -> Box<dyn Error> {
        format!("invalid transaction entry for {}: {error}", path.display()).into()
    }

    fn resume(&self, host: &dyn TransactionHost) -> Result<bool, Box<dyn Error>> {
        let store = &self.store;
        let Some(phase) = store.phase()? else {
            // Possibly empty directories left by an interrupted end.
            let pending = store.reprojection_required()?;
            store.clean()?;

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
            store.clean()?;
            eprintln!("standardizer: its incomplete preparation will be recomputed");

            return Ok(false);
        }

        let mut corrected = true;

        if phase.is_versioned() {
            if phase.is_completed() {
                store.clean()?;
            } else {
                store.complete_cleanup()?;
            }
        } else {
            let entries = store.load()?;
            let publications = self.complete(host, &entries, phase)?;

            for (entry, publication) in entries.iter().zip(publications) {
                publication.report(
                    entry.path(),
                    "changed since the interruption; evaluating it again",
                );
                corrected &= publication.is_versionable();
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
        &self,
        host: &dyn TransactionHost,
        entries: &[TransactionEntry],
        phase: TransactionPhase,
    ) -> Result<Vec<Publication>, Box<dyn Error>> {
        for entry in entries {
            host.validate(entry.path(), entry.versioning())
                .map_err(|error| Self::invalid(entry.path(), error))?;
        }

        let publications = self.publish(host, entries, phase)?;

        let failed = publications.iter().any(Publication::is_failed);

        if publications.iter().any(Publication::is_diverged) {
            self.store.require_reprojection()?;
        }

        if !failed {
            self.store.advance(TransactionPhase::UpdatingVersioning)?;
        }

        Self::update_versioning(host, entries, &publications, failed)?;

        if host.requires_reprojection() {
            self.store.require_reprojection()?;
        }

        if failed {
            return Err("transaction incomplete; run standardizer resume".into());
        }

        if host.requires_versioning_retry() {
            return Err("published corrections require validation; run standardizer resume".into());
        }

        self.store.finalize()?;

        Ok(publications)
    }

    /// Persists the preparation before allowing publication.
    fn persist(
        &self,
        changes: Vec<PlannedChange>,
    ) -> Result<Vec<TransactionEntry>, Box<dyn Error>> {
        self.store.advance(TransactionPhase::PreparedInMemory)?;
        self.store
            .advance(TransactionPhase::PersistingTransaction)?;
        self.store.persist(changes)?;

        let entries = self.store.load()?;

        self.store.advance(TransactionPhase::TransactionPersisted)?;

        Ok(entries)
    }

    /// Publishes pending changes or verifies previously published files.
    fn publish(
        &self,
        host: &dyn TransactionHost,
        entries: &[TransactionEntry],
        phase: TransactionPhase,
    ) -> Result<Vec<Publication>, Box<dyn Error>> {
        let publisher = FilePublisher::new(self.store.root(), &self.store, host);

        if phase.is_applied() {
            return Ok(entries
                .iter()
                .map(|entry| publisher.verify(entry))
                .collect());
        }

        self.store.advance(TransactionPhase::ApplyingChanges)?;

        let publications = entries
            .iter()
            .enumerate()
            .map(|(number, entry)| publisher.publish(number, entry))
            .collect::<Vec<_>>();

        if !publications.iter().any(Publication::is_failed) {
            self.store.advance(TransactionPhase::ChangesApplied)?;
        }

        Ok(publications)
    }

    /// Versions eligible publications, including successful partial results.
    fn update_versioning(
        host: &dyn TransactionHost,
        entries: &[TransactionEntry],
        publications: &[Publication],
        failed: bool,
    ) -> Result<(), Box<dyn Error>> {
        let eligible = entries
            .iter()
            .zip(publications)
            .filter(|(_, publication)| publication.is_versionable())
            .map(|(entry, _)| entry)
            .collect::<Vec<_>>();

        if failed {
            for (entry, publication) in entries.iter().zip(publications) {
                publication.report(entry.path(), "changed since preparation");
            }
        }

        if !eligible.is_empty() {
            host.update_versioning(&eligible)?;
        }

        Ok(())
    }
}
