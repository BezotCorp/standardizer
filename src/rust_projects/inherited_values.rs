use std::{
    error::Error,
    path::{Path, PathBuf},
};

use toml_edit::{Array, DocumentMut, InlineTable, Item, TableLike, Value};

use crate::{
    configuration::Resolved,
    project_files::RepositoryPath,
    rust_projects::{CargoManifest, CargoTopology, RustCompatibility, RustEdition, TomlProperty},
};

/// Writes into a package leaving its workspace the values it inherited from it,
/// as long as their meaning can be preserved.
pub(crate) struct InheritedValues;

impl InheritedValues {
    /// Package properties holding a path relative to the manifest declaring them.
    const PATHS: [&str; 2] = ["license-file", "readme"];

    pub(crate) fn materialize(
        topology: &mut CargoTopology,
        directory: &Path,
        source: &Path,
        declared: &Resolved<Vec<PathBuf>>,
    ) -> Result<(), Box<dyn Error>> {
        let Some(workspace) = topology
            .manifest(source)
            .and_then(|manifest| manifest.document())
            .cloned()
        else {
            return Err(format!(
                "cannot read the source workspace {}",
                RepositoryPath::display(source)
            )
            .into());
        };

        let up = Self::relative_directory(directory, source)?;
        let manifest = topology.manifest_mut(directory)?;
        let document = manifest.document_mut()?;
        let mut written = Vec::new();

        Self::resolver(document, &workspace, &mut written)?;

        Self::package(document, &workspace, Some(&up), &mut written)?;
        Self::lints(document, &workspace, &mut written)?;
        Self::dependencies(document.as_table_mut(), &workspace, Some(&up), &mut written)?;

        Self::root_configuration(document, &workspace, &up, &mut written)?;

        if let Some(targets) = document.get_mut("target").and_then(Item::as_table_like_mut) {
            for (_, target) in targets.iter_mut() {
                if let Some(target) = target.as_table_like_mut() {
                    Self::dependencies(target, &workspace, Some(&up), &mut written)?;
                }
            }
        }

        if !written.is_empty() {
            manifest.add_reason(format!(
                "{} must be materialized from workspace {} for standalone operation ({declared})",
                written.join(", "),
                RepositoryPath::display(source)
            ));
        }

        Ok(())
    }

    fn resolver(
        document: &mut DocumentMut,
        workspace: &DocumentMut,
        written: &mut Vec<String>,
    ) -> Result<(), Box<dyn Error>> {
        let explicit = TomlProperty::item(workspace, &["workspace", "resolver"])
            .or_else(|| TomlProperty::item(workspace, &["package", "resolver"]));

        let resolver = if let Some(explicit) = explicit {
            explicit
                .as_str()
                .ok_or("the source workspace resolver is not a string")?
        } else if TomlProperty::item(workspace, &["package"]).is_some() {
            let edition = if TomlProperty::inherited(workspace, "edition") {
                TomlProperty::string(workspace, &["workspace", "package", "edition"])
                    .ok_or("the source workspace has no inherited edition")?
            } else {
                match TomlProperty::item(workspace, &["package", "edition"]) {
                    Some(edition) => edition
                        .as_str()
                        .ok_or("the source workspace edition is not a string")?,
                    None => "2015",
                }
            };

            RustEdition::parse(edition)
                .map(RustCompatibility::resolver)
                .ok_or_else(|| format!("cannot determine the resolver for edition {edition}"))?
        } else {
            // A virtual workspace without an explicit resolver uses 1.
            "1"
        };

        if RustCompatibility::resolver_requirement(resolver).is_none() {
            return Err(format!("unsupported source workspace resolver {resolver}").into());
        }

        let (target, other) = if TomlProperty::item(document, &["workspace"]).is_some() {
            ("workspace", "package")
        } else {
            ("package", "workspace")
        };

        if TomlProperty::place_exclusively(document, "resolver", resolver, target, other)? {
            written.push("resolver".to_owned());
        }

        Ok(())
    }

