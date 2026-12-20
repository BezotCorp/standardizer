use std::error::Error;

use crate::{
    configuration::StandardizerDirectory,
    tools::Biome,
    transactions::Transaction,
    versioning_system::{GitRepository, GitTransactionHost},
};

/// What `fix` and `resume` both do first, the same way, while holding the
/// single correction lock of the working tree.
pub(crate) struct Recovery<'a> {
    repository: &'a GitRepository,
}

impl<'a> Recovery<'a> {
    pub(crate) fn new(repository: &'a GitRepository) -> Self {
        Self { repository }
    }

    /// Brings the index in line with the policy of `.standardizer`, then
    /// completes an interrupted transaction. Returns whether the files are as
    /// it left them, with nothing left to project again.
    pub(crate) fn prepare(&self) -> Result<bool, Box<dyn Error>> {
        let directory = StandardizerDirectory::new(self.repository);

        directory.protect()?;
        directory.verify_recovery()?;

        let host = GitTransactionHost::new(self.repository, |root, files| {
            Biome::validate(root, files, None)
        });
        let store = StandardizerDirectory::transaction_store(self.repository.root());
        let corrected = Transaction::recover(store, &host)?;

        Ok(corrected && !host.rejected() && !host.diverged())
    }
}
