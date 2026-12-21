use crate::{
    configuration::{Authority, Scope},
    gui::ConfigurationEditor,
    rust_projects::{RustContext, RustInventory},
    tools::ToolContext,
    versioning_system::GitRepository,
};
use std::{error::Error, path::Path};

/// The repository open in the window: its configuration files, its
/// inventory and the selected scope.
pub(crate) struct OpenRepository {
    repository: GitRepository,
    /// The inventory, or why the configuration or the manifests cannot be read.
    inventory: Result<RustInventory, String>,
    scopes: Vec<Scope>,
    scope: usize,
    editors: Vec<ConfigurationEditor>,
}

impl OpenRepository {
    /// The repository holding `directory`, opened from its root.
    pub(crate) fn open(directory: &Path) -> Result<Self, Box<dyn Error>> {
        let repository = GitRepository::discover_from(directory)?;
        let editors = Authority::ALL
            .into_iter()
            .map(|authority| ConfigurationEditor::load(repository.root(), authority))
            .collect::<Result<Vec<_>, _>>()?;
        let mut open = Self {
            repository,
            inventory: Err(String::new()),
            scopes: Vec::new(),
            scope: 0,
            editors,
        };

        open.reload();

        Ok(open)
    }

    /// Reads the inventory again, after the configuration changed.
    pub(crate) fn reload(&mut self) {
        let selected = self.scopes.get(self.scope).cloned();
        self.inventory = RustInventory::load(&self.repository).map_err(|error| error.to_string());
        self.scopes = self
            .inventory
            .as_ref()
            .map_or_else(|_| vec![Scope::Language], RustInventory::scopes);
        self.scope = self
            .scopes
            .iter()
            .position(|scope| Some(scope) == selected.as_ref())
            .unwrap_or(0);
    }

    pub(crate) fn modified(&self) -> bool {
        self.editors.iter().any(ConfigurationEditor::is_modified)
    }

    pub(crate) fn root(&self) -> &Path {
        self.repository.root()
    }

    pub(crate) fn inventory(&self) -> Result<&RustInventory, &str> {
        self.inventory.as_ref().map_err(String::as_str)
    }

    pub(crate) fn scopes(&self) -> &[Scope] {
        &self.scopes
    }

    pub(crate) fn scope(&self) -> usize {
        self.scope
    }

    pub(crate) fn selected(&self) -> &Scope {
        &self.scopes[self.scope]
    }

    /// Selects scope `number`, and returns the context of its tools.
    pub(crate) fn select(&mut self, number: usize) -> ToolContext {
        self.scope = number.min(self.scopes.len() - 1);

        let root = self.root().to_path_buf();
        let directory = self.selected().directory();
        let rust = match &self.inventory {
            Ok(inventory) => inventory.resolution().context(&root, directory),
            Err(_) => RustContext::new(root.join(directory), None, None),
        };

        ToolContext::new(Some(root), rust)
    }

    /// The configuration editors, with the repository they save into.
    pub(crate) fn editors(&mut self) -> (&GitRepository, &mut [ConfigurationEditor]) {
        (&self.repository, &mut self.editors)
    }
}
