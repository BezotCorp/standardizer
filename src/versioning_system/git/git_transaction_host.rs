use std::{cell::Cell, error::Error, path::Path};

use crate::{
    transactions::{TransactionEntry, TransactionHost},
    versioning_system::{GitRepository, StagingRequest},
};

/// Connects the transaction engine to a Git working tree.
pub(crate) struct GitTransactionHost<'a> {
    repository: &'a GitRepository,
    validate: Box<dyn Fn(&Path, &[&Path]) -> Result<bool, Box<dyn Error>> + 'a>,
    rejected: Cell<bool>,
    diverged: Cell<bool>,
}

impl<'a> GitTransactionHost<'a> {
    pub(crate) fn new(
        repository: &'a GitRepository,
        validate: impl Fn(&Path, &[&Path]) -> Result<bool, Box<dyn Error>> + 'a,
    ) -> Self {
        Self {
            repository,
            validate: Box::new(validate),
            rejected: Cell::new(false),
            diverged: Cell::new(false),
        }
    }

    /// Whether a published result was found invalid before being versioned.
    pub(crate) fn rejected(&self) -> bool {
        self.rejected.get()
    }

    pub(crate) fn diverged(&self) -> bool {
        self.diverged.get()
    }
}

impl TransactionHost for GitTransactionHost<'_> {
    fn requires_reprojection(&self) -> bool {
        self.diverged() || self.rejected()
    }

    fn contains(&self, path: &Path) -> Result<bool, Box<dyn Error>> {
        self.repository.contains_parents(path)
    }

    fn validate_entry(&self, entry: &TransactionEntry) -> Result<(), Box<dyn Error>> {
        StagingRequest::decode_with_validation(entry.versioning())?;

        Ok(())
    }

    fn can_publish(&self, entry: &TransactionEntry) -> Result<bool, Box<dyn Error>> {
        let (request, _) = StagingRequest::decode_with_validation(entry.versioning())?;

        match request {
            StagingRequest::Native(observed) | StagingRequest::Formatted(observed) => {
                self.repository.matches_entry(entry.path(), &observed)
            }
            StagingRequest::Never | StagingRequest::Administered(_) => Ok(true),
        }
    }

    /// Formatted sources are validated first: none is staged if one is invalid.
    fn update_versioning(&self, entries: &[&TransactionEntry]) -> Result<(), Box<dyn Error>> {
        let requests = entries
            .iter()
            .map(|entry| {
                let (request, validation) =
                    StagingRequest::decode_with_validation(entry.versioning())?;

                Ok((entry, request, validation))
            })
            .collect::<Result<Vec<_>, Box<dyn Error>>>()?;

        let formatted: Vec<&Path> = requests
            .iter()
            .filter(|(_, _, validation)| *validation)
            .map(|(entry, _, _)| entry.path())
            .collect();

        let valid = formatted.is_empty() || (self.validate)(self.repository.root(), &formatted)?;

        if !valid {
            self.rejected.set(true);
        }

        for (entry, request, validation) in requests {
            if StagingRequest::staging_allowed(entry.versioning()) && (valid || !validation) {
                if self.repository.stage(entry, request)? {
                    self.diverged.set(true);
                }
            }
        }

        Ok(())
    }
}
