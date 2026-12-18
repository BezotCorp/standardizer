use std::{error::Error, ffi::OsString};

use crate::{
    configuration::{RepositoryConfiguration, StandardizerDirectory},
    goals::{Conformance, ConformanceIntent, NativeConformance, Recovery},
    rust_projects::RustPlan,
    tools::Biome,
    transactions::{Transaction, TransactionStore},
    versioning_system::{GitRepository, GitTransactionHost, StagingRequest},
};

pub(crate) struct ConformancePipeline;

impl ConformancePipeline {
    /// A file changed under our feet is evaluated again, within this limit.
    const ATTEMPTS: usize = 3;

    pub(crate) fn run(arguments: impl Iterator<Item = OsString>) -> Result<(), Box<dyn Error>> {
        let intent = ConformanceIntent::from_arguments(arguments)?;
        let repository = GitRepository::discover()?;
        let conforming = match intent {
            ConformanceIntent::CheckConformance => Self::check(&repository)?,
            ConformanceIntent::FixConformance => Self::fix(&repository)?,
        };
        if !conforming {
            return Err("conformance failed".into());
        }
        Ok(())
    }

    fn check(repository: &GitRepository) -> Result<bool, Box<dyn Error>> {
        let configuration = RepositoryConfiguration::load(repository.root())?;
        let plan = RustPlan::new(repository, &configuration)?;
        let files = repository.candidates()?;
        let native = NativeConformance::report(plan.corrections());
        let formatted = Conformance::check(repository, &plan, &files)?;
        Ok(native && formatted)
    }

    fn fix(repository: &GitRepository) -> Result<bool, Box<dyn Error>> {
        eprintln!("standardizer: do not modify the repository while `fix` is running");
        let _lock = repository.fix_lock()?;

        if !Recovery::recover(repository)? {
            eprintln!("standardizer: evaluating recovered files again");
        }

        Self::correct(repository)
    }

    /// Runs a fresh correction while the caller holds the correction lock.
    pub(crate) fn correct(repository: &GitRepository) -> Result<bool, Box<dyn Error>> {
        let store = TransactionStore::new(repository.root());
        let mut attempt = 1;

        loop {
            let configuration = RepositoryConfiguration::load(repository.root())?;
            let plan = RustPlan::new(repository, &configuration)?;

            StandardizerDirectory::ensure_excluded(repository)?;

            let transaction = Transaction::begin(repository.root())?;
            // Projects repository changes before publishing them.
            let prepared = (|| {
                StandardizerDirectory::untrack_local_files(repository)?;
                let files = repository.candidates()?;
                let mut native = NativeConformance::project(repository, &files, &plan)?;
                native.extend(NativeConformance::ignore_rules(repository, &files)?);
                let (formatted, biome) =
                    Conformance::project(repository, &plan, &files, &mut native)?;
                Ok::<_, Box<dyn Error>>((native, formatted, biome))
            })();
            let (mut changes, formatted, biome) = match prepared {
                Ok(prepared) => prepared,
                Err(error) => {
                    transaction.discard()?;

                    return Err(error);
                }
            };
            changes.retain(|change| StagingRequest::staging_allowed(change.versioning()));
            let natives = changes.len();
            let (formatted, mut passed) = formatted.into_parts();
            changes.extend(formatted);

            // The correction remains pending until file publication,
            // versioning and automatic deletions have all completed.
            store.require_reprojection()?;

            let host = GitTransactionHost::new(repository, |root, files| {
                Biome::validate_with(root, files, biome.as_deref())
            });
            let paths: Vec<_> = changes
                .iter()
                .map(|change| change.path().to_path_buf())
                .collect();

            let publications = transaction.commit(&host, changes)?;
            let mut diverged = false;

            for (number, (path, publication)) in paths.iter().zip(&publications).enumerate() {
                // Corrections are announced, formatted sources are not.
                if number < natives || !publication.is_published() {
                    publication.report(path, "was modified concurrently; evaluating it again");
                }
                diverged |= publication.is_diverged();
                passed &= !publication.is_failed();
            }
            passed &= !host.rejected();
            diverged |= host.diverged();

            if diverged {
                eprintln!(
                    "standardizer: concurrent changes detected; evaluating current repository state"
                );
                if attempt == Self::ATTEMPTS {
                    return Err("files kept changing while being corrected".into());
                }
                attempt += 1;
                continue;
            }
            repository.stage_deletions(configuration.automatic_deletions())?;

            if passed {
                store.finish_reprojection()?;
            }

            return Ok(passed);
        }
    }
}
