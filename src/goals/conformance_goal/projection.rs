use crate::{tools::Biome, transactions::PlannedChange};

/// The changes a projection composed in memory, native corrections first,
/// and what publishing them depends on.
pub(crate) struct Projection {
    pub(crate) changes: Vec<PlannedChange>,
    /// The leading changes that are native corrections.
    pub(crate) natives: usize,
    pub(crate) passed: bool,
    pub(crate) biome: Option<Biome>,
}
