use std::{
    collections::{BTreeMap, BTreeSet},
    error::Error,
    fs,
    path::{Path, PathBuf},
    process::Command,
};

use crate::{
    goals::Formatting,
    project_file::ProjectFile,
    routing,
    rust_projects::RustPlan,
    tools::{Biome, Rustfmt},
    transactions::PlannedChange,
    versioning_system::{GitIndexEntry, GitRepository, StagingRequest},
};
use standardizer_common::tools::Tool;

pub(crate) struct Conformance;

impl Conformance {
    /// Runs the formatters in their read-only mode.
    pub(crate) fn check(
        repository: &GitRepository,
        plan: &RustPlan<'_>,
        files: &[ProjectFile],
    ) -> Result<bool, Box<dyn Error>> {
        let root = repository.root();
        let (batches, candidates) = Self::batches(files)?;
        let biome = if batches.contains_key(&Tool::Biome) {
            Biome::verify(root)?
        } else {
            None
        };
        let mut passed = true;
        for (tool, paths) in batches {
            let execute = |command: &mut Command, paths: &[&Path]| {
                let eligible = Self::eligible(repository, &candidates, paths)?;
                if eligible.is_empty() {
                    return Ok(true);
                }
                Ok(command
                    .args(eligible.iter().map(|path| root.join(path)))
                    .status()?
                    .success())
            };
            passed &= match tool {
                Tool::Biome => match &biome {
                    Some(executable) => Biome::check(root, executable, &paths, execute)?,
                    None => true,
                },
                Tool::Rustfmt => Rustfmt::check(root, plan, &paths, execute)?,
            };
        }
        Ok(passed)
    }

