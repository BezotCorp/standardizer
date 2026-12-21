use crate::versioning_system::{GitVersioning, VersioningStatus};

pub(crate) enum Versioning {
    Git(GitVersioning),
}

impl Versioning {
    pub(crate) fn status(&self) -> VersioningStatus {
        match self {
            Self::Git(versioning) => versioning.status(),
        }
    }

    pub(crate) fn git(&self) -> &GitVersioning {
        match self {
            Self::Git(versioning) => versioning,
        }
    }
}