    fn relative_directory(from: &Path, to: &Path) -> Result<String, Box<dyn Error>> {
        let from: Vec<_> = from.components().collect();
        let to: Vec<_> = to.components().collect();

        let common = from
            .iter()
            .zip(&to)
            .take_while(|(left, right)| left == right)
            .count();

        let mut relative = "../".repeat(from.len() - common);

        for component in &to[common..] {
            let component = component.as_os_str().to_str().ok_or_else(|| {
                format!(
                    "cannot represent inherited Cargo path from {} to {}",
                    from.iter().collect::<std::path::PathBuf>().display(),
                    to.iter().collect::<std::path::PathBuf>().display(),
                )
            })?;

            relative.push_str(component);
            relative.push('/');
        }

        Ok(relative)
    }

    /// Root-only Cargo configuration becomes effective in the
    /// package once it leaves its workspace.
    fn root_configuration(
        document: &mut DocumentMut,
        workspace: &DocumentMut,
        up: &str,
        written: &mut Vec<String>,
    ) -> Result<(), Box<dyn Error>> {
        for section in ["profile", "patch", "replace"] {
            let Some(original) = workspace.get(section) else {
                continue;
            };

            let mut projected = original.clone();

            match section {
                "patch" => {
                    let registries = projected
                        .as_table_like_mut()
                        .ok_or("'patch' is not a TOML table")?;

                    for (registry, dependencies) in registries.iter_mut() {
                        let dependencies = dependencies
                            .as_table_like_mut()
                            .ok_or_else(|| format!("'patch.{registry}' is not a TOML table"))?;

                        Self::rebase_dependencies(dependencies, up, &format!("patch.{registry}"))?;
                    }
                }
                "replace" => {
                    let dependencies = projected
                        .as_table_like_mut()
                        .ok_or("'replace' is not a TOML table")?;

                    Self::rebase_dependencies(dependencies, up, "replace")?;
                }
                _ => {}
            }

            // Do not silently overwrite a different configuration
            // already written in the package.
            if let Some(existing) = document.get(section) {
                if !Self::equivalent(existing, &projected)? {
                    return Err(format!(
                        "conflicting root configuration '{section}' in the package and its workspace"
                    )
                    .into());
                }

                continue;
            }

            Self::reset_positions(&mut projected);
            document.insert(section, projected);
            written.push(section.to_owned());
        }

        Ok(())
    }

    /// Compares inherited configuration independently of its representation.
    fn equivalent(left: &Item, right: &Item) -> Result<bool, Box<dyn Error>> {
        fn tables(left: &dyn TableLike, right: &dyn TableLike) -> bool {
            left.iter().count() == right.iter().count()
                && left
                    .iter()
                    .all(|(key, value)| right.get(key).is_some_and(|other| items(value, other)))
        }

        fn values(left: &Value, right: &Value) -> bool {
            match (left, right) {
                (Value::String(left), Value::String(right)) => left.value() == right.value(),
                (Value::Integer(left), Value::Integer(right)) => left.value() == right.value(),
                (Value::Float(left), Value::Float(right)) => {
                    left.value() == right.value()
                        || (left.value().is_nan() && right.value().is_nan())
                }
                (Value::Boolean(left), Value::Boolean(right)) => left.value() == right.value(),
                (Value::Datetime(left), Value::Datetime(right)) => left.value() == right.value(),
                (Value::Array(left), Value::Array(right)) => {
                    left.len() == right.len()
                        && left
                            .iter()
                            .zip(right.iter())
                            .all(|(left, right)| values(left, right))
                }
                (Value::InlineTable(left), Value::InlineTable(right)) => tables(left, right),
                _ => false,
            }
        }

        fn items(left: &Item, right: &Item) -> bool {
            if let (Some(left), Some(right)) = (left.as_table_like(), right.as_table_like()) {
                return tables(left, right);
            }

            match (left, right) {
                (Item::None, Item::None) => true,
                (Item::Value(left), Item::Value(right)) => values(left, right),
                (Item::ArrayOfTables(left), Item::ArrayOfTables(right)) => {
                    left.len() == right.len()
                        && left
                            .iter()
                            .zip(right.iter())
                            .all(|(left, right)| tables(left, right))
                }
                (Item::ArrayOfTables(left), Item::Value(Value::Array(right)))
                | (Item::Value(Value::Array(right)), Item::ArrayOfTables(left)) => {
                    left.len() == right.len()
                        && left.iter().zip(right.iter()).all(|(left, right)| {
                            right
                                .as_inline_table()
                                .is_some_and(|right| tables(left, right))
                        })
                }
                _ => false,
            }
        }

        Ok(items(left, right))
    }

