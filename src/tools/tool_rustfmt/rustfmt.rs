use crate::rust_projects::{RustContext, RustPlan};
use crate::tools::{FormatterProcess, RustfmtInstallation, ToolManager, ToolProjection};
use std::{
    collections::BTreeMap,
    error::Error,
    io::{self, IsTerminal, Write},
    path::{Path, PathBuf},
    process::Command,
};

pub(crate) struct Rustfmt;

impl Rustfmt {
    fn resolve(context: &RustContext) -> Result<Option<PathBuf>, Box<dyn Error>> {
        if let Some(toolchain) = context.toolchain() {
            // The first `rustfmt` in PATH may ignore the toolchain selection.
            if let Some(path) = RustfmtInstallation::toolchain_path(context)? {
                return Ok(Some(path));
            }

            eprintln!("standardizer: Rustfmt is unavailable for toolchain {toolchain}");
            eprintln!(
                "Install it using `rustup toolchain install {toolchain} --component rustfmt`"
            );

            return Ok(None);
        }

        if let Some(tool) = ToolManager::resolve_rustfmt(context)? {
            return Ok(Some(tool.path().to_path_buf()));
        }

        eprintln!(
            "standardizer: Rustfmt is unavailable in {}",
            context.directory().display()
        );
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
                RustfmtInstallation::install_in(context)?;

                if let Some(tool) = ToolManager::resolve_rustfmt(context)? {
                    return Ok(Some(tool.path().to_path_buf()));
                }

                return Err("Rustfmt was installed but is unavailable in PATH".into());
            }
        }

        Ok(None)
    }

    fn resolve_cached<'a>(
        context: &RustContext,
        executables: &'a mut BTreeMap<(PathBuf, Option<String>), Option<PathBuf>>,
    ) -> Result<Option<&'a Path>, Box<dyn Error>> {
        let key = (
            context.directory().to_path_buf(),
            context.toolchain().map(str::to_owned),
        );

        let executable = match executables.entry(key) {
            std::collections::btree_map::Entry::Occupied(entry) => entry.into_mut(),
            std::collections::btree_map::Entry::Vacant(entry) => {
                entry.insert(Self::resolve(context)?)
            }
        };

        Ok(executable.as_deref())
    }

    /// Formats `content` in memory. Rustfmt first checks the file itself, so
    /// that its own exclusions apply.
    pub(crate) fn project(
        root: &Path,
        plan: &RustPlan<'_>,
        path: &Path,
        content: &[u8],
        projected: bool,
        executables: &mut BTreeMap<(PathBuf, Option<String>), Option<PathBuf>>,
        projected_configurations: &BTreeMap<PathBuf, Option<Vec<u8>>>,
        projected_files: &crate::tools::ProjectedConfigurations,
    ) -> Result<ToolProjection, Box<dyn Error>> {
        let context = plan.context(root, path);
        let Some(executable) = Self::resolve_cached(&context, executables)? else {
            // An administered toolchain that cannot run leaves the file
            // unverified; a merely missing optional tool does not.
            return Ok(ToolProjection::unchanged(context.toolchain().is_none()));
        };
        let configuration = Self::projected_configuration(root, path, projected_configurations);

        let configuration_changed = configuration
            .as_ref()
            .and_then(|path| path.strip_prefix(root).ok())
            .is_some_and(|path| projected_configurations.contains_key(path));

        let configuration = configuration
            .as_deref()
            .map(|path| projected_files.resolve(path));

        if !projected && !configuration_changed {
            let mut check = Self::command(&context, executable);

            if let Some(configuration) = &configuration {
                check.arg("--config-path").arg(configuration);
            }

            let check = check.arg("--check").arg(root.join(path)).output()?;

            if check.status.success() {
                return Ok(ToolProjection::unchanged(true));
            }
        }

        let mut command = Self::command(&context, executable);

        // Standard input must use the complete projected configuration.
        if let Some(configuration) = configuration {
            command.arg("--config-path").arg(configuration);
        }

        command.args(["--emit", "stdout"]);

        let output = FormatterProcess::pipe(&mut command, content)?;

        if !output.status.success() || (output.stdout.is_empty() && !content.is_empty()) {
            eprintln!(
                "standardizer: cannot format {}: {}",
                path.display(),
                String::from_utf8_lossy(&output.stderr).trim_end()
            );

            return Ok(ToolProjection::unchanged(false));
        }

        Ok(ToolProjection::formatted(output.stdout, true))
    }

    fn command(context: &RustContext, executable: &Path) -> Command {
        let mut command = context.command(executable);

        if let Some(edition) = context.edition() {
            command.args(["--edition", edition]);
            command
                .arg("--config")
                .arg(format!("edition={edition},skip_children=true"));
        } else {
            command.args(["--config", "skip_children=true"]);
        }
        command
    }

    /// Resolves native and projected configurations using the same precedence.
    fn projected_configuration(
        root: &Path,
        path: &Path,
        projected: &BTreeMap<PathBuf, Option<Vec<u8>>>,
    ) -> Option<PathBuf> {
        path.ancestors().skip(1).find_map(|directory| {
            [".rustfmt.toml", "rustfmt.toml"]
                .into_iter()
                .map(|name| directory.join(name))
                .find(|candidate| match projected.get(candidate) {
                    Some(content) => content.is_some(),
                    None => root.join(candidate).is_file(),
                })
                .map(|candidate| root.join(candidate))
        })
    }

    /// The Rustfmt configuration applying to a file inside the repository.
    fn configuration(root: &Path, path: &Path) -> Option<PathBuf> {
        path.ancestors().skip(1).find_map(|directory| {
            [".rustfmt.toml", "rustfmt.toml"]
                .into_iter()
                .map(|name| root.join(directory).join(name))
                .find(|candidate| candidate.is_file())
        })
    }

    /// Reports non-conforming files without modifying them.
    pub(crate) fn check(
        root: &Path,
        plan: &RustPlan<'_>,
        files: &[&Path],
        mut execute: impl FnMut(&mut Command, &[&Path]) -> Result<bool, Box<dyn Error>>,
    ) -> Result<bool, Box<dyn Error>> {
        let mut executables: BTreeMap<(PathBuf, Option<String>), Option<PathBuf>> = BTreeMap::new();
        let mut passed = true;

        for path in files {
            let context = plan.context(root, path);
            let Some(executable) = Self::resolve_cached(&context, &mut executables)? else {
                // An administered toolchain that cannot run leaves the file
                // unverified; a merely missing optional tool does not.
                passed &= context.toolchain().is_none();
                continue;
            };

            let mut command = Self::command(&context, executable);

            command.arg("--check");

            if let Some(configuration) = Self::configuration(root, path) {
                command.arg("--config-path").arg(configuration);
            }

            passed &= execute(&mut command, &[*path])?;
        }

        Ok(passed)
    }
}
