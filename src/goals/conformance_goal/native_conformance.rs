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
    project_file::{ProjectFile, RepositoryPath},
    rust_projects::RustPlan,
    transactions::PlannedChange,
    versioning_system::{GitRepository, StagingRequest},
};

/// Reports native configuration corrections, or turns them into the changes of
/// a transaction.
pub(crate) struct NativeConformance;

impl NativeConformance {
    pub(crate) fn report(corrections: &[NativeCorrection]) -> bool {
        for correction in corrections {
            Self::explain(correction);
        }
        corrections.is_empty()
    }

    /// The corrections, followed by the administered files that already conform
    /// but differ from the index. `files` are those matching the index.
    pub(crate) fn project(
        repository: &GitRepository,
        files: &[ProjectFile],
        plan: &RustPlan<'_>,
    ) -> Result<Vec<PlannedChange>, Box<dyn Error>> {
        let versioned: BTreeMap<&Path, &ProjectFile> =
            files.iter().map(|file| (file.path(), file)).collect();
        let mut pending: BTreeSet<&Path> = plan
            .administered()
            .iter()
            .map(|path| path.as_path())
            .collect();
        let mut changes = Vec::new();
        for correction in plan.corrections() {
            Self::explain(correction);
            let path = correction.path();
            let request = if pending.remove(path) {
                StagingRequest::Administered(repository.index_entry(path)?)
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
                request.encode(),
            ));
        }
        for path in pending {
            if versioned.contains_key(path) || !repository.contains_file(path)? {
                continue;
            }
            let content = fs::read(repository.root().join(path))?;
            changes.push(PlannedChange::new(
                path.to_path_buf(),
                Some(content.clone()),
                Some(content),
                StagingRequest::Administered(repository.index_entry(path)?).encode(),
            ));
        }
        Ok(changes)
    }

    /// The versioned `.gitignore` protecting `.standardizer` in every clone,
    /// staged as a whole like an administered file.
    pub(crate) fn ignore_rules(
        repository: &GitRepository,
        files: &[ProjectFile],
    ) -> Result<Option<PlannedChange>, Box<dyn Error>> {
        let path = Path::new(".gitignore");
        if !StandardizerDirectory::in_use(repository.root())? {
            return Ok(None);
        }
        let before = match fs::symlink_metadata(repository.root().join(path)) {
            Ok(metadata) if metadata.is_file() => Some(fs::read(repository.root().join(path))?),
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
        } else if files.iter().any(|file| file.path() == path) {
            return Ok(None);
        }
        Ok(Some(PlannedChange::new(
            path.to_path_buf(),
            before.clone(),
            after.or(before),
            StagingRequest::Administered(repository.index_entry(path)?).encode(),
        )))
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
