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
        let output = match Command::new(executable).arg("--version").output() {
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

    pub(crate) fn install() -> Result<PathBuf, Box<dyn Error>> {
        Self::component("add")?;

        let path = Self::managed_path()?;

        if Self::version(&path)?.is_none() {
            return Err("Installed Rustfmt could not be verified".into());
        }

        Ok(path)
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
