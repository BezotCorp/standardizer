use std::{
    collections::{BTreeMap, BTreeSet},
    error::Error,
    fs,
    io::ErrorKind,
    path::Path,
};

use crate::{
    configuration::StandardizerDirectory,
    native_correction::NativeCorrection,
    project_files::{ProjectFile, RepositoryPath},
    rust_projects::RustPlan,
    transactions::PlannedChange,
    versioning_system::{GitRepository, StagingInstruction, StagingRequest},
};

/// The native configuration of a repository: reported, or turned into the
/// changes of a transaction. `files` are the tracked files matching the index.
pub(crate) struct NativeConformance<'a> {
    repository: &'a GitRepository,
    plan: &'a RustPlan<'a>,
    files: &'a [ProjectFile],
}

impl<'a> NativeConformance<'a> {
    pub(crate) fn new(
        repository: &'a GitRepository,
        plan: &'a RustPlan<'a>,
        files: &'a [ProjectFile],
    ) -> Self {
        Self {
            repository,
            plan,
            files,
        }
    }

    /// Whether every native file conforms.
    pub(crate) fn report(&self) -> bool {
        for correction in self.plan.corrections() {
            Self::explain(correction);
        }

        self.plan.corrections().is_empty()
    }

    /// The corrections, followed by the administered files that already conform
    /// but differ from the index.
    pub(crate) fn project(&self) -> Result<Vec<PlannedChange>, Box<dyn Error>> {
        let versioned: BTreeMap<&Path, &ProjectFile> =
            self.files.iter().map(|file| (file.path(), file)).collect();
        let mut pending: BTreeSet<&Path> = self
            .plan
            .administered()
            .iter()
            .map(|path| path.as_path())
            .collect();
        let mut changes = Vec::new();

        for correction in self.plan.corrections() {
            Self::explain(correction);

            let path = correction.path();
            let request = if pending.remove(path) {
                StagingRequest::Administered(self.repository.index_entry(path)?)
            } else {
                StagingRequest::native(versioned.get(path).and_then(|file| file.git_index_entry()))
            };

            if request.is_never() {
                eprintln!(
                    "standardizer: {} will be left unstaged",
                    RepositoryPath::display(path)
                );
            }

            changes.push(PlannedChange::new(
                path.to_path_buf(),
                correction
                    .original()
                    .map(|content| content.as_bytes().to_vec()),
                Some(correction.corrected().as_bytes().to_vec()),
                StagingInstruction::new(request).encode(),
            ));
        }

        for path in pending {
            if versioned.contains_key(path) || !self.repository.contains_file(path)? {
                continue;
            }

            let content = fs::read(self.repository.root().join(path))?;

            changes.push(self.administered_change(path, Some(content.clone()), Some(content))?);
        }

        Ok(changes)
    }

    /// The versioned `.gitignore` protecting `.standardizer` in every clone,
    /// staged as a whole like an administered file.
    pub(crate) fn ignore_rules(&self) -> Result<Option<PlannedChange>, Box<dyn Error>> {
        let path = Path::new(".gitignore");

        if !StandardizerDirectory::new(self.repository).in_use()? {
            return Ok(None);
        }

        let before = match fs::symlink_metadata(self.repository.root().join(path)) {
            Ok(metadata) if metadata.is_file() => {
                Some(fs::read(self.repository.root().join(path))?)
            }
            Ok(_) => {
                eprintln!("standardizer: .gitignore is not a regular file and was left as is");

                return Ok(None);
            }
            Err(error) if error.kind() == ErrorKind::NotFound => None,
            Err(error) => return Err(error.into()),
        };

        let after = StandardizerDirectory::with_rules(before.as_deref().unwrap_or_default());

        if after.is_some() {
            eprintln!("standardizer: .gitignore: .standardizer must be ignored except team.json");
        } else if self.files.iter().any(|file| file.path() == path) {
            return Ok(None);
        }

        Ok(Some(self.administered_change(
            path,
            before.clone(),
            after.or(before),
        )?))
    }

    /// A change of a file staged as a whole, personal modifications included.
    fn administered_change(
        &self,
        path: &Path,
        before: Option<Vec<u8>>,
        after: Option<Vec<u8>>,
    ) -> Result<PlannedChange, Box<dyn Error>> {
        let request = StagingRequest::Administered(self.repository.index_entry(path)?);

        Ok(PlannedChange::new(
            path.to_path_buf(),
            before,
            after,
            StagingInstruction::new(request).encode(),
        ))
    }

    fn explain(correction: &NativeCorrection) {
        let path = RepositoryPath::display(correction.path());

        if correction.original().is_none() {
            eprintln!("standardizer: {path} is missing");
        }

        for reason in correction.reasons() {
            eprintln!("standardizer: {path}: {reason}");
        }
    }
}
