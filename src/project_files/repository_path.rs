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
}
