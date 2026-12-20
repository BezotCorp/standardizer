use crate::tools::{ToolContext, ToolManager};
use standardizer_common::tools::Tool;

/// What the tool manager does to the installation of a tool.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub(crate) enum ToolOperation {
    Install,
    Reinstall,
    Uninstall,
}

impl ToolOperation {
    /// The action, as named on the button that triggers it.
    pub(crate) fn verb(self) -> &'static str {
        match self {
            Self::Install => "Installer",
            Self::Reinstall => "Réinstaller",
            Self::Uninstall => "Désinstaller",
        }
    }

    pub(crate) fn progress_label(self) -> &'static str {
        match self {
            Self::Install => "Installation en cours…",
            Self::Reinstall => "Réinstallation en cours…",
            Self::Uninstall => "Désinstallation en cours…",
        }
    }

    /// What the operation puts at risk for `tool`. An operation that destroys
    /// nothing has no warning, and needs no confirmation.
    pub(crate) fn warning(self, tool: Tool) -> Option<&'static str> {
        match (tool, self) {
            (_, Self::Install) => None,
            (Tool::Biome, Self::Reinstall) => Some(
                "La copie de Biome gérée par Standardizer sera remplacée. En cas d’échec, cette installation pourrait devenir indisponible. Les installations externes ne seront pas modifiées.",
            ),
            (Tool::Biome, Self::Uninstall) => Some(
                "La copie de Biome gérée par Standardizer sera supprimée. Les installations externes ne seront pas modifiées.",
            ),
            (Tool::Rustfmt, Self::Reinstall) => Some(
                "Rustfmt sera désinstallé avant d’être réinstallé. En cas d’échec, Rustfmt pourrait rester indisponible pour tous les projets et applications utilisant la chaîne Rust du contexte affiché.",
            ),
            (Tool::Rustfmt, Self::Uninstall) => Some(
                "Cette désinstallation affectera tous les projets et applications utilisant la chaîne Rust du contexte affiché, notamment les éditeurs de code. Cette opération ne concerne pas uniquement Standardizer.",
            ),
        }
    }

    /// Performs the operation in `context`, and tells the outcome to the
    /// person.
    pub(crate) fn execute(self, tool: Tool, context: &ToolContext) -> Result<String, String> {
        let name = tool.display_name();

        match self {
            Self::Install => ToolManager::install(tool, context)
                .map(|path| format!("{name} installé : {}", path.display()))
                .map_err(|error| format!("Échec de l’installation : {error}")),
            Self::Reinstall => ToolManager::reinstall(tool, context)
                .map(|path| format!("{name} réinstallé : {}", path.display()))
                .map_err(|error| format!("Échec de la réinstallation : {error}")),
            Self::Uninstall => ToolManager::uninstall(tool, context)
                .map(|removed| {
                    if removed {
                        format!("{name} : installation désinstallée")
                    } else {
                        format!("{name} : aucune installation gérée")
                    }
                })
                .map_err(|error| format!("Échec de la désinstallation : {error}")),
        }
    }
}
