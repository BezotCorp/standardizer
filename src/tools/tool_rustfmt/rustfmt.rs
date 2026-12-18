use std::{
    collections::{BTreeMap, btree_map},
    error::Error,
    path::{Path, PathBuf},
    process::Command,
};

use crate::{
    cli,
    rust_projects::{RustContext, RustPlan},
    tools::{
        ProjectedConfigurations, RustfmtInstallation, ToolManager, ToolProjection, run_formatter,
    },
    transactions::PlannedChange,
};

/// The Rustfmt executables found, by project directory and toolchain.
type Executables = BTreeMap<(PathBuf, Option<String>), Option<PathBuf>>;

/// Rustfmt, run for the files of a repository.
pub(crate) struct Rustfmt<'a> {
    root: &'a Path,
    plan: &'a RustPlan<'a>,
    executables: Executables,
    /// The configuration files a projection corrects, `None` when it deletes one.
    configurations: BTreeMap<PathBuf, Option<Vec<u8>>>,
    projection: ProjectedConfigurations,
}

impl<'a> Rustfmt<'a> {
    /// The configuration files Rustfmt reads, by order of precedence.
    pub(crate) const CONFIGURATION_FILES: [&str; 2] = [".rustfmt.toml", "rustfmt.toml"];

    /// Rustfmt as it runs on the files as they are.
    pub(crate) fn checking(root: &'a Path, plan: &'a RustPlan<'a>) -> Self {
        Self {
            root,
            plan,
            executables: Executables::new(),
            configurations: BTreeMap::new(),
            projection: ProjectedConfigurations::none(),
        }
    }

    /// Rustfmt as it runs on the files once the `native` corrections, which may
    /// change its own configuration, are published.
    pub(crate) fn projecting(
        root: &'a Path,
        plan: &'a RustPlan<'a>,
        native: &[PlannedChange],
    ) -> Result<Self, Box<dyn Error>> {
        let configurations = native
            .iter()
            .filter(|change| {
                change.path().file_name().is_some_and(|name| {
                    Self::CONFIGURATION_FILES
                        .iter()
                        .any(|configuration| name == *configuration)
                })
            })
            .map(|change| {
                (
                    change.path().to_path_buf(),
                    change.after().map(|content| content.to_vec()),
                )
            })
            .collect::<BTreeMap<_, _>>();
        let projection = ProjectedConfigurations::prepare(root, &configurations)?;

        Ok(Self {
            root,
            plan,
            executables: Executables::new(),
            configurations,
            projection,
        })
    }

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

        if cli::is_interactive()
            && cli::confirm("Install Rustfmt for the active Rust toolchain? [y/N] ")?
        {
            RustfmtInstallation::install_in(context)?;

            if let Some(tool) = ToolManager::resolve_rustfmt(context)? {
                return Ok(Some(tool.path().to_path_buf()));
            }

            return Err("Rustfmt was installed but is unavailable in PATH".into());
        }

        Ok(None)
    }

    fn resolve_cached<'e>(
        context: &RustContext,
        executables: &'e mut Executables,
    ) -> Result<Option<&'e Path>, Box<dyn Error>> {
        let key = (
            context.directory().to_path_buf(),
            context.toolchain().map(str::to_owned),
        );

        let executable = match executables.entry(key) {
            btree_map::Entry::Occupied(entry) => entry.into_mut(),
            btree_map::Entry::Vacant(entry) => entry.insert(Self::resolve(context)?),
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
        let Some(executable) = Self::resolve_cached(&context, &mut self.executables)? else {
            // An administered toolchain that cannot run leaves the file
            // unverified; a merely missing optional tool does not.
            return Ok(ToolProjection::unchanged(context.toolchain().is_none()));
        };
        let configuration = Self::configuration(root, path, &self.configurations);
        let native_configuration = Self::configuration(root, path, &BTreeMap::new());

        // Native Rustfmt exclusions require the actual source path and
        // the original configuration directory. The projected edition
        // is already supplied by Self::command.
        if !projected && configuration == native_configuration {
            let mut check = Self::command(&context, executable);

            if let Some(configuration) = &native_configuration {
                check.arg("--config-path").arg(configuration);
            }

            let check = check.arg("--check").arg(root.join(path)).output()?;

            if check.status.success() {
                return Ok(ToolProjection::unchanged(true));
            }
        }

        let mut command = Self::command(&context, executable);

        // Standard input must use the complete projected configuration.
        if let Some(configuration) = configuration.as_deref() {
            command
                .arg("--config-path")
                .arg(self.projection.resolve(configuration));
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
            command.args(["--edition", edition]);
            command
                .arg("--config")
                .arg(format!("edition={edition},skip_children=true"));
        } else {
            command.args(["--config", "skip_children=true"]);
        }
        command
    }

    /// The Rustfmt configuration applying to a file inside the repository. A
    /// `corrections` entry stands for the file as it will be once published.
    fn configuration(
        root: &Path,
        path: &Path,
        corrections: &BTreeMap<PathBuf, Option<Vec<u8>>>,
    ) -> Option<PathBuf> {
        path.ancestors().skip(1).find_map(|directory| {
            Self::CONFIGURATION_FILES
                .into_iter()
                .map(|name| directory.join(name))
                .find(|candidate| match corrections.get(candidate) {
                    Some(content) => content.is_some(),
                    None => root.join(candidate).is_file(),
                })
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
            let Some(executable) = Self::resolve_cached(&context, &mut self.executables)? else {
                // An administered toolchain that cannot run leaves the file
                // unverified; a merely missing optional tool does not.
                passed &= context.toolchain().is_none();
                continue;
            };

            let mut command = Self::command(&context, executable);

            command.arg("--check");

            if let Some(configuration) = Self::configuration(self.root, path, &self.configurations)
            {
                command.arg("--config-path").arg(configuration);
            }

            passed &= execute(&mut command, &[*path])?;
        }

        Ok(passed)
    }
}
