use std::{error::Error, ffi::OsString, str};

use crate::versioning_system::{GitFileMode, GitIndexEntry, GitObjectId};

/// How a published file is to be staged. It is persisted with the transaction,
/// so that a recovery stages exactly what was decided.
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
    const VALIDATION_PREFIX: &[u8] = b"validate ";
    const UNSTAGED_PREFIX: &[u8] = b"unstaged ";

    /// For a native file the developer configuration corrects: staged only if
    /// it matched `index` beforehand.
    pub(crate) fn native(index: Option<&GitIndexEntry>) -> Self {
        index.map_or(Self::Never, |entry| Self::Native(entry.clone()))
    }

    /// One failing file leaves every formatted source unstaged.
    pub(crate) fn formatted(index: GitIndexEntry, all_passed: bool) -> Self {
        if all_passed {
            Self::Formatted(index)
        } else {
            Self::Never
        }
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

    /// Disables staging while retaining the original publication authority.
    pub(crate) fn without_staging(bytes: &[u8]) -> Vec<u8> {
        if bytes.starts_with(Self::UNSTAGED_PREFIX) {
            return bytes.to_vec();
        }

        let mut encoded = Self::UNSTAGED_PREFIX.to_vec();
        encoded.extend_from_slice(bytes);
        encoded
    }

    pub(crate) fn staging_allowed(bytes: &[u8]) -> bool {
        !bytes.starts_with(Self::UNSTAGED_PREFIX)
    }

    /// Persists the validation requirement independently of staging authority.
    pub(crate) fn require_validation(bytes: &[u8]) -> Vec<u8> {
        let unstaged = bytes.starts_with(Self::UNSTAGED_PREFIX);
        let request = bytes.strip_prefix(Self::UNSTAGED_PREFIX).unwrap_or(bytes);

        if request.starts_with(Self::VALIDATION_PREFIX) {
            return bytes.to_vec();
        }

        let mut encoded = Vec::with_capacity(Self::VALIDATION_PREFIX.len() + bytes.len());

        if unstaged {
            encoded.extend_from_slice(Self::UNSTAGED_PREFIX);
        }

        encoded.extend_from_slice(Self::VALIDATION_PREFIX);
        encoded.extend_from_slice(request);

        encoded
    }

    /// Reads both the staging authority and the persisted validation requirement.
    pub(crate) fn decode_with_validation(bytes: &[u8]) -> Result<(Self, bool), Box<dyn Error>> {
        let bytes = bytes.strip_prefix(Self::UNSTAGED_PREFIX).unwrap_or(bytes);
        let explicit = bytes.strip_prefix(Self::VALIDATION_PREFIX);
        let request = Self::decode(explicit.unwrap_or(bytes))?;
        let validation = explicit.is_some() || request.is_formatted();

        Ok((request, validation))
    }

    pub(crate) fn encode(&self) -> Vec<u8> {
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
        .into_bytes()
    }

    pub(crate) fn decode(bytes: &[u8]) -> Result<Self, Box<dyn Error>> {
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
