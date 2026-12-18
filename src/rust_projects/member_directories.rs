use crate::{project_files::RepositoryPath, versioning_system::GitRepository};
use globset::GlobBuilder;
use std::{
    collections::BTreeSet,
    error::Error,
    ffi::OsStr,
    fs,
    path::{Path, PathBuf},
};

/// The directories a member glob may match on disk, manifest or not.
pub(crate) struct MemberDirectories;

impl MemberDirectories {
    pub(crate) fn of(
        repository: &GitRepository,
        workspace: &Path,
        glob: &str,
    ) -> Result<Vec<PathBuf>, Box<dyn Error>> {
        let Some(pattern) = RepositoryPath::join(workspace, glob) else {
            return Ok(Vec::new());
        };

        let pattern = pattern.to_string_lossy().replace('\\', "/");
        let components: Vec<&str> = pattern
            .split('/')
            .filter(|part| !part.is_empty() && *part != ".")
            .collect();

        let literal = components
            .iter()
            .take_while(|part| !part.contains(['*', '?', '[']))
            .count();

        let base = PathBuf::from(components[..literal].join("/"));
        let mut found = BTreeSet::new();
        let mut visited = BTreeSet::new();

        if repository.contains_directory(&base)? {
            Self::walk(
                repository,
                &base,
                &components[literal..],
                &mut found,
                &mut visited,
            )?;
        }

        Ok(found.into_iter().collect())
    }

    fn walk(
        repository: &GitRepository,
        directory: &Path,
        components: &[&str],
        found: &mut BTreeSet<PathBuf>,
        visited: &mut BTreeSet<(PathBuf, usize)>,
    ) -> Result<(), Box<dyn Error>> {
        if !visited.insert((directory.to_path_buf(), components.len())) {
            return Ok(());
        }

        let Some((component, remaining)) = components.split_first() else {
            found.insert(directory.to_path_buf());
            return Ok(());
        };

        let recursive = *component == "**";

        if recursive {
            Self::walk(repository, directory, remaining, found, visited)?;
        }

        let matcher = if recursive {
            None
        } else {
            let pattern = component.replace('{', "[{]").replace('}', "[}]");

            Some(
                GlobBuilder::new(&pattern)
                    .literal_separator(true)
                    .build()?
                    .compile_matcher(),
            )
        };

        for entry in fs::read_dir(repository.root().join(directory))? {
            let entry = entry?;
            let name = entry.file_name();

            if name == OsStr::new(".git") || !entry.file_type()?.is_dir() {
                continue;
            }

            if matcher
                .as_ref()
                .is_some_and(|matcher| !matcher.is_match(Path::new(&name)))
            {
                continue;
            }

            let child = directory.join(name);

            if !repository.contains_directory(&child)? {
                continue;
            }

            Self::walk(
                repository,
                &child,
                if recursive { components } else { remaining },
                found,
                visited,
            )?;
        }

        Ok(())
    }
}
