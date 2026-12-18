use crate::rust_projects::RustVersion;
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

    /// Uses the installed compiler, falling back only to an explicitly
    /// specified release. Nothing is ever downloaded.
    pub(crate) fn rust_version(&self) -> Option<RustVersion> {
        let installed = self
            .command(Path::new("rustc"))
            .arg("--version")
            .output()
            .ok()
            .filter(|output| output.status.success())
            .and_then(|output| String::from_utf8(output.stdout).ok())
            .and_then(|text| {
                let version = text.split_whitespace().nth(1)?;
                RustVersion::parse(version.split('-').next()?)
            });

        installed.or_else(|| {
            let toolchain = self.toolchain()?;

            // A fully specified release has an unambiguous version even
            // when it is not installed. A partial channel does not.
            if toolchain.split('.').count() == 3 {
                RustVersion::parse(toolchain)
            } else {
                None
            }
        })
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
