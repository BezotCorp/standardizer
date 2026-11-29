use crate::tools::ToolManager;
use crate::{cargo_metadata::CargoMetadata, goals::ConformanceIntent};
use standardizer_common::tools::Tool;
use std::{
    error::Error,
    io::{self, IsTerminal, Write},
    path::Path,
    process::Command,
};

pub(crate) struct Rustfmt;

impl Rustfmt {
    pub(crate) fn verify(root: &Path) -> Result<bool, Box<dyn Error>> {
        if ToolManager::resolve(Tool::Rustfmt, Some(root))?.is_some() {
            return Ok(true);
        }

        eprintln!("standardizer: Rustfmt is unavailable");
        eprintln!("Install Rustfmt using `standardizer tools install rustfmt`");
        eprintln!("Rustup is required: https://rustup.rs/");

        if io::stdin().is_terminal() && io::stdout().is_terminal() {
            print!("Install Rustfmt for the active Rust toolchain? [y/N] ");
            io::stdout().flush()?;

            let mut answer = String::new();
            io::stdin().read_line(&mut answer)?;

            if matches!(
                answer.trim().to_ascii_lowercase().as_str(),
                "y" | "yes" | "o" | "oui",
            ) {
                ToolManager::install(Tool::Rustfmt)?;

                if ToolManager::resolve(Tool::Rustfmt, Some(root))?.is_some() {
                    return Ok(true);
                }

                return Err("Rustfmt was installed but is unavailable in PATH".into());
            }
        }

        Ok(false)
    }

    pub(crate) fn execute(
        root: &Path,
        files: &[&Path],
        intent: ConformanceIntent,
        mut execute: impl FnMut(&mut Command, &[&Path]) -> Result<bool, Box<dyn Error>>,
    ) -> Result<bool, Box<dyn Error>> {
        if files.is_empty() {
            return Ok(true);
        }

        let metadata = CargoMetadata::load(root)?;
        let mut passed = true;

        for path in files {
            let absolute = root.join(path);
            let executable =
                ToolManager::resolve(Tool::Rustfmt, Some(root))?.ok_or("Rustfmt is unavailable")?;

            let mut command = Command::new(executable.path());

            command.current_dir(root);

            if let Some(edition) = metadata.edition(&absolute) {
                command.args(["--edition", edition]);
            }

            command.args(["--config", "skip_children=true"]);

            if intent == ConformanceIntent::CheckConformance {
                command.arg("--check");
            }

            passed &= execute(&mut command, &[*path])?;
        }

        Ok(passed)
    }
}
