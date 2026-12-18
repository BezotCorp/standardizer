/// The progress of a transaction, each phase being recorded by an empty marker
/// file. The declaration order is the order of the phases.
#[derive(Clone, Copy, Debug, Eq, Ord, PartialEq, PartialOrd)]
pub(crate) enum TransactionPhase {
    PreparingInMemory,
    PreparedInMemory,
    PersistingTransaction,
    TransactionPersisted,
    ApplyingChanges,
    ChangesApplied,
    UpdatingVersioning,
    VersioningUpdated,
    TransactionCompleted,
}

impl TransactionPhase {
    pub(crate) const ALL: [Self; 9] = [
        Self::PreparingInMemory,
        Self::PreparedInMemory,
        Self::PersistingTransaction,
        Self::TransactionPersisted,
        Self::ApplyingChanges,
        Self::ChangesApplied,
        Self::UpdatingVersioning,
        Self::VersioningUpdated,
        Self::TransactionCompleted,
    ];

    /// Before this phase, no file of the working tree was modified.
    pub(crate) fn modified_nothing(self) -> bool {
        self < Self::TransactionPersisted
    }

    pub(crate) fn is_applied(self) -> bool {
        self >= Self::ChangesApplied
    }

    pub(crate) fn is_versioned(self) -> bool {
        self >= Self::VersioningUpdated
    }

    pub(crate) fn is_completed(self) -> bool {
        self == Self::TransactionCompleted
    }

    pub(crate) fn earlier(self) -> impl Iterator<Item = Self> {
        Self::ALL.into_iter().filter(move |phase| *phase < self)
    }

    pub(crate) fn marker(self) -> &'static str {
        match self {
            Self::PreparingInMemory => "preparing_in_memory",
            Self::PreparedInMemory => "prepared_in_memory",
            Self::PersistingTransaction => "persisting_transaction",
            Self::TransactionPersisted => "transaction_persisted",
            Self::ApplyingChanges => "applying_changes",
            Self::ChangesApplied => "changes_applied",
            Self::UpdatingVersioning => "updating_versioning",
            Self::VersioningUpdated => "versioning_updated",
            Self::TransactionCompleted => "transaction_completed",
        }
    }
}
