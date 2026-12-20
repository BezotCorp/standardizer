use std::{
    error::Error,
    ffi::OsString,
    path::{Path, PathBuf},
    process::Command,
};

use crate::{
    cli, routing,
    rust_projects::RustContext,
    tools::{BiomeInstallation, ToolContext, ToolManager, ToolProjection, run_formatter},
};
use standardizer_common::tools::Tool;

/// A compatible Biome, running from the root of a repository.
pub(crate) struct Biome {
    root: PathBuf,
    executable: PathBuf,
}

impl Biome {
    /// The files Biome is given at once.
    const CHUNK: usize = 64;

    /// The Biome that applies to the repository at `root`, if one is compatible.
    pub(crate) fn find(root: &Path) -> Result<Option<Self>, Box<dyn Error>> {
        Ok(
            ToolManager::resolve(Tool::Biome, &Self::context(root))?.map(|tool| Self {
                root: root.to_path_buf(),
                executable: tool.path().to_path_buf(),
            }),
        )
    }

    /// Biome runs from the root of the repository, whatever the toolchain.
    fn context(root: &Path) -> ToolContext {
        ToolContext::new(
            Some(root.to_path_buf()),
            RustContext::new(root.to_path_buf(), None, None),
        )
    }

    /// Like `find`, telling how to install Biome when none is compatible.
    /// Only a correction, which may modify the machine, `offer`s to install it.
    pub(crate) fn require(root: &Path, offer: bool) -> Result<Option<Self>, Box<dyn Error>> {
        if let Some(biome) = Self::find(root)? {
            return Ok(Some(biome));
        }

        eprintln!("standardizer: aucune version compatible de Biome trouvée");

        let minimum_version = BiomeInstallation::minimum_version()?;

        eprintln!("standardizer: Biome >= {} requis", minimum_version,);

        if offer && cli::is_interactive() {
            let managed_version = BiomeInstallation::managed_version()?;

            if cli::confirm(&format!(
                "Installer Biome {} avec Standardizer maintenant ? [y/N] ",
                managed_version,
            ))? {
                let executable = ToolManager::install(Tool::Biome, &Self::context(root))?;

                if BiomeInstallation::is_compatible(&executable)? {
                    return Ok(Some(Self {
                        root: root.to_path_buf(),
                        executable,
                    }));
                }

                return Err("Biome was installed but could not be verified".into());
            }
        } else {
            eprintln!("standardizer: installez-le avec `standardizer tools install biome`");
        }

        Ok(None)
    }

    /// Reports non-conforming files without modifying them.
    pub(crate) fn check(
        &self,
        files: &[&Path],
        mut execute: impl FnMut(&mut Command, &[&Path]) -> Result<bool, Box<dyn Error>>,
    ) -> Result<bool, Box<dyn Error>> {
        if files.is_empty() {
            return Ok(true);
        }

        let mut passed = true;

        for chunk in files.chunks(Self::CHUNK) {
            let mut command = self.check_command();

            command.arg("--");
            passed &= execute(&mut command, chunk)?;
        }

        Ok(passed)
    }

    /// Formats `content` in memory. Biome first checks the file itself, so that
    /// its exclusions apply and its errors are reported: standard input does
    /// neither.
    pub(crate) fn project(
        &self,
        path: &Path,
        content: &[u8],
        projected: bool,
    ) -> Result<ToolProjection, Box<dyn Error>> {
        let check = self.check_command().arg("--").arg(path).output()?;
        let report = String::from_utf8_lossy(&check.stderr);

        if check.status.success() {
            if !projected {
                return Ok(ToolProjection::unchanged(true));
            }

            let structured = self
                .check_command()
                .arg("--reporter=json")
                .arg("--")
                .arg(path)
                .output()?;

            if !structured.status.success() {
                eprintln!(
                    "standardizer: cannot determine Biome eligibility for {}",
                    path.display()
                );

                return Ok(ToolProjection::unchanged(false));
            }

            match Self::no_files_processed(&structured.stdout) {
                Some(true) => return Ok(ToolProjection::unchanged(true)),
                Some(false) => {}
                None => {
                    eprintln!("standardizer: invalid Biome report for {}", path.display());

                    return Ok(ToolProjection::unchanged(false));
                }
            }
        }

        let mut argument = OsString::from("--stdin-file-path=");
        argument.push(path);
        let mut command = Command::new(&self.executable);

        command
            .current_dir(&self.root)
            .args(["check", "--write", "--files-ignore-unknown=true"])
            .arg(argument);

        let output = run_formatter(&mut command, content)?;

        if !output.status.success() || (output.stdout.is_empty() && !content.is_empty()) {
            eprintln!(
                "standardizer: cannot format {}: {}",
                path.display(),
                String::from_utf8_lossy(&output.stderr).trim_end()
            );

            return Ok(ToolProjection::unchanged(false));
        }

        if output.stdout != content {
            // Remaining errors are reported once the result is published.
            return Ok(ToolProjection::formatted(output.stdout, true));
        }

        // A check of the original file cannot establish the validity
        // of content already changed by another projection.
        if projected {
            return Ok(ToolProjection::formatted(output.stdout, true));
        }

        if !check.status.success() {
            eprint!("{report}");
        }

        Ok(ToolProjection::unchanged(check.status.success()))
    }

    /// Whether published results have no remaining error. `known` spares
    /// resolving Biome again when it is already at hand.
    pub(crate) fn validate(
        root: &Path,
        files: &[&Path],
        known: Option<&Self>,
    ) -> Result<bool, Box<dyn Error>> {
        let routing = routing::load()?;
        let files: Vec<&Path> = files
            .iter()
            .copied()
            .filter(|path| routing.tools(path).contains(&Tool::Biome))
            .collect();

        if files.is_empty() {
            return Ok(true);
        }

        let resolved;

        let biome = match known {
            Some(biome) => biome,
            None => {
                resolved =
                    Self::find(root)?.ok_or("compatible Biome is required but unavailable")?;

                &resolved
            }
        };

        let mut passed = true;

        for chunk in files.chunks(Self::CHUNK) {
            passed &= biome
                .check_command()
                .arg("--")
                .args(chunk)
                .status()?
                .success();
        }

        Ok(passed)
    }

    fn no_files_processed(report: &[u8]) -> Option<bool> {
        let report = serde_json::from_slice::<serde_json::Value>(report).ok()?;
        let summary = report.get("summary")?;
        let changed = summary.get("changed")?.as_u64()?;
        let unchanged = summary.get("unchanged")?.as_u64()?;

        Some(changed == 0 && unchanged == 0)
    }

    fn check_command(&self) -> Command {
        let mut command = Command::new(&self.executable);

        command.current_dir(&self.root).args([
            "check",
            "--files-ignore-unknown=true",
            "--no-errors-on-unmatched",
        ]);
        command
    }
}
