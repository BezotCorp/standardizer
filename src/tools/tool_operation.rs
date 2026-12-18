pub(crate) enum ToolOperation {
    Install,
    Reinstall,
    Uninstall,
}

impl ToolOperation {
    pub(crate) fn progress_label(&self) -> &'static str {
        match self {
            Self::Install => "Installing Biome…",
            Self::Reinstall => "Reinstalling Biome…",
            Self::Uninstall => "Uninstalling Biome…",
        }
    }
}
