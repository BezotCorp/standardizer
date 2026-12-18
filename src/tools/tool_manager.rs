use crate::{
    rust_projects::RustContext,
    tools::{
        BiomeInstallation, ManagedToolState, ResolvedTool, RustfmtInstallation, ToolSource,
        ToolStatus,
    },
};
use standardizer_common::tools::Tool;
use std::{
    env,
    error::Error,
    path::{Path, PathBuf},
};

pub(crate) struct ToolManager;

impl ToolManager {
    pub(crate) const MANAGED_TOOLS: [Tool; 2] = [Tool::Biome, Tool::Rustfmt];

    pub(crate) fn from_name(name: &str) -> Option<Tool> {
        match name {
            "biome" => Some(Tool::Biome),
            "rustfmt" => Some(Tool::Rustfmt),
            _ => None,
        }
    }

    pub(crate) fn resolve(
        tool: Tool,
        project_root: Option<&Path>,
    ) -> Result<Option<ResolvedTool>, Box<dyn Error>> {
        for candidate in Self::candidates(tool, project_root)? {
            let version = match Self::version(tool, &candidate.0) {
                Ok(Some(version)) => version,
                Ok(None) | Err(_) => continue,
            };

            if Self::compatible_version(tool, &version)? {
                return Ok(Some(ResolvedTool::new(candidate.0, candidate.1, version)));
            }
        }

        Ok(None)
    }

    /// Resolves Rustfmt as it would run for one project and its toolchain.
    pub(crate) fn resolve_rustfmt(
        context: &RustContext,
    ) -> Result<Option<ResolvedTool>, Box<dyn Error>> {
        for (path, source) in Self::rustfmt_candidates() {
            if let Ok(Some(version)) = RustfmtInstallation::version_in(&path, context) {
                return Ok(Some(ResolvedTool::new(path, source, version)));
            }
        }

        Ok(None)
    }

    pub(crate) fn status(
        tool: Tool,
        project_root: Option<&Path>,
    ) -> Result<ToolStatus, Box<dyn Error>> {
        let active = Self::resolve(tool, project_root)?;

        let managed_path = match tool {
            Tool::Biome => Self::managed_path(tool)?,
            Tool::Rustfmt => Self::managed_path(tool).unwrap_or_default(),
        };

        let managed_state = if !managed_path.is_file() {
            ManagedToolState::NotInstalled
        } else if Self::managed_ready(tool, &managed_path)? {
            ManagedToolState::Ready
        } else {
            ManagedToolState::Invalid
        };

        Ok(ToolStatus::new(tool, active, managed_path, managed_state))
    }

    pub(crate) fn install(tool: Tool) -> Result<PathBuf, Box<dyn Error>> {
        match tool {
            Tool::Biome => BiomeInstallation::install(false),
            Tool::Rustfmt => RustfmtInstallation::install(),
        }
    }

    pub(crate) fn reinstall(tool: Tool) -> Result<PathBuf, Box<dyn Error>> {
        match tool {
            Tool::Biome => BiomeInstallation::install(true),
            Tool::Rustfmt => RustfmtInstallation::reinstall(),
        }
    }

    pub(crate) fn uninstall(tool: Tool) -> Result<bool, Box<dyn Error>> {
        match tool {
            Tool::Biome => BiomeInstallation::uninstall(),
            Tool::Rustfmt => RustfmtInstallation::uninstall(),
        }
    }

    fn managed_ready(tool: Tool, path: &Path) -> Result<bool, Box<dyn Error>> {
        match tool {
            Tool::Biome => BiomeInstallation::is_expected_version(path),
            Tool::Rustfmt => Ok(RustfmtInstallation::version(path)?.is_some()),
        }
    }

    pub(crate) fn managed_path(tool: Tool) -> Result<PathBuf, Box<dyn Error>> {
        match tool {
            Tool::Biome => BiomeInstallation::managed_path(),
            Tool::Rustfmt => RustfmtInstallation::managed_path(),
        }
    }

    fn version(tool: Tool, path: &Path) -> Result<Option<semver::Version>, Box<dyn Error>> {
        match tool {
            Tool::Biome => BiomeInstallation::version(path),
            Tool::Rustfmt => RustfmtInstallation::version(path),
        }
    }

    fn compatible_version(tool: Tool, version: &semver::Version) -> Result<bool, Box<dyn Error>> {
        match tool {
            Tool::Biome => {
                let minimum = BiomeInstallation::minimum_version()?;

                Ok(version >= &minimum)
            }
            Tool::Rustfmt => Ok(true),
        }
    }

    fn candidates(
        tool: Tool,
        project_root: Option<&Path>,
    ) -> Result<Vec<(PathBuf, ToolSource)>, Box<dyn Error>> {
        match tool {
            Tool::Biome => Self::biome_candidates(project_root),
            Tool::Rustfmt => Ok(Self::rustfmt_candidates()),
        }
    }

    fn rustfmt_candidates() -> Vec<(PathBuf, ToolSource)> {
        let names = if cfg!(target_os = "windows") {
            &["rustfmt.exe"][..]
        } else {
            &["rustfmt"][..]
        };

        Self::find_on_path(names)
            .map(|path| vec![(path, ToolSource::Path)])
            .unwrap_or_default()
    }

    fn biome_candidates(
        project_root: Option<&Path>,
    ) -> Result<Vec<(PathBuf, ToolSource)>, Box<dyn Error>> {
        let mut candidates = Vec::new();

        if let Some(root) = project_root {
            for name in Self::project_biome_names() {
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

        if let Some(path) = Self::find_on_path(Self::path_biome_names()) {
            candidates.push((path, ToolSource::Path));
        }

        Ok(candidates)
    }

    fn find_on_path(names: &[&str]) -> Option<PathBuf> {
        let path = env::var_os("PATH")?;

        for directory in env::split_paths(&path) {
            for name in names {
                let candidate = directory.join(name);

                if candidate.is_file() {
                    return Some(candidate);
                }
            }
        }

        None
    }

    fn project_biome_names() -> &'static [&'static str] {
        if cfg!(target_os = "windows") {
            &["biome.exe", "biome.cmd", "biome"]
        } else {
            &["biome"]
        }
    }

    fn path_biome_names() -> &'static [&'static str] {
        if cfg!(target_os = "windows") {
            &["biome.exe", "biome.cmd", "biome"]
        } else {
            &["biome"]
        }
    }
}
