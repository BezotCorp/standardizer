use std::{env, path::PathBuf};

/// The executables the operating system would find through `PATH`.
pub(crate) struct ExecutableSearch;

impl ExecutableSearch {
    /// The files named after one of `names` in the directories of `PATH`, in
    /// the order the system tries them.
    pub(crate) fn on_path(names: &[&str]) -> Vec<PathBuf> {
        let mut candidates = Vec::new();

        let Some(path) = env::var_os("PATH") else {
            return candidates;
        };

        for directory in env::split_paths(&path) {
            for name in names {
                let candidate = directory.join(name);

                if candidate.is_file() && !candidates.contains(&candidate) {
                    candidates.push(candidate);
                }
            }
        }

        candidates
    }
}
