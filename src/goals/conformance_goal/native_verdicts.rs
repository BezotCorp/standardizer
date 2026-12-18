use std::{collections::BTreeSet, error::Error};

use crate::{transactions::PlannedChange, versioning_system::StagingInstruction};

/// What the formatters found about the native corrections they processed, by
/// the position of each correction.
#[derive(Default)]
pub(crate) struct NativeVerdicts {
    validated: BTreeSet<usize>,
    failed: BTreeSet<usize>,
}

impl NativeVerdicts {
    /// Biome checked the correction, so it must be validated once published.
    pub(crate) fn require_validation(&mut self, number: usize) {
        self.validated.insert(number);
    }

    /// A formatter could not process the correction.
    pub(crate) fn fail(&mut self, number: usize) {
        self.failed.insert(number);
    }

    /// Adjusts the staging instruction of every correction. A correction is
    /// staged unless it failed, or unless some file failed and the team does not
    /// administer it.
    pub(crate) fn settle(
        &self,
        native: &mut [PlannedChange],
        passed: bool,
    ) -> Result<(), Box<dyn Error>> {
        for (number, change) in native.iter_mut().enumerate() {
            let instruction = StagingInstruction::decode(change.versioning())?;
            let requires_validation = self.validated.contains(&number);
            let valid = !self.failed.contains(&number);
            let eligible = valid && (passed || instruction.request().is_administered());
            let unstaged = !eligible && (requires_validation || !valid);

            if !requires_validation && !unstaged {
                continue;
            }

            let mut settled = instruction;

            if requires_validation {
                settled = settled.with_validation();
            }

            if unstaged {
                settled = settled.without_staging();
            }

            change.replace_versioning(settled.encode());
        }

        Ok(())
    }
}
