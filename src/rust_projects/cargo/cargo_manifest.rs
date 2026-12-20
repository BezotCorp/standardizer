use crate::{native_correction::NativeCorrection, rust_projects::TomlProperty};
use std::{
    error::Error,
    path::{Path, PathBuf},
};
use toml_edit::{DocumentMut, Item, TableLike};

/// One `Cargo.toml`, either read from disk or still to be created.
pub(crate) struct CargoManifest {
    original: Option<String>,
    document: Result<DocumentMut, String>,
    reasons: Vec<String>,
    administered: bool,
}

impl CargoManifest {
    pub(crate) const FILE_NAME: &str = "Cargo.toml";

    /// The tables of dependencies, which a manifest may also write per target.
    pub(crate) const DEPENDENCY_KINDS: [&str; 5] = [
        "dependencies",
        "dev-dependencies",
        "dev_dependencies",
        "build-dependencies",
        "build_dependencies",
    ];

    /// The manifest of the package or workspace in `directory`.
    pub(crate) fn path_in(directory: &Path) -> PathBuf {
        directory.join(Self::FILE_NAME)
    }

    pub(crate) fn new(content: String) -> Self {
        Self {
            document: content
                .parse::<DocumentMut>()
                .map_err(|error| error.to_string()),
            original: Some(content),
            reasons: Vec::new(),
            administered: false,
        }
    }

    pub(crate) fn absent() -> Self {
        Self {
            original: None,
            document: Ok(DocumentMut::new()),
            reasons: Vec::new(),
            administered: false,
        }
    }

    pub(crate) fn document(&self) -> Option<&DocumentMut> {
        self.document.as_ref().ok()
    }

    pub(crate) fn parse_error(&self) -> Option<&str> {
        self.document.as_ref().err().map(String::as_str)
    }

    pub(crate) fn document_mut(&mut self) -> Result<&mut DocumentMut, Box<dyn Error>> {
        self.document.as_mut().map_err(|error| error.clone().into())
    }

    /// Marks the manifest as governed by a team convention.
    pub(crate) fn administer(&mut self) {
        self.administered = true;
    }

    pub(crate) fn administered(&self) -> bool {
        self.administered
    }

    /// The correction of the manifest in `directory`, when it differs from
    /// what is written.
    pub(crate) fn correction(&self, directory: &Path) -> Option<NativeCorrection> {
        if self.reasons.is_empty() {
            return None;
        }

        Some(NativeCorrection::new(
            Self::path_in(directory),
            self.original.clone(),
            self.document()?.to_string(),
            self.reasons.clone(),
        ))
    }

    pub(crate) fn add_reason(&mut self, reason: String) {
        self.reasons.push(reason);
    }

    fn item(&self, path: &[&str]) -> Option<&Item> {
        TomlProperty::item(self.document()?, path)
    }

    pub(crate) fn has_package(&self) -> bool {
        self.item(&["package"]).is_some_and(Item::is_table_like)
    }

    pub(crate) fn has_workspace(&self) -> bool {
        self.item(&["workspace"]).is_some_and(Item::is_table_like)
    }

    pub(crate) fn workspace_members(&self) -> Vec<String> {
        self.strings(&["workspace", "members"])
    }

    pub(crate) fn workspace_exclude(&self) -> Vec<String> {
        self.strings(&["workspace", "exclude"])
    }

    pub(crate) fn package_workspace(&self) -> Option<&str> {
        self.item(&["package", "workspace"])?.as_str()
    }

    /// The path of each path dependency, and whether it is written in the
    /// `[workspace.dependencies]` of `root` and therefore relative to it.
    pub(crate) fn path_dependencies(&self, root: Option<&Self>) -> Vec<(String, bool)> {
        let mut dependencies = Vec::new();

        for (_, table) in self.dependency_tables(&Self::DEPENDENCY_KINDS) {
            for (name, dependency) in table.iter() {
                if let Some(path) = dependency.get("path").and_then(Item::as_str) {
                    dependencies.push((path.to_owned(), false));
                } else if dependency.get("workspace").and_then(Item::as_bool) == Some(true)
                    && let Some(path) = root
                        .and_then(|root| root.item(&["workspace", "dependencies", name, "path"]))
                        .and_then(Item::as_str)
                {
                    dependencies.push((path.to_owned(), true));
                }
            }
        }

        dependencies
    }

    /// Local dependencies declared by the workspace.
    pub(crate) fn workspace_dependency_paths(&self) -> Vec<String> {
        self.item(&["workspace", "dependencies"])
            .and_then(Item::as_table_like)
            .map(|dependencies| {
                dependencies
                    .iter()
                    .filter_map(|(_, dependency)| {
                        dependency
                            .get("path")
                            .and_then(Item::as_str)
                            .map(str::to_owned)
                    })
                    .collect()
            })
            .unwrap_or_default()
    }

    /// The entries this manifest inherits from its workspace, which Cargo
    /// understands since Rust 1.64.
    pub(crate) fn inherited_entries(&self) -> Vec<String> {
        let inherits = |item: &Item| {
            item.as_table_like()
                .and_then(|table| table.get("workspace"))
                .and_then(Item::as_bool)
                == Some(true)
        };
        let mut entries = Vec::new();

        if let Some(package) = self.item(&["package"]).and_then(Item::as_table_like) {
            entries.extend(
                package
                    .iter()
                    .filter(|(_, item)| inherits(item))
                    .map(|(key, _)| format!("package.{key}")),
            );
        }

        if self.item(&["lints"]).is_some_and(inherits) {
            entries.push("lints".to_owned());
        }

        for (kind, table) in self.dependency_tables(&Self::DEPENDENCY_KINDS) {
            entries.extend(
                table
                    .iter()
                    .filter(|(_, item)| inherits(item))
                    .map(|(name, _)| format!("{kind}.{name}")),
            );
        }

        entries
    }

    /// Dependency tables of every kind, including the platform-specific ones.
    fn dependency_tables(&self, kinds: &[&'static str]) -> Vec<(&'static str, &dyn TableLike)> {
        let Some(document) = self.document() else {
            return Vec::new();
        };
        let mut scopes: Vec<&dyn TableLike> = vec![document.as_table()];

        if let Some(targets) = self.item(&["target"]).and_then(Item::as_table_like) {
            scopes.extend(targets.iter().filter_map(|(_, item)| item.as_table_like()));
        }

        scopes
            .into_iter()
            .flat_map(|scope| {
                kinds
                    .iter()
                    .filter_map(move |kind| Some((*kind, scope.get(kind)?.as_table_like()?)))
            })
            .collect()
    }

    fn strings(&self, path: &[&str]) -> Vec<String> {
        self.item(path)
            .and_then(Item::as_array)
            .map(|array| {
                array
                    .iter()
                    .filter_map(|value| value.as_str().map(str::to_owned))
                    .collect()
            })
            .unwrap_or_default()
    }
}
