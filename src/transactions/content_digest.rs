use std::fmt;

use sha2::{Digest, Sha256};

/// The SHA-256 of a file content.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub(crate) struct ContentDigest([u8; 32]);

impl ContentDigest {
    const ABSENT: &str = "absent";

    pub(crate) fn of(content: &[u8]) -> Self {
        Self(Sha256::digest(content).into())
    }

    /// The persisted form of the digest of a file that may not exist.
    pub(crate) fn encode(digest: Option<Self>) -> String {
        digest.map_or_else(|| Self::ABSENT.to_owned(), |digest| digest.to_string())
    }

    pub(crate) fn decode(text: &str) -> Option<Option<Self>> {
        if text == Self::ABSENT {
            return Some(None);
        }

        if text.len() != 64 || !text.bytes().all(|byte| byte.is_ascii_hexdigit()) {
            return None;
        }

        let mut digest = [0; 32];

        for (index, byte) in digest.iter_mut().enumerate() {
            *byte = u8::from_str_radix(&text[index * 2..index * 2 + 2], 16).ok()?;
        }

        Some(Some(Self(digest)))
    }
}

impl fmt::Display for ContentDigest {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        self.0
            .iter()
            .try_for_each(|byte| write!(formatter, "{byte:02x}"))
    }
}
