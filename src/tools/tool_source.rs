#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum ToolSource {
    Project,
    Managed,
    Path,
}

impl ToolSource {
    /// The source as the graphical interface names it.
    pub(crate) fn interface_label(self) -> &'static str {
        match self {
            Self::Project => "Projet",
            Self::Managed => "Standardizer",
            Self::Path => "Système (PATH)",
        }
    }

    pub(crate) fn label(self) -> &'static str {
        match self {
            Self::Project => "project",
            Self::Managed => "standardizer",
            Self::Path => "system",
        }
    }
}
