use std::{cell::Cell, error::Error, path::Path};

use crate::{
    configuration::StandardizerDirectory,
    transactions::{TransactionEntry, TransactionHost},
    versioning_system::{GitRepository, StagingInstruction},
};

/// Connects the transaction engine to a Git working tree.
pub(crate) struct GitTransactionHost<'a, F> {
    repository: &'a GitRepository,
    validate: F,
    rejected: Cell<bool>,
    diverged: Cell<bool>,
}

impl<'a, F> GitTransactionHost<'a, F>
where
    F: Fn(&Path, &[&Path]) -> Result<bool, Box<dyn Error>>,
{
    pub(crate) fn new(repository: &'a GitRepository, validate: F) -> Self {
        Self {
            repository,
            validate,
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

impl<F> TransactionHost for GitTransactionHost<'_, F>
where
    F: Fn(&Path, &[&Path]) -> Result<bool, Box<dyn Error>>,
{
    fn requires_versioning_retry(&self) -> bool {
        self.rejected()
    }

    fn requires_reprojection(&self) -> bool {
        self.diverged()
    }

    fn contains(&self, path: &Path) -> Result<bool, Box<dyn Error>> {
        self.repository.contains_parents(path)
    }

    /// Neither Git internals nor local Standardizer data are corrected.
    fn validate(&self, path: &Path, versioning: &[u8]) -> Result<(), Box<dyn Error>> {
        if path
            .components()
            .any(|component| component.as_os_str().eq_ignore_ascii_case(".git"))
        {
            return Err("the destination targets Git internals".into());
        }

        if StandardizerDirectory::is_local(path) {
            return Err("the destination targets local Standardizer data".into());
        }

        StagingInstruction::decode(versioning)?;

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
            if (valid || !instruction.requires_validation())
                && self.repository.stage(entry, instruction.into_request())?
            {
                self.diverged.set(true);
            }
        }

        Ok(())
    }
}
