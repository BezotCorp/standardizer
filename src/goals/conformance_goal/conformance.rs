use crate::{
    git_repository::GitRepository,
    goals::ConformanceIntent,
    project_file::{GitObjectId, ProjectFile, VersioningStatus},
    routing,
    tools::{Biome, Rustfmt},
};
use standardizer_common::tools::Tool;
use std::{
    collections::BTreeMap,
    error::Error,
    path::{Path, PathBuf},
    process::Command,
};

pub(crate) struct Conformance;

impl Conformance {
    pub(crate) fn execute(
        repository: &GitRepository,
        files: &[ProjectFile],
        intent: ConformanceIntent,
    ) -> Result<BTreeMap<PathBuf, GitObjectId>, Box<dyn Error>> {
        let root = repository.root();
        let routing = routing::load()?;
        let mut batches: BTreeMap<Tool, Vec<&Path>> = BTreeMap::new();

        let mut candidates: BTreeMap<&Path, &ProjectFile> = BTreeMap::new();
        let mut expected: BTreeMap<PathBuf, GitObjectId> = BTreeMap::new();

        for file in files {
            if file.versioning_status() != Some(VersioningStatus::Tracked) {
                continue;
            }

            let Some(entry) = file.git_index_entry() else {
                continue;
            };

            candidates.insert(file.path(), file);
            expected.insert(file.path().to_path_buf(), entry.object_id().clone());

            for tool in routing.tools(file.path()) {
                batches.entry(tool).or_default().push(file.path());
            }
        }

        if batches.contains_key(&Tool::Rustfmt) && !Rustfmt::verify(root)? {
            batches.remove(&Tool::Rustfmt);
        }

        if batches.contains_key(&Tool::Biome) && !Biome::verify(root)? {
            batches.remove(&Tool::Biome);
        }

        let mut passed = true;

        for (tool, paths) in batches {
            let execute = |command: &mut Command, paths: &[&Path]| {
                Self::execute_checked(
                    repository,
                    &candidates,
                    &mut expected,
                    command,
                    paths,
                    intent,
                )
            };

            let result = match tool {
                Tool::Biome => Biome::execute(root, &paths, intent, execute)?,
                Tool::Rustfmt => Rustfmt::execute(root, &paths, intent, execute)?,
            };

            passed &= result;
        }

        if !passed {
            return Err("conformance failed".into());
        }

        Ok(expected)
    }

    fn execute_checked(
        repository: &GitRepository,
        candidates: &BTreeMap<&Path, &ProjectFile>,
        expected: &mut BTreeMap<PathBuf, GitObjectId>,
        command: &mut Command,
        paths: &[&Path],
        intent: ConformanceIntent,
    ) -> Result<bool, Box<dyn Error>> {
        let mut eligible = Vec::new();

        for &path in paths {
            let Some(blob) = expected.get(path) else {
                continue;
            };

            let file = candidates.get(path).ok_or("missing project file")?;

            if repository.matches(file, blob)? {
                eligible.push(path);
            } else {
                expected.remove(path);
                eprintln!("standardizer: skipping changed file {}", path.display());
            }
        }

        if eligible.is_empty() {
            return Ok(true);
        }

        let passed = command
            .args(eligible.iter().map(|path| repository.root().join(path)))
            .status()?
            .success();

        if !passed {
            return Ok(false);
        }

        if intent == ConformanceIntent::FixConformance {
            for path in eligible {
                let file = candidates.get(path).ok_or("missing project file")?;

                match repository.capture(file)? {
                    Some(blob) => {
                        expected.insert(path.to_path_buf(), blob);
                    }
                    None => {
                        expected.remove(path);
                        eprintln!("standardizer: skipping changed file {}", path.display(),);
                    }
                }
            }
        }

        Ok(true)
    }
}
