use std::{error::Error, ffi::OsString};

use crate::{
    configuration::{RepositoryConfiguration, StandardizerDirectory},
    goals::{Conformance, ConformanceIntent, NativeConformance, Projection, Recovery},
    rust_projects::RustPlan,
    tools::Biome,
    transactions::{Transaction, TransactionStore},
    versioning_system::{GitRepository, GitTransactionHost},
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
            ConformanceIntent::Check => pipeline.check()?,
            ConformanceIntent::Fix => pipeline.fix()?,
            ConformanceIntent::Resume => pipeline.resume()?,
        };
        if !conforming {
            return Err("conformance failed".into());
        }
        Ok(())
    }

    /// Reports what `fix` would change, modifying nothing: neither files, nor
    /// the index, nor transaction data, nor tool installations.
    fn check(&self) -> Result<bool, Box<dyn Error>> {
        let configuration = RepositoryConfiguration::load(self.repository.root())?;
        let plan = RustPlan::new(self.repository, &configuration)?;
        let files = self.repository.candidates()?;
        let native = NativeConformance::new(self.repository, &plan, &files).report();
        let formatted = Conformance::new(self.repository, &plan, &files)?.check()?;
        Ok(native && formatted)
    }

    /// Recovers what an interrupted run left, then corrects the repository.
    fn fix(&self) -> Result<bool, Box<dyn Error>> {
        eprintln!("standardizer: do not modify the repository while `fix` is running");
        let _lock = self.repository.fix_lock()?;

        if !Recovery::new(self.repository).prepare()? {
            eprintln!("standardizer: evaluating recovered files again");
        }

        self.correct(ConformanceIntent::Fix)
    }

    /// Recovers what an interrupted run left, the same way as `fix`, and
    /// projects again when the persisted recovery cannot settle the correction.
    fn resume(&self) -> Result<bool, Box<dyn Error>> {
        eprintln!("standardizer: do not modify the repository while `resume` is running");
        let _lock = self.repository.fix_lock()?;

        if Recovery::new(self.repository).prepare()? {
            let store = StandardizerDirectory::transaction_store(self.repository.root());

            if store.deletions_required()? {
                let configuration = RepositoryConfiguration::load(self.repository.root())?;
                self.finish_deletions(&store, &configuration)?;
            }

            return Ok(true);
        }

        eprintln!("standardizer: evaluating recovered files again");

        self.correct(ConformanceIntent::Resume)
    }

    /// Runs a fresh correction while the caller holds the correction lock.
    fn correct(&self, intent: ConformanceIntent) -> Result<bool, Box<dyn Error>> {
        let store = StandardizerDirectory::transaction_store(self.repository.root());
        let mut attempt = 1;

        loop {
            if let Some(passed) = self.attempt(&store, intent)? {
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
    fn attempt(
        &self,
        store: &TransactionStore,
        intent: ConformanceIntent,
    ) -> Result<Option<bool>, Box<dyn Error>> {
        let root = self.repository.root();
        let configuration = RepositoryConfiguration::load(root)?;
        let plan = RustPlan::new(self.repository, &configuration)?;
        let transaction = Transaction::begin(store.clone())?;
        let projection = match self.project(&plan, intent) {
            Ok(projection) => projection,
            Err(error) => {
                store.require_reprojection()?;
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

        // A failed projection leaves work that was not persisted. A complete
        // projection needs only its persisted entries and eventual deletions.
        if !passed {
            store.require_reprojection()?;
        }

        store.require_deletions()?;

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

        self.finish_deletions(store, &configuration)?;

        if passed {
            store.finish_reprojection()?;
        }

        Ok(Some(passed))
    }

    fn finish_deletions(
        &self,
        store: &TransactionStore,
        configuration: &RepositoryConfiguration,
    ) -> Result<(), Box<dyn Error>> {
        self.repository.stage_deletions(
            configuration
                .automatic_deletions()
                .map(|policy| *policy.value())
                .unwrap_or_default(),
        )?;

        Ok(store.finish_deletions()?)
    }

    /// Projects repository changes before publishing them.
    fn project(
        &self,
        plan: &RustPlan<'_>,
        intent: ConformanceIntent,
    ) -> Result<Projection, Box<dyn Error>> {
        let files = self.repository.candidates()?;
        let native = NativeConformance::new(self.repository, plan, &files);
        let mut changes = native.project()?;

        changes.extend(native.ignore_rules()?);

        Conformance::new(self.repository, plan, &files)?
            .project(changes, intent == ConformanceIntent::Fix)
    }
}
