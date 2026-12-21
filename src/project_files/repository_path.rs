use std::path::{Component, Path, PathBuf};

/// Paths relative to the repository root. The root itself is the empty path.
pub(crate) struct RepositoryPath;

impl RepositoryPath {
    /// Lexically resolves `relative` from `base`, without leaving the repository.
    pub(crate) fn join(base: &Path, relative: &str) -> Option<PathBuf> {
        let mut path = base.to_path_buf();

        for component in Path::new(relative).components() {
            match component {
                Component::CurDir => {}
                Component::Normal(name) => path.push(name),
                Component::ParentDir => {
                    if !path.pop() {
                        return None;
                    }
                }
                Component::RootDir | Component::Prefix(_) => return None,
            }
        }

        Some(path)
    }

    pub(crate) fn display(path: &Path) -> String {
        if path.as_os_str().is_empty() {
            return ".".to_owned();
        }

        #[cfg(windows)]
        {
            path.to_string_lossy().replace('\\', "/")
        }

        #[cfg(not(windows))]
        {
            path.to_string_lossy().into_owned()
        }
    }

    /// `path` as written in a Cargo manifest, with `/` separators. Only the
    /// separators of the platform are converted: elsewhere a backslash belongs
    /// to a name. A name that is not UTF-8 cannot be written.
    pub(crate) fn manifest_text(path: &Path) -> Result<String, String> {
        let text = path.to_str().ok_or_else(|| {
            format!(
                "{} cannot be written in a Cargo manifest: it is not valid UTF-8",
                Self::display(path)
            )
        })?;

        if text.is_empty() {
            return Ok(".".to_owned());
        }

        Ok(if cfg!(windows) {
            text.replace('\\', "/")
        } else {
            text.to_owned()
        })
    }
}
