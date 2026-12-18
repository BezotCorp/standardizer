use std::{
    error::Error,
    ffi::OsString,
    io::{self, IsTerminal, Write},
    path::{Path, PathBuf},
    process::Command,
};

use crate::{
    routing,
    tools::{BiomeInstallation, FormatterProcess, ToolManager, ToolProjection},
};
use standardizer_common::tools::Tool;

pub(crate) struct Biome;

impl Biome {
    pub(crate) fn verify(root: &Path) -> Result<Option<PathBuf>, Box<dyn Error>> {
        if let Some(executable) = Self::executable(root)? {
            return Ok(Some(executable));
        }

        eprintln!("standardizer: aucune version compatible de Biome trouvée");

        let minimum_version = BiomeInstallation::minimum_version()?;

        eprintln!("standardizer: Biome >= {} requis", minimum_version,);

        if io::stdin().is_terminal() && io::stdout().is_terminal() {
            let managed_version = BiomeInstallation::managed_version()?;

            print!(
                "Installer Biome {} avec Standardizer maintenant ? [y/N] ",
                managed_version,
            );

            io::stdout().flush()?;

            let mut answer = String::new();

            io::stdin().read_line(&mut answer)?;

            let accepted = matches!(
                answer.trim().to_ascii_lowercase().as_str(),
                "y" | "yes" | "o" | "oui",
            );

            if accepted {
                let executable = ToolManager::install(Tool::Biome)?;

                if Self::verify_executable(&executable)? {
                    return Ok(Some(executable));
                }

                return Err("Biome was installed but could not be verified".into());
            }
        } else {
            eprintln!(
                "standardizer: CI/non-interactif : \
                 `standardizer tools install biome`"
            );
        }

        Ok(None)
    }

    /// Reports non-conforming files without modifying them.
    pub(crate) fn check(
        root: &Path,
        executable: &Path,
        files: &[&Path],
        mut execute: impl FnMut(&mut Command, &[&Path]) -> Result<bool, Box<dyn Error>>,
    ) -> Result<bool, Box<dyn Error>> {
        if files.is_empty() {
            return Ok(true);
        }

        let mut passed = true;

        for chunk in files.chunks(64) {
            let mut command = Self::check_command(executable, root);

            command.arg("--");
            passed &= execute(&mut command, chunk)?;
        }

        Ok(passed)
    }

    /// Formats `content` in memory. Biome first checks the file itself, so that
    /// its exclusions apply and its errors are reported: standard input does
    /// neither.
    pub(crate) fn project(
        root: &Path,
        executable: &Path,
        path: &Path,
        content: &[u8],
        projected: bool,
    ) -> Result<ToolProjection, Box<dyn Error>> {
        let check = Self::check_command(executable, root)
            .arg("--")
            .arg(path)
            .output()?;
        let report = String::from_utf8_lossy(&check.stderr);

        if check.status.success() {
            if !projected {
                return Ok(ToolProjection::unchanged(true));
            }

            let structured = Self::check_command(executable, root)
                .arg("--reporter=json")
                .arg("--")
                .arg(path)
                .output()?;

            if structured.status.success() && Self::no_files_processed(&structured.stdout) {
                return Ok(ToolProjection::unchanged(true));
            }
        }

        let mut argument = OsString::from("--stdin-file-path=");
        argument.push(path);
        let mut command = Command::new(executable);

        command
            .current_dir(root)
            .args(["check", "--write", "--files-ignore-unknown=true"])
            .arg(argument);

        let output = FormatterProcess::pipe(&mut command, content)?;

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

    /// Whether published results have no remaining error.
    pub(crate) fn validate(root: &Path, files: &[&Path]) -> Result<bool, Box<dyn Error>> {
        Self::validate_with(root, files, None)
    }

    pub(crate) fn validate_with(
        root: &Path,
        files: &[&Path],
        executable: Option<&Path>,
    ) -> Result<bool, Box<dyn Error>> {
        let routing = routing::load()?;
        let files: Vec<&Path> = files
            .iter()
            .copied()
            .filter(|path| {
                routing
                    .tools(path)
                    .into_iter()
                    .any(|tool| tool == Tool::Biome)
            })
            .collect();

        if files.is_empty() {
            return Ok(true);
        }

        let resolved;

        let executable = match executable {
            Some(executable) => executable,
            None => {
                resolved = Self::executable(root)?
                    .ok_or("compatible Biome is required but unavailable")?;

                resolved.as_path()
            }
        };

        let mut passed = true;

        for chunk in files.chunks(64) {
            passed &= Self::check_command(executable, root)
                .arg("--")
                .args(chunk)
                .status()?
                .success();
        }

        Ok(passed)
    }

    fn no_files_processed(report: &[u8]) -> bool {
        let Ok(report) = serde_json::from_slice::<serde_json::Value>(report) else {
            return false;
        };

        report
            .get("summary")
            .and_then(|summary| summary.get("changed"))
            .and_then(serde_json::Value::as_u64)
            == Some(0)
            && report
                .get("summary")
                .and_then(|summary| summary.get("unchanged"))
                .and_then(serde_json::Value::as_u64)
                == Some(0)
    }

    fn check_command(executable: &Path, root: &Path) -> Command {
        let mut command = Command::new(executable);

        command.current_dir(root).args([
            "check",
            "--files-ignore-unknown=true",
            "--no-errors-on-unmatched",
        ]);
        command
    }

    fn executable(root: &Path) -> Result<Option<PathBuf>, Box<dyn Error>> {
        Ok(ToolManager::resolve(Tool::Biome, Some(root))?.map(|tool| tool.path().to_path_buf()))
    }

    fn verify_executable(executable: &Path) -> Result<bool, Box<dyn Error>> {
        BiomeInstallation::is_compatible(executable)
    }
}
