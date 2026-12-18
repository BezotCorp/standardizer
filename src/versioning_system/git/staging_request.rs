use std::{error::Error, ffi::OsString, str};

use crate::versioning_system::{GitFileMode, GitIndexEntry, GitObjectId};

/// How a published file is to be staged. It is persisted with the transaction,
/// through a `StagingInstruction`, so that a recovery stages exactly what was
/// decided.
#[derive(Eq, PartialEq)]
pub(crate) enum StagingRequest {
    Never,
    /// Governed by the team: staged as a whole, personal modifications
    /// included, tracked or not. Holds the index entry observed beforehand,
    /// which must not change under our feet.
    Administered(Option<GitIndexEntry>),
    /// A native file that matched this index entry before its correction.
    Native(GitIndexEntry),
    /// A formatted source that matched this index entry before.
    Formatted(GitIndexEntry),
}

impl StagingRequest {
    const ADMINISTERED: &str = "administered";
    const NATIVE: &str = "native";
    const FORMATTED: &str = "formatted";

    /// For a native file the developer configuration corrects: staged only if
    /// it matched `index` beforehand.
    pub(crate) fn native(index: Option<&GitIndexEntry>) -> Self {
        index.map_or(Self::Never, |entry| Self::Native(entry.clone()))
    }

    pub(crate) fn is_never(&self) -> bool {
        matches!(self, Self::Never)
    }

    pub(crate) fn is_administered(&self) -> bool {
        matches!(self, Self::Administered(_))
    }

    pub(crate) fn is_formatted(&self) -> bool {
        matches!(self, Self::Formatted(_))
    }

    /// The index entry the file must still match for its publication to be
    /// authorized, when the request depends on one.
    pub(crate) fn required_entry(&self) -> Option<&GitIndexEntry> {
        match self {
            Self::Native(entry) | Self::Formatted(entry) => Some(entry),
            Self::Never | Self::Administered(_) => None,
        }
    }

    pub(in crate::versioning_system::git) fn encode(&self) -> String {
        let observed = |kind: &str, entry: &GitIndexEntry| {
            format!(
                "{kind} {} {}",
                entry.mode().as_str(),
                entry.object_id().as_os_str().to_string_lossy()
            )
        };

        match self {
            Self::Never => String::new(),
            Self::Administered(None) => Self::ADMINISTERED.to_owned(),
            Self::Administered(Some(entry)) => observed(Self::ADMINISTERED, entry),
            Self::Native(entry) => observed(Self::NATIVE, entry),
            Self::Formatted(entry) => observed(Self::FORMATTED, entry),
        }
    }

    pub(in crate::versioning_system::git) fn decode(bytes: &[u8]) -> Result<Self, Box<dyn Error>> {
        let text = str::from_utf8(bytes)?;
        let fields: Vec<&str> = text.split(' ').collect();
        let entry = |mode: &str, object: &str| {
            if !matches!(object.len(), 40 | 64)
                || !object
                    .bytes()
                    .all(|byte| byte.is_ascii_digit() || matches!(byte, b'a'..=b'f'))
            {
                return None;
            }

            GitFileMode::parse(mode)
                .map(|mode| GitIndexEntry::new(GitObjectId::new(OsString::from(object)), mode))
        };

        let request = match fields.as_slice() {
            [""] => Some(Self::Never),
            [Self::ADMINISTERED] => Some(Self::Administered(None)),
            [Self::ADMINISTERED, mode, object] => {
                entry(mode, object).map(|entry| Self::Administered(Some(entry)))
            }
            [Self::NATIVE, mode, object] => entry(mode, object)
                .filter(|entry| entry.mode().is_regular())
                .map(Self::Native),
            [Self::FORMATTED, mode, object] => entry(mode, object)
                .filter(|entry| entry.mode().is_regular())
                .map(Self::Formatted),
            _ => None,
        };

        request.ok_or_else(|| "invalid staging request".into())
    }
}