    fn rebase_dependencies(
        dependencies: &mut dyn TableLike,
        up: &str,
        section: &str,
    ) -> Result<(), Box<dyn Error>> {
        for (name, dependency) in dependencies.iter_mut() {
            let Some(dependency) = dependency.as_table_like_mut() else {
                continue;
            };

            let Some(path) = dependency.get_mut("path") else {
                continue;
            };

            let entry = format!("{section}.{name}.path");

            let original = path
                .as_value()
                .ok_or_else(|| format!("'{entry}' is not a TOML value"))?;

            let relative = original
                .as_str()
                .ok_or_else(|| format!("'{entry}' is not a string"))?;

            let mut replacement = Value::from(Self::rebase(relative, Some(up), &entry)?);

            *replacement.decor_mut() = original.decor().clone();
            *path = Item::Value(replacement);
        }

        Ok(())
    }

    /// Copied tables must receive positions belonging to the
    /// destination document rather than the source document.
    fn reset_positions(item: &mut Item) {
        if let Some(table) = item.as_table_mut() {
            table.set_position(None);

            for (_, child) in table.iter_mut() {
                Self::reset_positions(child);
            }
        }
    }

    fn inherits(item: &Item) -> bool {
        item.get("workspace").and_then(Item::as_bool) == Some(true)
    }

    fn missing(entry: &str) -> Box<dyn Error> {
        format!("it inherits {entry} from its workspace, which does not provide it").into()
    }

    fn rebase(path: &str, up: Option<&str>, entry: &str) -> Result<String, Box<dyn Error>> {
        if Path::new(path).is_absolute() {
            return Ok(path.to_owned());
        }

        up.map(|up| format!("{up}{path}")).ok_or_else(|| {
            format!("it inherits the relative path of {entry} from a workspace outside its parents")
                .into()
        })
    }

    fn package(
        document: &mut DocumentMut,
        workspace: &DocumentMut,
        up: Option<&str>,
        written: &mut Vec<String>,
    ) -> Result<(), Box<dyn Error>> {
        let Some(package) = document
            .get_mut("package")
            .and_then(Item::as_table_like_mut)
        else {
            return Ok(());
        };
        let keys: Vec<String> = package
            .iter()
            .filter(|(_, item)| Self::inherits(item))
            .map(|(key, _)| key.to_owned())
            .collect();

        for key in keys {
            let entry = format!("package.{key}");
            let mut value = TomlProperty::item(workspace, &["workspace", "package", &key])
                .and_then(Item::as_value)
                .cloned()
                .ok_or_else(|| Self::missing(&entry))?;

            if Self::PATHS.contains(&key.as_str())
                && let Some(path) = value.as_str()
            {
                value = Value::from(Self::rebase(path, up, &entry)?);
            }

            let original = package.get(&key).ok_or_else(|| Self::missing(&entry))?;
            Self::preserve_decoration(&mut value, original);
            package.insert(&key, Item::Value(value));

            if let Some(mut key) = package.key_mut(&key) {
                key.leaf_decor_mut().set_suffix(" ");
            }

            written.push(entry);
        }

        Ok(())
    }

    /// A dotted inheritance stores its trailing comment on the workspace
    /// value, whereas an inline table stores it on the outer value.
    fn preserve_decoration(value: &mut Value, original: &Item) {
        if let Some(original) = original.as_value() {
            *value.decor_mut() = original.decor().clone();
        } else {
            value.decor_mut().set_prefix(" ");
            value.decor_mut().set_suffix("");

            if let Some(original) = original.get("workspace").and_then(Item::as_value)
                && let Some(suffix) = original.decor().suffix()
            {
                value.decor_mut().set_suffix(suffix.clone());
            }
        }
    }

