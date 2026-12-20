use crate::{
    configuration::{RepositoryConfiguration, Resolved},
    project_files::RepositoryPath,
    rust_projects::{
        CargoTopology, MemberPatterns, RustCompatibility, RustConvention, RustEdition,
        RustResolution, RustVersion, TomlProperty,
    },
};
use std::{
    collections::BTreeSet,
    error::Error,
    path::{Path, PathBuf},
};
use toml_edit::{Array, Item, Value};

/// Applies the team conventions to the in-memory Cargo manifests.
pub(crate) struct ManifestPlanner;

impl ManifestPlanner {
    /// Package properties Cargo can inherit from `[workspace.package]`.
    const INHERITABLE: [&str; 2] = ["edition", "rust-version"];

    pub(crate) fn plan(
        root: &Path,
        configuration: &RepositoryConfiguration,
        topology: &mut CargoTopology,
    ) -> Result<(), Box<dyn Error>> {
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
        let packages: Vec<PathBuf> = topology.packages().keys().cloned().collect();

        for directory in &workspaces {
            Self::members(topology, directory)?;

            for key in Self::INHERITABLE {
                Self::workspace_package(root, configuration, topology, directory, key)?;
            }
        }

        for directory in &packages {
            let convention = RustResolution::new(configuration, topology).convention(directory);

            convention.validate(&RepositoryPath::display(directory))?;

            for key in Self::INHERITABLE {
                Self::package(configuration, root, topology, directory, key, &convention)?;
            }
        }

        for directory in &workspaces {
            Self::resolver(configuration, topology, directory)?;
        }

        for directory in &packages {
            if !topology.workspaces().contains_key(directory)
                && topology
                    .packages()
                    .get(directory)
                    .is_some_and(|package| package.owner().is_none() || package.detached())
            {
                Self::resolver(configuration, topology, directory)?;
            }
        }

        Ok(())
    }

    /// The value a convention gives to a package property, as written.
    fn desired(convention: &RustConvention, key: &str) -> Option<Resolved<String>> {
        if key == "edition" {
            convention
                .edition()
                .map(|edition| edition.map(|edition| edition.as_str().to_owned()))
        } else {
            convention
                .min_version()
                .map(|version| version.map(RustVersion::to_string))
        }
    }

