use std::{error::Error, path::Path};

use crate::transactions::TransactionEntry;

/// What the engine needs from the repository holding the files. The engine knows
/// neither the versioning system nor the languages involved.
pub(crate) trait TransactionHost {
    /// Whether `path`, relative to the root, still belongs to the working tree
    /// through plain directories.
    fn contains(&self, path: &Path) -> Result<bool, Box<dyn Error>>;

    /// Validates every persisted versioning instruction before publication.
    fn validate_entries(&self, entries: &[TransactionEntry]) -> Result<(), Box<dyn Error>> {
        for entry in entries {
            self.validate_entry(entry).map_err(|error| {
                format!(
                    "invalid versioning instructions for {}: {error}",
                    entry.path().display()
                )
            })?;
        }

        Ok(())
    }

    /// Validates persisted versioning instructions before any publication.
    fn validate_entry(&self, entry: &TransactionEntry) -> Result<(), Box<dyn Error>>;

    /// Whether the repository still authorizes publication of this entry.
    fn can_publish(&self, entry: &TransactionEntry) -> Result<bool, Box<dyn Error>>;

    /// Records the published files. Called again after an interruption, so it
    /// must revalidate every file and accept what it already recorded.
    fn update_versioning(&self, entries: &[&TransactionEntry]) -> Result<(), Box<dyn Error>>;

    /// Whether versioning must be retried before discarding transaction data.
    fn requires_versioning_retry(&self) -> bool;

    /// Whether versioning requires a fresh projection.
    fn requires_reprojection(&self) -> bool;
}
