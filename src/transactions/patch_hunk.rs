/// One replaced range of a `BinaryPatch`.
#[derive(Debug, Eq, PartialEq)]
pub(crate) struct PatchHunk {
    offset: usize,
    removed: usize,
    inserted: Vec<u8>,
}

impl PatchHunk {
    pub(crate) fn new(offset: usize, removed: usize, inserted: Vec<u8>) -> Self {
        Self {
            offset,
            removed,
            inserted,
        }
    }

    /// Where the range starts in the original content.
    pub(crate) fn offset(&self) -> usize {
        self.offset
    }

    pub(crate) fn removed(&self) -> usize {
        self.removed
    }

    pub(crate) fn inserted(&self) -> &[u8] {
        &self.inserted
    }
}