    /// The minimum release a package will declare once corrected.
    fn minimum(
        configuration: &RepositoryConfiguration,
        root: &Path,
        topology: &CargoTopology,
        convention: &RustConvention,
        directory: &Path,
    ) -> Option<RustVersion> {
        convention
            .min_version()
            .map(|version| version.value().clone())
            .or_else(|| {
                let resolution = RustResolution::new(configuration, topology);

                resolution
                    .native_rust_version(directory)
                    .and_then(RustVersion::parse)
                    .or_else(|| resolution.context(root, directory).rust_version())
            })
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
        manifest.administer();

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

    /// Removes from `default-members` the entries that no longer name a member,
    /// Refuse to broaden the default build implicitly.
    pub(crate) fn default_members(
        topology: &mut CargoTopology,
        root: &Path,
    ) -> Result<(), Box<dyn Error>> {
        let Some(document) = topology
            .manifest(root)
            .and_then(|manifest| manifest.document())
        else {
            return Ok(());
        };
        let Some(entries) = TomlProperty::item(document, &["workspace", "default-members"])
            .and_then(Item::as_array)
        else {
            return Ok(());
        };
        let mut stale = Vec::new();

        for entry in entries.iter() {
            let name = entry.as_str().ok_or("invalid default-members entry")?;

            if RepositoryPath::join(root, name).is_none() {
                continue;
            }

            let pattern = MemberPatterns::new(root, &[name.to_owned()])?;
            let mut found = false;

            for (path, package) in topology.packages() {
                if pattern.matches(path) {
                    if package.member() && package.owner() == Some(root) {
                        found = true;
                    } else if MemberPatterns::is_glob(name) {
                        return Err(format!(
                            "default-members pattern {name} includes a non-member"
                        )
                        .into());
                    }
                }
            }

            if !found {
                stale.push(name.to_owned());
            }
        }

        if stale.is_empty() {
            return Ok(());
        }

        let manifest = topology.manifest_mut(root)?;
        let table = TomlProperty::table(manifest.document_mut()?, &["workspace"])?;
        let defaults = table
            .get_mut("default-members")
            .and_then(Item::as_array_mut)
            .ok_or("invalid default-members")?;

        if defaults.len() == stale.len() {
            return Err(format!("{}: no default-members would remain", root.display()).into());
        }
        defaults.retain(|value| {
            value
                .as_str()
                .is_none_or(|entry| !stale.iter().any(|name| name == entry))
        });

        manifest.administer();
        manifest.add_reason(format!(
            "default-members must not list {}, which is no member of the workspace",
            stale.join(", ")
        ));

        Ok(())
    }

    /// Writes the resolver of the edition governing a workspace root or an
    /// independent package, unless Cargo already uses it.
    fn resolver(
        configuration: &RepositoryConfiguration,
        topology: &mut CargoTopology,
        directory: &Path,
    ) -> Result<(), Box<dyn Error>> {
        let resolution = RustResolution::new(configuration, topology);
        let package = topology.packages().contains_key(directory);
        let convention = if package {
            resolution.convention(directory)
        } else {
            resolution.workspace_convention(directory)
        };
        let Some(resolver) = convention.resolver() else {
            return Ok(());
        };
        let implicit = RustCompatibility::implicit_resolver(
            package
                .then(|| {
                    resolution
                        .native_edition(directory)
                        .and_then(RustEdition::parse)
                })
                .flatten(),
        );

        let workspace = topology
            .manifest(directory)
            .is_some_and(|manifest| manifest.has_workspace());
        let manifest = topology.manifest_mut(directory)?;
        manifest.administer();

        let document = manifest.document_mut()?;
        let explicit = TomlProperty::string(document, &["workspace", "resolver"])
            .or_else(|| TomlProperty::string(document, &["package", "resolver"]));

        let duplicate = TomlProperty::item(document, &["workspace", "resolver"]).is_some()
            && TomlProperty::item(document, &["package", "resolver"]).is_some();

        if !duplicate && explicit.unwrap_or(implicit) == *resolver.value() {
            return Ok(());
        }

        // Cargo refuses the property in both tables, so an existing one is kept.
        let (target, other) = if TomlProperty::item(document, &["workspace", "resolver"]).is_some()
            || (workspace && TomlProperty::item(document, &["package", "resolver"]).is_none())
        {
            ("workspace", "package")
        } else {
            ("package", "workspace")
        };

        if TomlProperty::place_exclusively(document, "resolver", resolver.value(), target, other)? {
            manifest.add_reason(format!(
                "resolver must be \"{}\" ({resolver})",
                resolver.value()
            ));
        }

        Ok(())
    }

    /// Keeps a shared value in `[workspace.package]` instead of repeating it in
    /// every member.
    fn workspace_package(
        root: &Path,
        configuration: &RepositoryConfiguration,
        topology: &mut CargoTopology,
        directory: &Path,
        key: &str,
    ) -> Result<(), Box<dyn Error>> {
        let resolution = RustResolution::new(configuration, topology);

        let Some(shared) = Self::desired(&resolution.workspace_convention(directory), key) else {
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

                let convention = resolution.convention(member);

                centralize
                    && RustCompatibility::supports_inheritance(
                        Self::minimum(configuration, root, topology, &convention, member).as_ref(),
                    )
                    && Self::desired(&convention, key)
                        .is_some_and(|desired| desired.value() == shared.value())
            });

        if !required {
            return Ok(());
        }

        let manifest = topology.manifest_mut(directory)?;
        manifest.administer();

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

    /// Gives a package the governed value, inherited from its workspace when
    /// the workspace shares it and the package's minimum release understands
    /// inheritance, written literally otherwise.
    fn package(
        configuration: &RepositoryConfiguration,
        root: &Path,
        topology: &mut CargoTopology,
        directory: &Path,
        key: &str,
        convention: &RustConvention,
    ) -> Result<(), Box<dyn Error>> {
        let Some(desired) = Self::desired(convention, key) else {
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
        let minimum = Self::minimum(configuration, root, topology, convention, directory);
        let name = RepositoryPath::display(directory);

        let Some(manifest) = topology.manifest(directory) else {
            return Ok(());
        };

        // Cargo older than 1.64 cannot read a manifest inheriting anything.
        if !RustCompatibility::supports_inheritance(minimum.as_ref())
            && let Some(entry) = manifest.inherited_entries().into_iter().find(|entry| {
                !Self::INHERITABLE
                    .iter()
                    .any(|key| *entry == format!("package.{key}"))
            })
        {
            return Err(format!(
                "{name}: inherits {entry} from its workspace, which Rust {} cannot read; workspace inheritance requires Rust {}",
                minimum.map(|minimum| minimum.to_string()).unwrap_or_default(),
                RustCompatibility::inheritance()
            )
            .into());
        }

        let Some(document) = manifest.document() else {
            return Ok(());
        };

        let inherited = TomlProperty::inherited(document, key);
        let current = if inherited {
            shared.as_deref()
        } else {
            match TomlProperty::item(document, &["package", key]) {
                Some(item) => item.as_str(),
                None => (key == "edition").then_some("2015"),
            }
        };

        let inherit = member
            && shared.as_deref() == Some(desired.value().as_str())
            && RustCompatibility::supports_inheritance(minimum.as_ref());

        let conforming = current == Some(desired.value().as_str()) && inherited == inherit;

        let manifest = topology.manifest_mut(directory)?;
        manifest.administer();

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

    fn reason(property: &str, resolved: &Resolved<String>) -> String {
        format!("{property} must be \"{}\" ({resolved})", resolved.value())
    }
}
