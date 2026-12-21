use crate::{
    rust_projects::{RustContext, RustInventory},
    versioning_system::GitRepository,
};
use std::{
    error::Error,
    path::{Path, PathBuf},
};

/// Where a tool runs: the repository, the project directory inside it and the
/// Rust toolchain the conventions select there. Resolving, displaying,
/// installing and running a tool all start from it, so that they designate
/// the same executable.
#[derive(Clone, Debug)]
pub(crate) struct ToolContext {
    repository: Option<PathBuf>,
    rust: RustContext,
    error: Option<String>,
}

impl ToolContext {
    pub(crate) fn new(repository: Option<PathBuf>, rust: RustContext) -> Self {
        Self {
            repository,
            rust,
            error: None,
        }
    }

    /// The context of `directory`: the conventions of the repository holding
    /// it, or the native resolution outside a repository. A configuration that
    /// cannot be read leaves the native resolution, with a warning.
    pub(crate) fn of(directory: &Path) -> Self {
        let native = |repository: Option<PathBuf>| {
            Self::new(
                repository,
                RustContext::new(directory.to_path_buf(), None, None),
            )
        };
        let Ok(repository) = GitRepository::discover_from(directory) else {
            return native(None);
        };
        let root = repository.root().to_path_buf();

        match Self::governed(&repository, directory) {
            Ok(rust) => Self::new(Some(root), rust),
            Err(error) => {
                eprintln!(
                    "standardizer: the conventions of {} are ignored: {error}",
                    root.display()
                );

                Self {
                    error: Some(error.to_string()),
                    ..native(Some(root))
                }
            }
        }
    }

    fn governed(
        repository: &GitRepository,
        directory: &Path,
    ) -> Result<RustContext, Box<dyn Error>> {
        let root = repository.root();
        let relative = directory
            .canonicalize()?
            .strip_prefix(root.canonicalize()?)?
            .to_path_buf();
        Ok(RustInventory::load(repository)?
            .resolution()
            .context(root, &relative))
    }

    /// The root of the repository, where project tools are installed.
    pub(crate) fn repository(&self) -> Option<&Path> {
        self.repository.as_deref()
    }

    pub(crate) fn checked_rust(&self) -> Result<&RustContext, Box<dyn Error>> {
        if let Some(error) = &self.error {
            return Err(error.clone().into());
        }

        Ok(&self.rust)
    }

    pub(crate) fn rust(&self) -> &RustContext {
        &self.rust
    }

    /// The context as a person reads it.
    pub(crate) fn description(&self) -> String {
        let toolchain = self.rust.toolchain().map_or_else(
            || "native selection".to_owned(),
            |toolchain| format!("toolchain {toolchain}"),
        );

        format!("{} ({toolchain})", self.rust.directory().display())
    }
}
