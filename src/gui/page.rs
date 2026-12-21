/// What the window shows.
#[derive(Clone, Copy, Eq, PartialEq)]
pub(crate) enum Page {
    Conventions,
    Configuration,
    Tools,
}

impl Page {
    /// Every page, in the order of the tabs.
    pub(crate) const ALL: [Self; 3] = [Self::Conventions, Self::Configuration, Self::Tools];

    /// Returns a human-readable label for the page.
    pub(crate) fn label(&self) -> &'static str {
        match self {
            Self::Conventions => "Conventions effectives",
            Self::Configuration => "Configuration",
            Self::Tools => "Outils",
        }
    }
}
