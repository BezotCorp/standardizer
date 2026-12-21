use crate::{
    project_files::RepositoryPath, rust_projects::MemberPatterns, versioning_system::GitRepository,
};
use globset::GlobBuilder;
use std::{
    collections::BTreeSet,
    error::Error,
    ffi::OsStr,
    fs,
    path::{Component, Path, PathBuf},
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

        // The literal prefix stays a native path: only the components from the
        // first glob on are text, and they come from the member itself.
        let mut base = PathBuf::new();
        let mut components = Vec::new();

        for component in pattern.components() {
            let Component::Normal(name) = component else {
                continue;
            };

            match name.to_str() {
                Some(text) if !components.is_empty() || MemberPatterns::is_glob(text) => {
                    components.push(text);
                }
                _ if components.is_empty() => base.push(name),
                _ => return Err(format!("cannot represent member glob \"{glob}\"").into()),
            }
        }

        let mut found = BTreeSet::new();
        let mut visited = BTreeSet::new();

        if repository.contains_directory(&base)? {
            Self::walk(repository, &base, &components, &mut found, &mut visited)?;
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
