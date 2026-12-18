use std::path::Path;

/// What happened to one file of a transaction.
#[derive(Clone, Debug, Eq, PartialEq)]
pub(crate) enum Publication {
    Published,
    /// The expected content was already there.
    AlreadyPublished,
    /// The file is neither as it was planned nor as expected: it was left as is.
    Diverged,
    Failed(String),
}

impl Publication {
    /// The directory of the file is no longer a plain directory of the repository.
    pub(crate) fn directory_changed() -> Self {
        Self::Failed("its directory changed or leaves the repository".to_owned())
    }

    pub(crate) fn is_published(&self) -> bool {
        matches!(self, Self::Published)
    }

    pub(crate) fn is_diverged(&self) -> bool {
        matches!(self, Self::Diverged)
    }

    pub(crate) fn is_failed(&self) -> bool {
        matches!(self, Self::Failed(_))
    }

    /// Whether the expected content is available for versioning.
    pub(crate) fn is_versionable(&self) -> bool {
        matches!(self, Self::Published | Self::AlreadyPublished)
    }

    /// Tells what happened to `path`. `divergence` says what comes next for a
    /// file left as is.
    pub(crate) fn report(&self, path: &Path, divergence: &str) {
        let path = path.display();

        match self {
            Self::Published => eprintln!("standardizer: corrected {path}"),
            Self::AlreadyPublished => {}
            Self::Diverged => eprintln!("standardizer: {path} {divergence}"),
            Self::Failed(reason) => eprintln!("standardizer: cannot correct {path}: {reason}"),
        }
    }
}
