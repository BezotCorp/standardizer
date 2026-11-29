#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum ManagedToolState {
    NotInstalled,
    Ready,
    Invalid,
}

impl ManagedToolState {
    pub(crate) fn is_installed(self) -> bool {
        !matches!(self, Self::NotInstalled)
    }

    pub(crate) fn is_ready(self) -> bool {
        matches!(self, Self::Ready)
    }
}
