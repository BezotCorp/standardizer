use crate::{
    configuration::{RepositoryConfiguration, Resolved, RustProperties},
    project_file::RepositoryPath,
    rust_projects::{CargoTopology, RustResolution, TomlProperty},
};
use std::{
    collections::BTreeSet,
    error::Error,
    path::{Path, PathBuf},
};
use toml_edit::{Array, Item, Value};

/// Applies the conventions to the in-memory Cargo manifests.
pub(crate) struct ManifestPlanner;

impl ManifestPlanner {
    /// Package properties Cargo can inherit from `[workspace.package]`.
    const INHERITABLE: [&str; 2] = ["edition", "rust-version"];

    pub(crate) fn plan(
        configuration: &RepositoryConfiguration,
        topology: &mut CargoTopology,
    ) -> Result<(), Box<dyn Error>> {
        Self::validate(configuration, topology)?;

        let detached: Vec<PathBuf> = topology
            .packages()
            .iter()
            .filter(|(_, package)| package.detached())
            .map(|(directory, _)| directory.clone())
            .collect();

        for directory in detached {
            let manifest = topology.manifest_mut(&directory)?;

            TomlProperty::table(manifest.document_mut()?, &["workspace"])?;
            manifest.add_reason("a standalone project must be its own workspace".to_owned());
        }

        let workspaces: Vec<PathBuf> = topology.workspaces().keys().cloned().collect();

        for directory in &workspaces {
            Self::members(topology, directory)?;
            Self::resolver(configuration, topology, directory)?;

            for key in Self::INHERITABLE {
                Self::workspace_package(configuration, topology, directory, key)?;
            }
        }

        let packages: Vec<PathBuf> = topology.packages().keys().cloned().collect();

        for directory in &packages {
            for key in Self::INHERITABLE {
                Self::package(configuration, topology, directory, key)?;
            }

            let independent = topology
                .packages()
                .get(directory)
                .is_some_and(|package| package.owner().is_none() || package.detached());

            if independent {
                Self::resolver(configuration, topology, directory)?;
            }
        }

        Ok(())
    }

    fn validate(
        configuration: &RepositoryConfiguration,
        topology: &CargoTopology,
    ) -> Result<(), Box<dyn Error>> {
        let resolution = RustResolution::new(configuration, topology);

        for (directory, package) in topology.packages() {
            let name = RepositoryPath::display(directory);
            let resolver = resolution.property(directory, RustProperties::resolver);

            if let Some(resolver) = resolver
                && resolver.scope().is_project()
                && package.owner().is_some_and(|owner| owner != directory)
            {
                return Err(format!(
                    "'resolver' of {name} can only be declared for its workspace ({resolver})"
                )
                .into());
            }
        }

        Ok(())
    }

    fn members(topology: &mut CargoTopology, directory: &Path) -> Result<(), Box<dyn Error>> {
        let Some(declared) = topology
            .workspaces()
            .get(directory)
            .and_then(|workspace| workspace.declared_members())
            .cloned()
        else {
            return Ok(());
        };

        let manifest = topology.manifest_mut(directory)?;
        manifest.administer(declared.authority());

        let normalize = |member: &str| {
            RepositoryPath::join(Path::new(""), member)
                .map(|path| RepositoryPath::display(&path))
                .unwrap_or_else(|| member.to_owned())
        };
        let expected: BTreeSet<&str> = declared.value().iter().map(String::as_str).collect();
        let current: BTreeSet<String> = manifest
            .workspace_members()
            .iter()
            .map(|member| normalize(member))
            .collect();

        let has_members = manifest.document().is_some_and(|document| {
            TomlProperty::item(document, &["workspace", "members"]).is_some()
        });

        if has_members
            && current
                .iter()
                .map(String::as_str)
                .eq(expected.iter().copied())
        {
            return Ok(());
        }

        let table = TomlProperty::table(manifest.document_mut()?, &["workspace"])?;

        if !table.contains_key("members") {
            table.insert("members", Item::Value(Value::Array(Array::new())));
        }

        let members = table
            .get_mut("members")
            .and_then(Item::as_array_mut)
            .ok_or("'workspace.members' is not a TOML array")?;

        let prefix = members
            .iter()
            .last()
            .and_then(|value| value.decor().prefix())
            .and_then(|prefix| prefix.as_str())
            .filter(|prefix| prefix.contains('\n'))
            .map(str::to_owned);

        members.retain(|value| {
            value
                .as_str()
                .is_some_and(|member| expected.contains(normalize(member).as_str()))
        });

        for member in declared.value() {
            if current.contains(member) {
                continue;
            }

            match &prefix {
                Some(prefix) => {
                    members.push_formatted(Value::from(member.as_str()).decorated(prefix, ""));
                }
                None => members.push(member.as_str()),
            }
        }

        manifest.add_reason(format!(
            "workspace members must be {} ({declared})",
            declared.value().join(", ")
        ));

        Ok(())
    }