    /// Composes all applicable projections before publishing any file.
    pub(crate) fn project(
        repository: &GitRepository,
        plan: &RustPlan<'_>,
        files: &[ProjectFile],
        native: &mut [PlannedChange],
    ) -> Result<(Formatting, Option<PathBuf>), Box<dyn Error>> {
        let root = repository.root();
        let (batches, candidates) = Self::batches(files)?;
        let routing = routing::load()?;

        let mut tools = BTreeMap::<PathBuf, BTreeSet<Tool>>::new();

        for (tool, paths) in batches {
            for path in Self::eligible(repository, &candidates, &paths)? {
                tools.entry(path.to_path_buf()).or_default().insert(tool);
            }
        }

        let native_entries = native
            .iter()
            .enumerate()
            .map(|(number, change)| (change.path().to_path_buf(), number))
            .collect::<BTreeMap<_, _>>();

        for change in native.iter() {
            if change.after().is_some() {
                tools
                    .entry(change.path().to_path_buf())
                    .or_default()
                    .extend(routing.tools(change.path()));
            }
        }

        let biome = if tools.values().any(|tools| tools.contains(&Tool::Biome)) {
            Biome::verify(root)?
        } else {
            None
        };

        let rustfmt_configurations = native
            .iter()
            .filter(|change| {
                change
                    .path()
                    .file_name()
                    .is_some_and(|name| name == "rustfmt.toml" || name == ".rustfmt.toml")
            })
            .map(|change| {
                (
                    change.path().to_path_buf(),
                    change.after().map(|content| content.to_vec()),
                )
            })
            .collect::<BTreeMap<_, _>>();

        let projected_rustfmt =
            crate::tools::ProjectedConfigurations::prepare(root, &rustfmt_configurations)?;

        let mut rustfmt = BTreeMap::new();
        let mut changes = Vec::new();
        let mut native_validations = BTreeSet::new();
        let mut native_failures = BTreeSet::new();
        let mut passed = true;

        for (path, tools) in tools {
            let native_number = native_entries.get(&path).copied();

            let original = match native_number {
                Some(number) => {
                    let Some(content) = native[number].after() else {
                        continue;
                    };

                    content.to_vec()
                }
                None => fs::read(root.join(&path))?,
            };

            let mut formatted: Option<Vec<u8>> = None;
            let mut projected = native_number
                .is_some_and(|number| native[number].before() != native[number].after());

            for tool in tools {
                let content = formatted.as_deref().unwrap_or(original.as_slice());

                let result = match tool {
                    Tool::Biome => {
                        let Some(executable) = &biome else {
                            continue;
                        };

                        Biome::project(root, executable, &path, content, projected)?
                    }
                    Tool::Rustfmt => Rustfmt::project(
                        root,
                        plan,
                        &path,
                        content,
                        projected,
                        &mut rustfmt,
                        &rustfmt_configurations,
                        &projected_rustfmt,
                    )?,
                };

                let (result, valid) = result.into_parts();

                if tool == Tool::Biome
                    && let Some(number) = native_number
                {
                    native_validations.insert(number);
                }

                if !valid && let Some(number) = native_number {
                    native_failures.insert(number);
                }

                passed &= valid;

                if let Some(result) = result
                    && result.as_slice() != content
                {
                    formatted = Some(result);
                    projected = true;
                }
            }

            let Some(formatted) = formatted else {
                continue;
            };

            if formatted == original {
                continue;
            }

            if let Some(number) = native_number {
                native[number].replace_after(formatted);
            } else {
                let entry = candidates[path.as_path()].clone();

                changes.push((path, original, formatted, entry));
            }
        }

        for (number, change) in native.iter_mut().enumerate() {
            let (request, _) = StagingRequest::decode_with_validation(change.versioning())?;

            let requires_validation = native_validations.contains(&number);
            let valid = !native_failures.contains(&number);
            let eligible = valid && (passed || request.is_administered());

            if !eligible && (requires_validation || !valid) {
                let versioning = if requires_validation {
                    StagingRequest::require_validation(change.versioning())
                } else {
                    change.versioning().to_vec()
                };

                change.replace_versioning(StagingRequest::without_staging(&versioning));
            } else if requires_validation {
                change.replace_versioning(StagingRequest::require_validation(change.versioning()));
            }
        }

        // Publishing a correction that cannot be staged would turn it
        // into an apparent developer modification on the next invocation.
        // Leave ordinary sources untouched until projection succeeds.
        let changes = if passed {
            changes
                .into_iter()
                .map(|(path, before, after, entry)| {
                    let request = StagingRequest::formatted(entry, true);
                    let versioning = StagingRequest::require_validation(&request.encode());

                    PlannedChange::new(path, Some(before), Some(after), versioning)
                })
                .collect()
        } else {
            Vec::new()
        };

        Ok((Formatting::new(changes, passed), biome))
    }

    fn batches<'a>(
        files: &'a [ProjectFile],
    ) -> Result<
        (
            BTreeMap<Tool, Vec<&'a Path>>,
            BTreeMap<&'a Path, GitIndexEntry>,
        ),
        Box<dyn Error>,
    > {
        let routing = routing::load()?;
        let mut batches: BTreeMap<Tool, Vec<&Path>> = BTreeMap::new();
        let mut candidates = BTreeMap::new();
        for file in files {
            if !file.is_tracked() {
                continue;
            }
            let Some(entry) = file.git_index_entry() else {
                continue;
            };
            candidates.insert(file.path(), entry.clone());
            for tool in routing.tools(file.path()) {
                batches.entry(tool).or_default().push(file.path());
            }
        }
        Ok((batches, candidates))
    }

    fn eligible<'a>(
        repository: &GitRepository,
        candidates: &BTreeMap<&Path, GitIndexEntry>,
        paths: &[&'a Path],
    ) -> Result<Vec<&'a Path>, Box<dyn Error>> {
        let mut eligible = Vec::new();
        for &path in paths {
            let Some(entry) = candidates.get(path) else {
                continue;
            };
            if repository.matches_entry(path, entry)? {
                eligible.push(path);
            } else {
                eprintln!("standardizer: skipping changed file {}", path.display());
            }
        }
        Ok(eligible)
    }
}
