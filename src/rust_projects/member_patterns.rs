use crate::project_file::RepositoryPath;
use globset::{GlobBuilder, GlobMatcher};
use std::{
    error::Error,
    path::{Path, PathBuf},
};

/// The `members` of one workspace, resolved from the repository root.
pub(crate) struct MemberPatterns {
    literals: Vec<PathBuf>,
    globs: Vec<GlobMatcher>,
}

impl MemberPatterns {
    pub(crate) fn new(workspace: &Path, members: &[String]) -> Result<Self, Box<dyn Error>> {
        let mut literals = Vec::new();
        let mut globs = Vec::new();

        for member in members {
            // A member outside the repository cannot match any of its packages.
            let Some(path) = RepositoryPath::join(workspace, member) else {
                continue;
            };

            if Self::is_glob(member) {
                // Cargo reads braces literally.
                let pattern = path
                    .to_string_lossy()
                    .replace('\\', "/")
                    .replace('{', "[{]")
                    .replace('}', "[}]");

                globs.push(
                    GlobBuilder::new(&pattern)
                        .literal_separator(true)
                        .build()
                        .map_err(|error| format!("invalid member glob \"{member}\": {error}"))?
                        .compile_matcher(),
                );
            } else {
                literals.push(path);
            }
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
        self.globs.iter().any(|glob| glob.is_match(path))
    }

    pub(crate) fn matches(&self, path: &Path) -> bool {
        self.matches_literal(path) || self.matches_glob(path)
    }

    pub(crate) fn remove_literal(&mut self, path: &Path) {
        self.literals.retain(|literal| literal != path);
    }
}