    fn resolver(
        configuration: &RepositoryConfiguration,
        topology: &mut CargoTopology,
        directory: &Path,
    ) -> Result<(), Box<dyn Error>> {
        let Some(resolver) = RustResolution::new(configuration, topology)
            .property(directory, RustProperties::resolver)
        else {
            return Ok(());
        };

        let workspace = topology
            .manifest(directory)
            .is_some_and(|manifest| manifest.has_workspace());
        let manifest = topology.manifest_mut(directory)?;
        manifest.administer(resolver.authority());

        let document = manifest.document_mut()?;

        // Cargo refuses the property in both tables, so an existing one is kept.
        let path = if TomlProperty::item(document, &["workspace", "resolver"]).is_some()
            || (workspace && TomlProperty::item(document, &["package", "resolver"]).is_none())
        {
            "workspace"
        } else {
            "package"
        };

        let other = if path == "workspace" {
            "package"
        } else {
            "workspace"
        };

        let redundant = TomlProperty::item(document, &[other, "resolver"]).is_some();

        let conforming =
            TomlProperty::string(document, &[path, "resolver"]) == Some(resolver.value().as_str());

        if conforming && !redundant {
            return Ok(());
        }

        if redundant {
            TomlProperty::table(document, &[other])?.remove("resolver");
        }

        if !conforming {
            TomlProperty::set_string(document, &[path], "resolver", resolver.value())?;
        }

        manifest.add_reason(Self::reason("resolver", &resolver));

        Ok(())
    }

    /// Keeps a shared value in `[workspace.package]` instead of repeating it in
    /// every member.
    fn workspace_package(
        configuration: &RepositoryConfiguration,
        topology: &mut CargoTopology,
        directory: &Path,
        key: &str,
    ) -> Result<(), Box<dyn Error>> {
        let property = Self::inheritable(key);
        let resolution = RustResolution::new(configuration, topology);

        let Some(shared) = resolution.workspace_property(directory, property) else {
            return Ok(());
        };

        let Some(document) = topology
            .manifest(directory)
            .and_then(|manifest| manifest.document())
        else {
            return Ok(());
        };

        let path = ["workspace", "package", key];

        let conforming = TomlProperty::string(document, &path) == Some(shared.value().as_str());

        let members: Vec<&PathBuf> = topology
            .packages()
            .iter()
            .filter(|(_, package)| package.member() && package.owner() == Some(directory))
            .map(|(member, _)| member)
            .collect();
        let centralize = members.iter().any(|member| *member != directory);

        let required = TomlProperty::item(document, &path).is_some()
            || members.iter().any(|member| {
                let Some(document) = topology
                    .manifest(member)
                    .and_then(|manifest| manifest.document())
                else {
                    return false;
                };

                if TomlProperty::inherited(document, key) {
                    return true;
                }

                centralize
                    && resolution
                        .property(member, property)
                        .is_some_and(|desired| {
                            desired.value() == shared.value()
                                && shared.authority() <= desired.authority()
                        })
            });

        if !required {
            return Ok(());
        }

        let manifest = topology.manifest_mut(directory)?;
        manifest.administer(shared.authority());

        if conforming {
            return Ok(());
        }

        TomlProperty::set_string(
            manifest.document_mut()?,
            &["workspace", "package"],
            key,
            shared.value(),
        )?;
        manifest.add_reason(Self::reason(&format!("workspace.package.{key}"), &shared));

        Ok(())
    }

    fn package(
        configuration: &RepositoryConfiguration,
        topology: &mut CargoTopology,
        directory: &Path,
        key: &str,
    ) -> Result<(), Box<dyn Error>> {
        let Some(desired) = RustResolution::new(configuration, topology)
            .property(directory, Self::inheritable(key))
        else {
            return Ok(());
        };

        let Some(package) = topology.packages().get(directory) else {
            return Ok(());
        };

        let shared = package
            .owner()
            .and_then(|owner| topology.manifest(owner))
            .and_then(|manifest| manifest.document())
            .and_then(|document| TomlProperty::string(document, &["workspace", "package", key]))
            .map(str::to_owned);
        let member = package.member();
        let shared_authority = package.owner().and_then(|owner| {
            RustResolution::new(configuration, topology)
                .workspace_property(owner, Self::inheritable(key))
                .map(|shared| shared.authority())
        });

        let Some(document) = topology
            .manifest(directory)
            .and_then(|manifest| manifest.document())
        else {
            return Ok(());
        };

        let current = if TomlProperty::inherited(document, key) {
            shared.as_deref()
        } else {
            match TomlProperty::item(document, &["package", key]) {
                Some(item) => item.as_str(),
                None => (key == "edition").then_some("2015"),
            }
        };

        let inherited = TomlProperty::inherited(document, key);
        let inherit = member
            && shared.as_deref() == Some(desired.value().as_str())
            && (desired.authority() == crate::configuration::Authority::Developer
                || shared_authority.is_some_and(|authority| authority <= desired.authority()));

        let conforming = current == Some(desired.value().as_str()) && inherited == inherit;

        let manifest = topology.manifest_mut(directory)?;
        manifest.administer(desired.authority());

        if conforming {
            return Ok(());
        }

        if inherit {
            TomlProperty::set_inherited(manifest.document_mut()?, key)?;
        } else {
            TomlProperty::set_string(manifest.document_mut()?, &["package"], key, desired.value())?;
        }

        manifest.add_reason(Self::reason(key, &desired));

        Ok(())
    }

    fn inheritable(key: &str) -> fn(&RustProperties) -> Option<&String> {
        if key == "edition" {
            RustProperties::edition
        } else {
            RustProperties::rust_version
        }
    }

    fn reason(property: &str, resolved: &Resolved<String>) -> String {
        format!("{property} must be \"{}\" ({resolved})", resolved.value())
    }
}
