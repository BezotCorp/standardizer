use std::{
    collections::{BTreeMap, btree_map},
    error::Error,
    path::{Path, PathBuf},
    process::Command,
};

use crate::{
    cli,
    rust_projects::{RustContext, RustPlan},
    tools::{ToolContext, ToolManager, ToolProjection, run_formatter},
};
use standardizer_common::tools::Tool;

/// Rustfmt, run for the files of a repository.
pub(crate) struct Rustfmt<'a> {
    root: &'a Path,
    plan: &'a RustPlan<'a>,
    /// The Rustfmt executables found, by project directory and toolchain.
    executables: BTreeMap<(PathBuf, Option<String>), Option<PathBuf>>,
    /// Whether a missing Rustfmt may be offered for installation, only during `fix`.
    offer: bool,
}

impl<'a> Rustfmt<'a> {
    /// The configuration files Rustfmt reads, by order of precedence.
    pub(crate) const CONFIGURATION_FILES: [&str; 2] = [".rustfmt.toml", "rustfmt.toml"];

    /// Rustfmt as it runs on the files as they are.
    pub(crate) fn checking(root: &'a Path, plan: &'a RustPlan<'a>) -> Self {
        Self {
            root,
            plan,
            executables: BTreeMap::new(),
            offer: false,
        }
    }

    pub(crate) fn projecting(root: &'a Path, plan: &'a RustPlan<'a>, offer: bool) -> Self {
        Self {
            offer,
            ..Self::checking(root, plan)
        }
    }

    fn resolve(context: &RustContext, offer: bool) -> Result<Option<PathBuf>, Box<dyn Error>> {
        let tools = ToolContext::new(None, context.clone());

        if let Some(tool) = ToolManager::resolve(Tool::Rustfmt, &tools)? {
            return Ok(Some(tool.path().to_path_buf()));
        }

        eprintln!(
            "standardizer: Rustfmt is unavailable in {}",
            tools.description()
        );

        if let Some(toolchain) = context.toolchain() {
            eprintln!(
                "Install it using `rustup toolchain install {toolchain} --component rustfmt`"
            );

            // A missing toolchain is never installed implicitly.
            return Ok(None);
        }

        eprintln!("Install Rustfmt using `standardizer tools install rustfmt`");
        eprintln!("Rustup is required: https://rustup.rs/");

        if offer
            && cli::is_interactive()
            && cli::confirm("Install Rustfmt for the Rust toolchain of this project? [y/N] ")?
        {
            ToolManager::install(Tool::Rustfmt, &tools)?;

            if let Some(tool) = ToolManager::resolve(Tool::Rustfmt, &tools)? {
                return Ok(Some(tool.path().to_path_buf()));
            }

            return Err("Rustfmt was installed but is unavailable in PATH".into());
        }

        Ok(None)
    }

    fn resolve_cached<'e>(
        context: &RustContext,
        executables: &'e mut BTreeMap<(PathBuf, Option<String>), Option<PathBuf>>,
        offer: bool,
    ) -> Result<Option<&'e Path>, Box<dyn Error>> {
        let key = (
            context.directory().to_path_buf(),
            context.toolchain().map(str::to_owned),
        );

        let executable = match executables.entry(key) {
            btree_map::Entry::Occupied(entry) => entry.into_mut(),
            btree_map::Entry::Vacant(entry) => entry.insert(Self::resolve(context, offer)?),
        };

        Ok(executable.as_deref())
    }

    /// Formats `content` in memory. Rustfmt first checks the file itself, so
    /// that its own exclusions apply.
    pub(crate) fn project(
        &mut self,
        path: &Path,
        content: &[u8],
        projected: bool,
    ) -> Result<ToolProjection, Box<dyn Error>> {
        let root = self.root;
        let context = self.plan.context(root, path);
        let Some(executable) = Self::resolve_cached(&context, &mut self.executables, self.offer)?
        else {
            // An administered toolchain that cannot run leaves the file
            // unverified; a merely missing optional tool does not.
            return Ok(ToolProjection::unchanged(context.toolchain().is_none()));
        };
        // RustfmtPlanner only changes edition, supplied by command().
        let configuration = Self::configuration(root, path);

        if !projected {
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

        if let Some(configuration) = configuration {
            command.arg("--config-path").arg(configuration);
        }

        command.args(["--emit", "stdout"]);

        let output = run_formatter(&mut command, content)?;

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
            command.args(["--edition", edition.as_str()]);
            command
                .arg("--config")
                .arg(format!("edition={edition},skip_children=true"));
        } else {
            command.args(["--config", "skip_children=true"]);
        }
        command
    }

    fn configuration(root: &Path, path: &Path) -> Option<PathBuf> {
        path.ancestors().skip(1).find_map(|directory| {
            Self::CONFIGURATION_FILES
                .into_iter()
                .map(|name| directory.join(name))
                .find(|candidate| root.join(candidate).is_file())
                .map(|candidate| root.join(candidate))
        })
    }

    /// Reports non-conforming files without modifying them.
    pub(crate) fn check(
        &mut self,
        files: &[&Path],
        mut execute: impl FnMut(&mut Command, &[&Path]) -> Result<bool, Box<dyn Error>>,
    ) -> Result<bool, Box<dyn Error>> {
        let mut passed = true;

        for path in files {
            let context = self.plan.context(self.root, path);
            let Some(executable) =
                Self::resolve_cached(&context, &mut self.executables, self.offer)?
            else {
                // An administered toolchain that cannot run leaves the file
                // unverified; a merely missing optional tool does not.
                passed &= context.toolchain().is_none();
                continue;
            };

            let mut command = Self::command(&context, executable);

            command.arg("--check");

            if let Some(configuration) = Self::configuration(self.root, path) {
                command.arg("--config-path").arg(configuration);
            }

            passed &= execute(&mut command, &[*path])?;
        }

        Ok(passed)
    }
}
