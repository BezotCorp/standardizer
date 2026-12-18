use std::path::{Path, PathBuf};

pub(crate) struct CargoPackage {
    owner: Option<PathBuf>,
    member: bool,
    detached: bool,
}

impl CargoPackage {
    /// `owner` is the workspace root governing the package, `member` whether the
    /// package belongs to it, and `detached` whether an empty `[workspace]` table
    /// is needed to make a standalone package its own root.
    pub(crate) fn new(owner: Option<PathBuf>, member: bool, detached: bool) -> Self {
        Self {
            owner,
            member,
            detached,
        }
    }

    pub(crate) fn owner(&self) -> Option<&Path> {
        self.owner.as_deref()
    }

    pub(crate) fn member(&self) -> bool {
        self.member
    }

    pub(crate) fn detached(&self) -> bool {
        self.detached
    }
}
