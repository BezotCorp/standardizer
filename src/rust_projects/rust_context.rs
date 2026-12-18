use std::{
    path::{Path, PathBuf},
    process::Command,
};

/// Where and with what a Rust tool must run for one file.
#[derive(Clone, Debug)]
pub(crate) struct RustContext {
    directory: PathBuf,
    toolchain: Option<String>,
    edition: Option<String>,
}

impl RustContext {
    pub(crate) fn new(
        directory: PathBuf,
        toolchain: Option<String>,
        edition: Option<String>,
    ) -> Self {
        Self {
            directory,
            toolchain,
            edition,
        }
    }

    pub(crate) fn directory(&self) -> &Path {
        &self.directory
    }

    pub(crate) fn toolchain(&self) -> Option<&str> {
        self.toolchain.as_deref()
    }

    pub(crate) fn edition(&self) -> Option<&str> {
        self.edition.as_deref()
    }

    /// Rustup proxies select the toolchain from the working directory and are
    /// never allowed to download one.
    pub(crate) fn command(&self, executable: &Path) -> Command {
        let mut command = Command::new(executable);

        command.current_dir(&self.directory);
        command.env("RUSTUP_AUTO_INSTALL", "0");

        if let Some(toolchain) = &self.toolchain {
            command.env("RUSTUP_TOOLCHAIN", toolchain);
        }

        command
    }
}
