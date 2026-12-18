use std::{error::Error, ffi::OsString};

use crate::{
    configuration::{RepositoryConfiguration, StandardizerDirectory},
    goals::{Conformance, ConformanceIntent, NativeConformance, Projection, Recovery},
    rust_projects::RustPlan,
    tools::Biome,
    transactions::{PlannedChange, Transaction, TransactionStore},
    versioning_system::{GitRepository, GitTransactionHost, StagingInstruction},
};

/// The conformance of one repository: checking it, fixing it, resuming a fix.
pub(crate) struct ConformancePipeline<'a> {
    repository: &'a GitRepository,
}

impl<'a> ConformancePipeline<'a> {
    /// A file changed under our feet is evaluated again, within this limit.
    const ATTEMPTS: usize = 3;

    pub(crate) fn new(repository: &'a GitRepository) -> Self {
        Self { repository }
    }

    pub(crate) fn run(arguments: impl Iterator<Item = OsString>) -> Result<(), Box<dyn Error>> {
        let intent = ConformanceIntent::from_arguments(arguments)?;
        let repository = GitRepository::discover()?;
        let pipeline = ConformancePipeline::new(&repository);
        let conforming = match intent {
            ConformanceIntent::CheckConformance => pipeline.check()?,
            ConformanceIntent::FixConformance => pipeline.fix()?,
        };
        if !conforming {
            return Err("conformance failed".into());
        }
        Ok(())
    }

    fn check(&self) -> Result<bool, Box<dyn Error>> {
        let configuration = RepositoryConfiguration::load(self.repository.root())?;
        let plan = RustPlan::new(self.repository, &configuration)?;
        let files = self.repository.candidates()?;
        let native = NativeConformance::new(self.repository, &plan, &files).report();
        let formatted = Conformance::new(self.repository, &plan, &files)?.check()?;
        Ok(native && formatted)
    }

    fn fix(&self) -> Result<bool, Box<dyn Error>> {
        eprintln!("standardizer: do not modify the repository while `fix` is running");
        let _lock = self.repository.fix_lock()?;

        if !Recovery::new(self.repository).recover()? {
            eprintln!("standardizer: evaluating recovered files again");
        }

        self.correct()
    }

    /// Runs a fresh correction while the caller holds the correction lock.
    pub(crate) fn correct(&self) -> Result<bool, Box<dyn Error>> {
        let store = TransactionStore::new(self.repository.root());
        let mut attempt = 1;

        loop {
            if let Some(passed) = self.attempt(&store)? {
                return Ok(passed);
            }

            eprintln!(
                "standardizer: concurrent changes detected; evaluating current repository state"
            );

            if attempt == Self::ATTEMPTS {
                return Err("files kept changing while being corrected".into());
            }

            attempt += 1;
        }
    }

    /// Projects, publishes and versions the corrections once. `None` when
    /// concurrent changes require a fresh projection.
    fn attempt(&self, store: &TransactionStore) -> Result<Option<bool>, Box<dyn Error>> {
        let root = self.repository.root();
        let configuration = RepositoryConfiguration::load(root)?;
        let plan = RustPlan::new(self.repository, &configuration)?;

        StandardizerDirectory::new(self.repository).ensure_excluded()?;

        let transaction = Transaction::begin(root)?;
        let projection = match self.project(&plan) {
            Ok(projection) => projection,
            Err(error) => {
                transaction.discard()?;

                return Err(error);
            }
        };
        let Projection {
            changes,
            natives,
            mut passed,
            biome,
        } = projection;

        // The correction remains pending until file publication,
        // versioning and automatic deletions have all completed.
        store.require_reprojection()?;

        let host = GitTransactionHost::new(self.repository, |root, files| {
            Biome::validate(root, files, biome.as_ref())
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
            return Ok(None);
        }

        self.repository
            .stage_deletions(configuration.automatic_deletions())?;

        if passed {
            store.finish_reprojection()?;
        }

        Ok(Some(passed))
    }

    /// Projects repository changes before publishing them.
    fn project(&self, plan: &RustPlan<'_>) -> Result<Projection, Box<dyn Error>> {
        StandardizerDirectory::new(self.repository).untrack_local_files()?;

        let files = self.repository.candidates()?;
        let native = NativeConformance::new(self.repository, plan, &files);
        let mut changes = native.project()?;

        changes.extend(native.ignore_rules()?);

        let (formatted, biome) =
            Conformance::new(self.repository, plan, &files)?.project(&mut changes)?;

        // A correction that cannot be staged is not published.
        let mut publishable = Vec::with_capacity(changes.len());

        for change in changes {
            if StagingInstruction::decode(change.versioning())?.staging_allowed() {
                publishable.push(change);
            }
        }

        let natives = publishable.len();
        let (formatted, passed) = formatted.into_parts();

        publishable.extend(formatted);

        Ok(Projection {
            changes: publishable,
            natives,
            passed,
            biome,
        })
    }
}
