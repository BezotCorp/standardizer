use std::{
    collections::{BTreeMap, BTreeSet},
    error::Error,
    fs,
    path::{Path, PathBuf},
    process::Command,
};

use crate::{
    goals::{Formatting, NativeVerdicts},
    project_files::ProjectFile,
    routing,
    rust_projects::RustPlan,
    tools::{Biome, Rustfmt},
    transactions::PlannedChange,
    versioning_system::{GitIndexEntry, GitRepository, StagingInstruction, StagingRequest},
};
use standardizer_common::{routes::Routing, tools::Tool};

/// The formatting of the tracked files of a repository, by the tools its
/// routing designates.
pub(crate) struct Conformance<'a> {
    repository: &'a GitRepository,
    plan: &'a RustPlan<'a>,
    routing: Routing,
    /// The tracked files, with the index entry they were discovered with.
    candidates: BTreeMap<&'a Path, GitIndexEntry>,
    batches: BTreeMap<Tool, Vec<&'a Path>>,
}

impl<'a> Conformance<'a> {
    pub(crate) fn new(
        repository: &'a GitRepository,
        plan: &'a RustPlan<'a>,
        files: &'a [ProjectFile],
    ) -> Result<Self, Box<dyn Error>> {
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

        Ok(Self {
            repository,
            plan,
            routing,
            candidates,
            batches,
        })
    }

    /// Runs the formatters in their read-only mode.
    pub(crate) fn check(&self) -> Result<bool, Box<dyn Error>> {
        let root = self.repository.root();
        let biome = if self.batches.contains_key(&Tool::Biome) {
            Biome::require(root)?
        } else {
            None
        };
        let mut rustfmt = Rustfmt::checking(root, self.plan);
        let mut passed = true;

        for (tool, paths) in &self.batches {
            let execute = |command: &mut Command, paths: &[&Path]| {
                let eligible = self.eligible(paths)?;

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
                    Some(biome) => biome.check(paths, execute)?,
                    None => true,
                },
                Tool::Rustfmt => rustfmt.check(paths, execute)?,
            };
        }

        Ok(passed)
    }

    /// Composes all applicable projections before publishing any file. The
    /// `native` corrections are formatted as well, and their staging is settled
    /// according to the outcome.
    pub(crate) fn project(
        &self,
        native: &mut [PlannedChange],
    ) -> Result<(Formatting, Option<Biome>), Box<dyn Error>> {
        let root = self.repository.root();
        let tools = self.routed_tools(native)?;

        let biome = if tools.values().any(|tools| tools.contains(&Tool::Biome)) {
            Biome::require(root)?
        } else {
            None
        };

        let mut rustfmt = Rustfmt::projecting(root, self.plan, native)?;
        let native_numbers = native
            .iter()
            .enumerate()
            .map(|(number, change)| (change.path().to_path_buf(), number))
            .collect::<BTreeMap<_, _>>();

        let mut verdicts = NativeVerdicts::default();
        let mut formatted_files = Vec::new();
        let mut passed = true;

        for (path, tools) in tools {
            let native_number = native_numbers.get(&path).copied();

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
                        let Some(biome) = &biome else {
                            continue;
                        };

                        biome.project(&path, content, projected)?
                    }
                    Tool::Rustfmt => rustfmt.project(&path, content, projected)?,
                };

                let (result, valid) = result.into_parts();

                if let Some(number) = native_number {
                    if tool == Tool::Biome {
                        verdicts.require_validation(number);
                    }

                    if !valid {
                        verdicts.fail(number);
                    }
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
                formatted_files.push((path, original, formatted));
            }
        }

        verdicts.settle(native, passed)?;

        // Publishing a correction that cannot be staged would turn it
        // into an apparent developer modification on the next invocation.
        // Leave ordinary sources untouched until projection succeeds.
        let changes = if passed {
            formatted_files
                .into_iter()
                .map(|(path, before, after)| {
                    let request =
                        StagingRequest::Formatted(self.candidates[path.as_path()].clone());

                    PlannedChange::new(
                        path,
                        Some(before),
                        Some(after),
                        StagingInstruction::new(request).encode(),
                    )
                })
                .collect()
        } else {
            Vec::new()
        };

        Ok((Formatting::new(changes, passed), biome))
    }

    /// The tools applying to each file the formatters may process: the tracked
    /// files, and the native corrections that leave a file.
    fn routed_tools(
        &self,
        native: &[PlannedChange],
    ) -> Result<BTreeMap<PathBuf, BTreeSet<Tool>>, Box<dyn Error>> {
        let mut tools = BTreeMap::<PathBuf, BTreeSet<Tool>>::new();

        for (tool, paths) in &self.batches {
            for path in self.eligible(paths)? {
                tools.entry(path.to_path_buf()).or_default().insert(*tool);
            }
        }

        for change in native {
            if change.after().is_some() {
                tools
                    .entry(change.path().to_path_buf())
                    .or_default()
                    .extend(self.routing.tools(change.path()));
            }
        }

        Ok(tools)
    }

    /// The files among `paths` that still match the index entry they were
    /// discovered with.
    fn eligible<'p>(&self, paths: &[&'p Path]) -> Result<Vec<&'p Path>, Box<dyn Error>> {
        let mut eligible = Vec::new();

        for &path in paths {
            let Some(entry) = self.candidates.get(path) else {
                continue;
            };

            if self.repository.matches_entry(path, entry)? {
                eligible.push(path);
            } else {
                eprintln!("standardizer: skipping changed file {}", path.display());
            }
        }

        Ok(eligible)
    }
}
