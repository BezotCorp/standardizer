use crate::transactions::PlannedChange;

/// The formatter results projected in memory, and whether every file passed.
pub(crate) struct Formatting {
    changes: Vec<PlannedChange>,
    passed: bool,
}

impl Formatting {
    pub(crate) fn new(changes: Vec<PlannedChange>, passed: bool) -> Self {
        Self { changes, passed }
    }

    pub(crate) fn into_parts(self) -> (Vec<PlannedChange>, bool) {
        (self.changes, self.passed)
    }
}
