use crate::configuration::{
    RustProperties, Scope, configuration_object::ConfigurationObject,
    configuration_path::ConfigurationPath, rust_workspace_settings::RustWorkspaceSettings,
};
use serde_json::Value;
use std::{collections::BTreeMap, error::Error, path::PathBuf};

#[derive(Debug, Default)]
pub(crate) struct RustSettings {
    declared: bool,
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

        let properties = RustProperties::parse(&object)?;

        let declared = object.get("edition").is_some()
            || object.get("toolchain").is_some()
            || object.get("rust_version").is_some()
            || object.get("resolver").is_some()
            || !workspaces.is_empty()
            || !projects.is_empty()
            || standalone.as_ref().is_some_and(|paths| !paths.is_empty());

        Ok(Self {
            declared,
            properties,
            workspaces,
            projects,
            standalone,
        })
    }

    pub(crate) fn declared(&self) -> bool {
        self.declared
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
