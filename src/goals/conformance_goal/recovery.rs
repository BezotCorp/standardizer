use std::error::Error;

use crate::{
    goals::{ConformancePipeline, TrackedStorage},
    tools::Biome,
    transactions::Transaction,
    versioning_system::{GitRepository, GitTransactionHost},
};

/// Recovery as run by `resume`, and by `fix` before it starts.
pub(crate) struct Recovery<'a> {
    repository: &'a GitRepository,
}

impl<'a> Recovery<'a> {
    pub(crate) fn new(repository: &'a GitRepository) -> Self {
        Self { repository }
    }

    /// The `resume` command.
    pub(crate) fn run() -> Result<(), Box<dyn Error>> {
        let repository = GitRepository::discover()?;
        let _lock = repository.fix_lock()?;

        eprintln!("standardizer: do not modify the repository while `resume` is running");

        if !Recovery::new(&repository).recover()? {
            eprintln!("standardizer: evaluating recovered files again");

            if !ConformancePipeline::new(&repository).correct()? {
                return Err("conformance failed after recovery".into());
            }
        }

        Ok(())
    }

    /// Whether the files are as the interrupted transaction left them, with
    /// nothing left to project again. The caller holds the correction lock.
    pub(crate) fn recover(&self) -> Result<bool, Box<dyn Error>> {
        if let Some(storage) = TrackedStorage::inspect(self.repository)? {
            storage.discard()?;

            eprintln!("standardizer: discarded unchanged transaction storage originating from Git");

            return Ok(false);
        }

        let host = GitTransactionHost::new(self.repository, |root, files| {
            Biome::validate(root, files, None)
        });
        let corrected = Transaction::recover(self.repository.root(), &host)?;

        Ok(corrected && !host.rejected() && !host.diverged())
    }
}
