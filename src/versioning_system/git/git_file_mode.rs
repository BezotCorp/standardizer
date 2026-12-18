#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub(crate) enum GitFileMode {
    Regular,
    Executable,
    SymbolicLink,
    GitLink,
    Tree,
}

impl GitFileMode {
    pub(crate) fn parse(value: &str) -> Option<Self> {
        match value {
            "100644" => Some(Self::Regular),
            "100755" => Some(Self::Executable),
            "120000" => Some(Self::SymbolicLink),
            "160000" => Some(Self::GitLink),
            "040000" => Some(Self::Tree),
            _ => None,
        }
    }

    pub(crate) fn as_str(self) -> &'static str {
        match self {
            Self::Regular => "100644",
            Self::Executable => "100755",
            Self::SymbolicLink => "120000",
            Self::GitLink => "160000",
            Self::Tree => "040000",
        }
    }

    pub(crate) fn is_regular(self) -> bool {
        matches!(self, Self::Regular | Self::Executable)
    }
}
