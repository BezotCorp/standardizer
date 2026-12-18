use std::path::{Path, PathBuf};

/// A change to one native configuration file, planned from its content at
/// discovery time so that concurrent changes can be detected before writing.
pub(crate) struct NativeCorrection {
    path: PathBuf,
    original: Option<String>,
    corrected: String,
    reasons: Vec<String>,
}

impl NativeCorrection {
    const BYTE_ORDER_MARK: char = '\u{feff}';

    /// `corrected` keeps the line endings and byte order mark of `original`.
    pub(crate) fn new(
        path: PathBuf,
        original: Option<String>,
        mut corrected: String,
        reasons: Vec<String>,
    ) -> Self {
        if let Some(original) = &original {
            if original.contains("\r\n") {
                corrected = corrected.replace("\r\n", "\n").replace('\n', "\r\n");
            }

            if original.starts_with(Self::BYTE_ORDER_MARK)
                && !corrected.starts_with(Self::BYTE_ORDER_MARK)
            {
                corrected.insert(0, Self::BYTE_ORDER_MARK);
            }
        }

        Self {
            path,
            original,
            corrected,
            reasons,
        }
    }

    pub(crate) fn path(&self) -> &Path {
        &self.path
    }

    pub(crate) fn original(&self) -> Option<&str> {
        self.original.as_deref()
    }

    pub(crate) fn corrected(&self) -> &str {
        &self.corrected
    }

    pub(crate) fn reasons(&self) -> &[String] {
        &self.reasons
    }
}
