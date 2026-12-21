use crate::tools::{
    BiomeInstallation, ExecutableSearch, ManagedToolState, ResolvedTool, RustfmtInstallation,
    ToolContext, ToolSource, ToolStatus,
};
use standardizer_common::tools::Tool;
use std::{
    error::Error,
    path::{Path, PathBuf},
};

/// The single resolution of the formatting tools, for one context: what is
/// displayed, checked, run, installed or removed is the same executable.
pub(crate) struct ToolManager;

impl ToolManager {
    pub(crate) const MANAGED_TOOLS: [Tool; 2] = [Tool::Biome, Tool::Rustfmt];

    pub(crate) fn from_name(name: &str) -> Option<Tool> {
        Self::MANAGED_TOOLS
            .into_iter()
            .find(|tool| tool.name() == name)
    }

    /// The executable of `tool` that runs in `context`, if a compatible one
    /// is available. Nothing is installed.
    pub(crate) fn resolve(
        tool: Tool,
        context: &ToolContext,
    ) -> Result<Option<ResolvedTool>, Box<dyn Error>> {
        for (path, source) in Self::candidates(tool, context)? {
            let version = match tool {
                Tool::Biome => BiomeInstallation::version(&path),
                Tool::Rustfmt => RustfmtInstallation::version(&path, context.rust()),
            };
            let Ok(Some(version)) = version else {
                continue;
            };

            if tool != Tool::Biome || version >= BiomeInstallation::minimum_version()? {
                return Ok(Some(ResolvedTool::new(path, source, version)));
            }
        }

        Ok(None)
    }

    pub(crate) fn status(tool: Tool, context: &ToolContext) -> Result<ToolStatus, Box<dyn Error>> {
        let active = Self::resolve(tool, context)?;

        let managed_path = match tool {
            Tool::Biome => BiomeInstallation::managed_path()?,
            Tool::Rustfmt => RustfmtInstallation::managed_path(context.rust()).unwrap_or_default(),
        };

        let managed_state = if !managed_path.is_file() {
            ManagedToolState::NotInstalled
        } else if Self::managed_ready(tool, &managed_path, context)? {
            ManagedToolState::Ready
        } else {
            ManagedToolState::Invalid
        };

        Ok(ToolStatus::new(tool, active, managed_path, managed_state))
    }

    pub(crate) fn install(tool: Tool, context: &ToolContext) -> Result<PathBuf, Box<dyn Error>> {
        match tool {
            Tool::Biome => BiomeInstallation::install(false),
            Tool::Rustfmt => RustfmtInstallation::install(context.checked_rust()?),
        }
    }

    pub(crate) fn reinstall(tool: Tool, context: &ToolContext) -> Result<PathBuf, Box<dyn Error>> {
        match tool {
            Tool::Biome => BiomeInstallation::install(true),
            Tool::Rustfmt => RustfmtInstallation::reinstall(context.checked_rust()?),
        }
    }

    pub(crate) fn uninstall(tool: Tool, context: &ToolContext) -> Result<bool, Box<dyn Error>> {
        match tool {
            Tool::Biome => BiomeInstallation::uninstall(),
            Tool::Rustfmt => RustfmtInstallation::uninstall(context.checked_rust()?),
        }
    }

    fn managed_ready(
        tool: Tool,
        path: &Path,
        context: &ToolContext,
    ) -> Result<bool, Box<dyn Error>> {
        match tool {
            Tool::Biome => BiomeInstallation::is_expected_version(path),
            Tool::Rustfmt => Ok(RustfmtInstallation::version(path, context.rust())?.is_some()),
        }
    }

    /// The executables to try, in order: for Rustfmt, the one of the selected
    /// toolchain or else those of `PATH`; for Biome, the one of the project,
    /// the one Standardizer manages, then those of `PATH`.
    fn candidates(
        tool: Tool,
        context: &ToolContext,
    ) -> Result<Vec<(PathBuf, ToolSource)>, Box<dyn Error>> {
        if tool == Tool::Rustfmt {
            let source = if context.checked_rust()?.toolchain().is_some() {
                ToolSource::Toolchain
            } else {
                ToolSource::Path
            };

            return Ok(context
                .rust()
                .executables("rustfmt")?
                .into_iter()
                .map(|path| (path, source))
                .collect());
        }

        let names: &[&str] = if cfg!(windows) {
            &["biome.exe", "biome.cmd", "biome"]
        } else {
            &["biome"]
        };
        let mut candidates = Vec::new();

        if let Some(root) = context.repository() {
            for name in names {
                let local = root.join("node_modules").join(".bin").join(name);

                if local.is_file() {
                    candidates.push((local, ToolSource::Project));
                }
            }
        }

        let managed = BiomeInstallation::managed_path()?;

        if managed.is_file() {
            candidates.push((managed, ToolSource::Managed));
        }

        candidates.extend(
            ExecutableSearch::on_path(names)
                .into_iter()
                .map(|path| (path, ToolSource::Path)),
        );

        Ok(candidates)
    }
}
