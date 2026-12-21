use std::{error::Error, ffi::OsString};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum ConformanceIntent {
    Check,
    Fix,
    Resume,
}

impl ConformanceIntent {
    pub(crate) fn from_arguments(
        mut arguments: impl Iterator<Item = OsString>,
    ) -> Result<Self, Box<dyn Error>> {
        let usage = "usage: standardizer <check|fix|resume>";
        let intent = match arguments.next().as_deref().and_then(|arg| arg.to_str()) {
            Some("check") => Self::Check,
            Some("fix") => Self::Fix,
            Some("resume") => Self::Resume,
            _ => return Err(usage.into()),
        };

        if arguments.next().is_some() {
            return Err(format!("'{}' takes no argument\n\n{usage}", intent.name()).into());
        }

        Ok(intent)
    }

    pub(crate) fn name(self) -> &'static str {
        match self {
            Self::Check => "check",
            Self::Fix => "fix",
            Self::Resume => "resume",
        }
    }
}
