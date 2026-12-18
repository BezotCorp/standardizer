use crate::project_files::RepositoryPath;
use globset::{GlobBuilder, GlobMatcher};
use std::{
    error::Error,
    path::{Path, PathBuf},
};

/// The `members` of one workspace, resolved from the repository root.
pub(crate) struct MemberPatterns {
    literals: Vec<PathBuf>,
    globs: Vec<(PathBuf, GlobMatcher)>,
}

impl MemberPatterns {
    pub(crate) fn new(workspace: &Path, members: &[String]) -> Result<Self, Box<dyn Error>> {
        let mut literals = Vec::new();
        let mut globs = Vec::new();

        for member in members {
            let Some(path) = RepositoryPath::join(workspace, member) else {
                continue;
            };

            if !Self::is_glob(member) {
                literals.push(path);
                continue;
            }

            let mut base = workspace.to_path_buf();
            let mut pattern = PathBuf::new();
            let mut found_glob = false;

            for component in Path::new(member).components() {
                match component {
                    std::path::Component::CurDir => {}
                    std::path::Component::ParentDir => {
                        if found_glob {
                            pattern.pop();

                            if pattern.as_os_str().is_empty() {
                                found_glob = false;
                            }
                        } else {
                            base.pop();
                        }
                    }
                    std::path::Component::Normal(value) => {
                        if !found_glob {
                            found_glob = value.to_str().is_some_and(Self::is_glob);
                        }

                        if found_glob {
                            pattern.push(value);
                        } else {
                            base.push(value);
                        }
                    }
                    std::path::Component::RootDir | std::path::Component::Prefix(_) => {
                        unreachable!("member path was already validated");
                    }
                }
            }

            if !found_glob {
                literals.push(path);
                continue;
            }

            let pattern = pattern
                .to_str()
                .ok_or_else(|| format!("cannot represent member glob \"{member}\""))?;

            #[cfg(windows)]
            let pattern = pattern.replace('\\', "/");

            let pattern = pattern.replace('{', "[{]").replace('}', "[}]");

            globs.push((
                base,
                GlobBuilder::new(&pattern)
                    .literal_separator(true)
                    .backslash_escape(false)
                    .build()
                    .map_err(|error| format!("invalid member glob \"{member}\": {error}"))?
                    .compile_matcher(),
            ));
        }

        Ok(Self { literals, globs })
    }

    pub(crate) fn is_glob(member: &str) -> bool {
        member.contains(['*', '?', '['])
    }

    pub(crate) fn literals(&self) -> &[PathBuf] {
        &self.literals
    }

    pub(crate) fn matches_literal(&self, path: &Path) -> bool {
        self.literals.iter().any(|literal| literal == path)
    }

    pub(crate) fn matches_glob(&self, path: &Path) -> bool {
        self.globs.iter().any(|(base, glob)| {
            path.strip_prefix(base)
                .is_ok_and(|relative| glob.is_match(relative))
        })
    }

    pub(crate) fn matches(&self, path: &Path) -> bool {
        self.matches_literal(path) || self.matches_glob(path)
    }

    pub(crate) fn remove_literal(&mut self, path: &Path) {
        self.literals.retain(|literal| literal != path);
    }
}
