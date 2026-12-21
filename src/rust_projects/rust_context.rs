use crate::{
    rust_projects::{RustEdition, RustVersion},
    tools::ExecutableSearch,
};
use std::{
    error::Error,
    io,
    path::{Path, PathBuf},
    process::Command,
};

/// Where and with what toolchain a Rust tool runs for one directory, and the
/// edition it formats with.
///
/// A selected toolchain is resolved explicitly through Rustup, so that an
/// executable found first in `PATH` cannot stand in for it. Without one, the
/// tool resolves natively, as running it in the directory would. Nothing is
/// ever downloaded.
#[derive(Clone, Debug, Eq, Ord, PartialEq, PartialOrd)]
pub(crate) struct RustContext {
    directory: PathBuf,
    toolchain: Option<String>,
    edition: Option<RustEdition>,
}

impl RustContext {
    pub(crate) fn new(
        directory: PathBuf,
        toolchain: Option<String>,
        edition: Option<RustEdition>,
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

    pub(crate) fn edition(&self) -> Option<RustEdition> {
        self.edition
    }

    /// The executable of `tool` that runs here: the one of the selected
    /// toolchain, or else every candidate the native resolution would try, in
    /// order.
    pub(crate) fn executables(&self, tool: &str) -> Result<Vec<PathBuf>, Box<dyn Error>> {
        if self.toolchain.is_none() {
            let name = if cfg!(windows) {
                format!("{tool}.exe")
            } else {
                tool.to_owned()
            };

            return Ok(ExecutableSearch::on_path(&[&name]));
        }

        let output = match self.rustup(&["which", tool]).output() {
            Ok(output) => output,
            Err(error) if error.kind() == io::ErrorKind::NotFound => return Ok(Vec::new()),
            Err(error) => return Err(error.into()),
        };

        if !output.status.success() {
            return Ok(Vec::new());
        }

        let path = PathBuf::from(String::from_utf8(output.stdout)?.trim());

        Ok(if path.is_file() {
            vec![path]
        } else {
            Vec::new()
        })
    }

    /// Runs `executable` here. Rustup proxies keep the selection and are never
    /// allowed to download a toolchain.
    pub(crate) fn command(&self, executable: &Path) -> Command {
        let mut command = Command::new(executable);

        command.current_dir(&self.directory);
        command.env("RUSTUP_AUTO_INSTALL", "0");

        if let Some(toolchain) = &self.toolchain {
            command.env("RUSTUP_TOOLCHAIN", toolchain);
        }

        command
    }

    /// Runs a Rustup `subcommand` for the toolchain of this context: the
    /// selected one, or else the one Rustup selects natively in the directory.
    pub(crate) fn rustup(&self, subcommand: &[&str]) -> Command {
        let mut command = self.command(Path::new("rustup"));

        command.args(subcommand);

        if let Some(toolchain) = &self.toolchain {
            command.args(["--toolchain", toolchain]);
        }

        command
    }

    /// The release of the compiler that runs here, falling back only to a fully
    /// specified selected release when it is not installed.
    pub(crate) fn rust_version(&self) -> Option<RustVersion> {
        let installed = self
            .executables("rustc")
            .ok()?
            .into_iter()
            .find_map(|rustc| {
                let output = self.command(&rustc).arg("--version").output().ok()?;
                let text = String::from_utf8(output.stdout)
                    .ok()
                    .filter(|_| output.status.success())?;
                let version = text.split_whitespace().nth(1)?;

                RustVersion::parse(version.split('-').next()?)
            });

        installed.or_else(|| {
            let toolchain = self.toolchain()?;

            // A partial release does not designate a single compiler.
            (toolchain.split('.').count() == 3)
                .then(|| RustVersion::parse(toolchain))
                .flatten()
        })
    }
}
