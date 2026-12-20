use crate::rust_projects::RustContext;
use semver::Version;
use std::{
    error::Error,
    io,
    path::{Path, PathBuf},
};

/// The Rustfmt component of the toolchain a context selects, which Rustup
/// installs and removes.
pub(crate) struct RustfmtInstallation;

impl RustfmtInstallation {
    /// The version of `executable`, run as it runs in `context`.
    pub(crate) fn version(
        executable: &Path,
        context: &RustContext,
    ) -> Result<Option<Version>, Box<dyn Error>> {
        let output = match context.command(executable).arg("--version").output() {
            Ok(output) => output,
            Err(error) if error.kind() == io::ErrorKind::NotFound => {
                return Ok(None);
            }
            Err(error) => return Err(error.into()),
        };

        if !output.status.success() {
            return Ok(None);
        }

        let stdout = String::from_utf8_lossy(&output.stdout);

        Ok(stdout
            .split_whitespace()
            .find_map(|token| Version::parse(token).ok()))
    }

    /// Where Rustup puts the Rustfmt of the toolchain of `context`.
    pub(crate) fn managed_path(context: &RustContext) -> Result<PathBuf, Box<dyn Error>> {
        let output = Self::rustup(context, &["which", "rustfmt"])?;

        Ok(PathBuf::from(String::from_utf8(output)?.trim()))
    }

    pub(crate) fn install(context: &RustContext) -> Result<PathBuf, Box<dyn Error>> {
        Self::rustup(context, &["component", "add", "rustfmt"])?;

        let path = Self::managed_path(context)?;

        if Self::version(&path, context)?.is_none() {
            return Err("Installed Rustfmt could not be verified".into());
        }

        Ok(path)
    }

    pub(crate) fn reinstall(context: &RustContext) -> Result<PathBuf, Box<dyn Error>> {
        Self::uninstall(context)?;
        Self::install(context)
    }

    pub(crate) fn uninstall(context: &RustContext) -> Result<bool, Box<dyn Error>> {
        if Self::managed_path(context).is_err() {
            return Ok(false);
        }

        Self::rustup(context, &["component", "remove", "rustfmt"])?;

        Ok(true)
    }

    /// Runs Rustup for the toolchain of `context` and returns what it printed.
    fn rustup(context: &RustContext, arguments: &[&str]) -> Result<Vec<u8>, Box<dyn Error>> {
        let output = context.rustup(arguments).output().map_err(|error| {
            format!("Unable to execute Rustup: {error}. Install or repair Rustup using https://rustup.rs/")
        })?;

        if !output.status.success() {
            return Err(String::from_utf8_lossy(&output.stderr)
                .trim()
                .to_owned()
                .into());
        }

        Ok(output.stdout)
    }
}
