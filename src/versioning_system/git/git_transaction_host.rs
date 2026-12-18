use std::{cell::Cell, error::Error, path::Path};

use crate::{
    transactions::{TransactionEntry, TransactionHost},
    versioning_system::{GitRepository, StagingInstruction},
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
    fn requires_versioning_retry(&self) -> bool {
        self.rejected()
    }

    fn requires_reprojection(&self) -> bool {
        self.diverged() || self.rejected()
    }

    fn contains(&self, path: &Path) -> Result<bool, Box<dyn Error>> {
        self.repository.contains_parents(path)
    }

    fn validate_entry(&self, entry: &TransactionEntry) -> Result<(), Box<dyn Error>> {
        StagingInstruction::decode(entry.versioning())?;

        Ok(())
    }

    fn can_publish(&self, entry: &TransactionEntry) -> Result<bool, Box<dyn Error>> {
        let instruction = StagingInstruction::decode(entry.versioning())?;

        match instruction.request().required_entry() {
            Some(observed) => self.repository.matches_entry(entry.path(), observed),
            None => Ok(true),
        }
    }

    /// Formatted sources are validated first: none is staged if one is invalid.
    fn update_versioning(&self, entries: &[&TransactionEntry]) -> Result<(), Box<dyn Error>> {
        let instructions = entries
            .iter()
            .map(|entry| Ok((entry, StagingInstruction::decode(entry.versioning())?)))
            .collect::<Result<Vec<_>, Box<dyn Error>>>()?;

        let validated: Vec<&Path> = instructions
            .iter()
            .filter(|(_, instruction)| instruction.requires_validation())
            .map(|(entry, _)| entry.path())
            .collect();

        let valid = validated.is_empty() || (self.validate)(self.repository.root(), &validated)?;

        if !valid {
            self.rejected.set(true);
        }

        for (entry, instruction) in instructions {
            if instruction.staging_allowed()
                && (valid || !instruction.requires_validation())
                && self.repository.stage(entry, instruction.into_request())?
            {
                self.diverged.set(true);
            }
        }

        Ok(())
    }
}
