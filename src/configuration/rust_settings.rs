use crate::configuration::{
    RustProperties, Scope, configuration_object::ConfigurationObject,
    configuration_path::ConfigurationPath, rust_workspace_settings::RustWorkspaceSettings,
};
use serde_json::Value;
use std::{collections::BTreeMap, error::Error, path::PathBuf};

#[derive(Debug, Default)]
pub(crate) struct RustSettings {
    properties: RustProperties,
    workspaces: BTreeMap<PathBuf, RustWorkspaceSettings>,
    projects: BTreeMap<PathBuf, RustProperties>,
    standalone: Option<Vec<PathBuf>>,
}

impl RustSettings {
    pub(crate) fn parse(value: &Value) -> Result<Self, Box<dyn Error>> {
        let mut supported = RustProperties::NAMES.to_vec();
        supported.extend(["workspaces", "projects", "standalone"]);

        let object = ConfigurationObject::parse("rust", value, &supported, &["dependencies"])?;

        let mut workspaces = BTreeMap::new();

        for (key, value) in object.entries("workspaces")? {
            let path = ConfigurationPath::directory("rust.workspaces", key)?;
            let settings = RustWorkspaceSettings::parse(&format!("rust.workspaces.{key}"), value)?;

            if workspaces.insert(path, settings).is_some() {
                return Err(format!("workspace \"{key}\" is declared twice").into());
            }
        }

        let mut projects = BTreeMap::new();

        for (key, value) in object.entries("projects")? {
            let path = ConfigurationPath::directory("rust.projects", key)?;
            let name = format!("rust.projects.{key}");
            let project = ConfigurationObject::parse(
                &name,
                value,
                &RustProperties::NAMES,
                &["dependencies"],
            )?;

            if projects
                .insert(path, RustProperties::parse(&project)?)
                .is_some()
            {
                return Err(format!("project \"{key}\" is declared twice").into());
            }
        }

        let standalone = match object.strings("standalone")? {
            Some(paths) => Some(
                paths
                    .into_iter()
                    .map(|path| ConfigurationPath::directory("rust.standalone", path))
                    .collect::<Result<Vec<_>, _>>()?,
            ),
            None => None,
        };

        Ok(Self {
            properties: RustProperties::parse(&object)?,
            workspaces,
            projects,
            standalone,
        })
    }

    /// Whether any Rust convention is written, at any level.
    pub(crate) fn declared(&self) -> bool {
        self.properties.declared()
            || !self.workspaces.is_empty()
            || !self.projects.is_empty()
            || self
                .standalone
                .as_ref()
                .is_some_and(|paths| !paths.is_empty())
    }

    pub(crate) fn properties(&self, scope: &Scope) -> Option<&RustProperties> {
        match scope {
            Scope::Project(path) => self.projects.get(path),
            Scope::Workspace(path) => self
                .workspaces
                .get(path)
                .map(RustWorkspaceSettings::properties),
            Scope::Language => Some(&self.properties),
        }
    }

    pub(crate) fn workspaces(&self) -> &BTreeMap<PathBuf, RustWorkspaceSettings> {
        &self.workspaces
    }

    pub(crate) fn projects(&self) -> &BTreeMap<PathBuf, RustProperties> {
        &self.projects
    }

    pub(crate) fn standalone(&self) -> Option<&Vec<PathBuf>> {
        self.standalone.as_ref()
    }
}
