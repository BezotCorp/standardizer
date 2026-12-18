use crate::{tools::Biome, transactions::PlannedChange};

/// The changes a projection plans, and what they depend on.
pub(crate) struct Projection {
    pub(crate) changes: Vec<PlannedChange>,
    /// The leading changes that are native corrections.
    pub(crate) natives: usize,
    pub(crate) passed: bool,
    pub(crate) biome: Option<Biome>,
}
