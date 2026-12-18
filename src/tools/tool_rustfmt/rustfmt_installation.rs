use crate::rust_projects::RustContext;
use semver::Version;
use std::{
    error::Error,
    io,
    path::{Path, PathBuf},
    process::Command,
};

pub(crate) struct RustfmtInstallation;

impl RustfmtInstallation {
    pub(crate) fn version(executable: &Path) -> Result<Option<Version>, Box<dyn Error>> {
        Self::parse_version(Command::new(executable))
    }

    pub(crate) fn version_in(
        executable: &Path,
        context: &RustContext,
    ) -> Result<Option<Version>, Box<dyn Error>> {
        Self::parse_version(context.command(executable))
    }

    fn parse_version(mut command: Command) -> Result<Option<Version>, Box<dyn Error>> {
        let output = match command.arg("--version").output() {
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

    pub(crate) fn managed_path() -> Result<PathBuf, Box<dyn Error>> {
        let output = Command::new("rustup").args(["which", "rustfmt"]).output()?;

        if !output.status.success() {
            return Err(String::from_utf8_lossy(&output.stderr)
                .trim()
                .to_owned()
                .into());
        }

        Ok(PathBuf::from(String::from_utf8(output.stdout)?.trim()))
    }

    /// Rustfmt of the toolchain selected for one project, if it is installed.
    pub(crate) fn toolchain_path(context: &RustContext) -> Result<Option<PathBuf>, Box<dyn Error>> {
        let output = match context
            .command(Path::new("rustup"))
            .args(["which", "rustfmt"])
            .output()
        {
            Ok(output) => output,
            Err(error) if error.kind() == io::ErrorKind::NotFound => return Ok(None),
            Err(error) => return Err(error.into()),
        };

        if !output.status.success() {
            return Ok(None);
        }

        let path = PathBuf::from(String::from_utf8(output.stdout)?.trim());

        Ok(Self::version_in(&path, context)?.map(|_| path))
    }

    pub(crate) fn install() -> Result<PathBuf, Box<dyn Error>> {
        Self::component("add")?;

        let path = Self::managed_path()?;

        if Self::version(&path)?.is_none() {
            return Err("Installed Rustfmt could not be verified".into());
        }

        Ok(path)
    }

    /// Adds Rustfmt to the toolchain used by one project.
    pub(crate) fn install_in(context: &RustContext) -> Result<(), Box<dyn Error>> {
        let status = context
            .command(Path::new("rustup"))
            .args(["component", "add", "rustfmt"])
            .status()?;

        if !status.success() {
            return Err("Rustup could not install Rustfmt".into());
        }

        Ok(())
    }

    pub(crate) fn reinstall() -> Result<PathBuf, Box<dyn Error>> {
        Self::uninstall()?;
        Self::install()
    }

    pub(crate) fn uninstall() -> Result<bool, Box<dyn Error>> {
        if Self::managed_path().is_err() {
            return Ok(false);
        }

        Self::component("remove")?;

        Ok(true)
    }

    fn component(operation: &str) -> Result<(), Box<dyn Error>> {
        let output = Command::new("rustup")
            .args(["component", operation, "rustfmt"])
            .output()
            .map_err(|error| {
                format!(
                    "Unable to execute Rustup: {error}. Install or repair Rustup using https://rustup.rs/"
                )
            })?;

        if !output.status.success() {
            return Err(String::from_utf8_lossy(&output.stderr)
                .trim()
                .to_owned()
                .into());
        }

        Ok(())
    }
}
