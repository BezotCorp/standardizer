#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum ToolSource {
    Project,
    Managed,
    /// The toolchain the conventions select, through Rustup.
    Toolchain,
    Path,
}

impl ToolSource {
    /// The source as the graphical interface names it.
    pub(crate) fn interface_label(self) -> &'static str {
        match self {
            Self::Project => "Projet",
            Self::Managed => "Standardizer",
            Self::Toolchain => "Chaîne Rust du projet",
            Self::Path => "Système (PATH)",
        }
    }

    pub(crate) fn label(self) -> &'static str {
        match self {
            Self::Project => "project",
            Self::Managed => "standardizer",
            Self::Toolchain => "toolchain",
            Self::Path => "system",
        }
    }
}