    fn lints(
        document: &mut DocumentMut,
        workspace: &DocumentMut,
        written: &mut Vec<String>,
    ) -> Result<(), Box<dyn Error>> {
        if !document.get("lints").is_some_and(Self::inherits) {
            return Ok(());
        }

        let lints = TomlProperty::item(workspace, &["workspace", "lints"])
            .and_then(Item::as_table)
            .ok_or_else(|| Self::missing("lints"))?;
        let mut lints = lints.clone();

        // Only tool tables: `[lints.rust]` rather than an empty `[lints]`.
        lints.set_implicit(true);
        lints.set_position(None);

        for (_, tool) in lints.iter_mut() {
            if let Some(tool) = tool.as_table_mut() {
                tool.set_position(None);
            }
        }

        document.insert("lints", Item::Table(lints));
        written.push("lints".to_owned());

        Ok(())
    }

    fn dependencies(
        scope: &mut dyn TableLike,
        workspace: &DocumentMut,
        up: Option<&str>,
        written: &mut Vec<String>,
    ) -> Result<(), Box<dyn Error>> {
        for kind in CargoManifest::DEPENDENCY_KINDS {
            let Some(table) = scope.get_mut(kind).and_then(Item::as_table_like_mut) else {
                continue;
            };
            let names: Vec<String> = table
                .iter()
                .filter(|(_, item)| Self::inherits(item))
                .map(|(name, _)| name.to_owned())
                .collect();

            for name in names {
                let entry = format!("{kind}.{name}");
                let shared = TomlProperty::item(workspace, &["workspace", "dependencies", &name])
                    .ok_or_else(|| Self::missing(&entry))?;
                let member = table.get(&name).ok_or_else(|| Self::missing(&entry))?;
                let mut merged = Self::merge(shared, member, up, &entry)?;

                Self::preserve_decoration(&mut merged, member);

                table.insert(&name, Item::Value(merged));

                if let Some(mut key) = table.key_mut(&name) {
                    key.leaf_decor_mut().set_suffix(" ");
                }

                written.push(entry);
            }
        }

        Ok(())
    }

    /// The workspace dependency, with what the member adds to it.
    fn merge(
        shared: &Item,
        member: &Item,
        up: Option<&str>,
        entry: &str,
    ) -> Result<Value, Box<dyn Error>> {
        let mut merged = InlineTable::new();

        if let Some(version) = shared.as_str() {
            merged.insert("version", version.into());
        } else {
            let shared = shared.as_table_like().ok_or_else(|| Self::missing(entry))?;

            for (key, value) in shared.iter() {
                let mut value = value
                    .as_value()
                    .cloned()
                    .ok_or_else(|| Self::missing(entry))?;

                if key == "path"
                    && let Some(path) = value.as_str()
                {
                    value = Value::from(Self::rebase(path, up, entry)?);
                }

                value.decor_mut().clear();
                merged.insert(key, value);
            }
        }

        if member.get("optional").and_then(Item::as_bool) == Some(true) {
            merged.insert("optional", true.into());
        }

        // A member can only enable default features the workspace disabled.
        if member.get("default-features").and_then(Item::as_bool) == Some(true) {
            merged.remove("default-features");
        }

        if let Some(added) = member.get("features").and_then(Item::as_array) {
            let mut features: Array = merged
                .get("features")
                .and_then(Value::as_array)
                .cloned()
                .unwrap_or_default();

            for feature in added.iter().filter_map(Value::as_str) {
                if !features.iter().any(|known| known.as_str() == Some(feature)) {
                    features.push(feature);
                }
            }

            features.fmt();
            merged.insert("features", Value::Array(features));
        }

        merged.fmt();

        let mut merged = Value::InlineTable(merged);
        merged.decor_mut().set_prefix(" ");

        Ok(merged)
    }
}
