use crate::{
    configuration::{RepositoryConfiguration, RustProperties},
    native_correction::NativeCorrection,
    rust_projects::{
        CargoTopology, EffectiveConventions, ManifestPlanner, RustContext, RustLayout,
        RustResolution, ToolchainPlanner,
    },
    tools::RustfmtPlanner,
    versioning_system::GitRepository,
};
use std::{
    collections::BTreeSet,
    error::Error,
    path::{Path, PathBuf},
};

/// Everything known about the Rust conventions of a repository before any file
/// is modified.
pub(crate) struct RustPlan<'a> {
    configuration: &'a RepositoryConfiguration,
    topology: CargoTopology,
    corrections: Vec<NativeCorrection>,
    administered: BTreeSet<PathBuf>,
}

impl<'a> RustPlan<'a> {
    pub(crate) fn new(
        repository: &GitRepository,
        configuration: &'a RepositoryConfiguration,
    ) -> Result<Self, Box<dyn Error>> {
        let (manifests, toolchain_files, rustfmt_files) =
            RustLayout::discover(repository, configuration)?.into_parts();
        let mut topology = CargoTopology::build(repository, configuration, manifests)?;
        let mut corrections = Vec::new();
        let mut administered = BTreeSet::new();

        if configuration.declares_rust() {
            ManifestPlanner::plan(configuration, &mut topology)?;
            EffectiveConventions::validate(repository.root(), configuration, &topology)?;

            for (directory, manifest) in topology.manifests() {
                if manifest.administered() {
                    administered.insert(directory.join("Cargo.toml"));
                }

                let Some(document) = manifest.document() else {
                    continue;
                };

                if !manifest.reasons().is_empty() {
                    corrections.push(NativeCorrection::new(
                        directory.join("Cargo.toml"),
                        manifest.original().map(str::to_owned),
                        document.to_string(),
                        manifest.reasons().to_vec(),
                    ));
                }
            }

            let resolution = RustResolution::new(configuration, &topology);

            corrections.extend(ToolchainPlanner::plan(
                &resolution,
                &topology,
                &toolchain_files,
                &mut administered,
            )?);
            corrections.extend(RustfmtPlanner::plan(
                &resolution,
                &rustfmt_files,
                &mut administered,
            )?);
        }

        Ok(Self {
            administered,
            configuration,
            topology,
            corrections,
        })
    }

    /// Native files whose content a team convention governs, conforming or not.
    pub(crate) fn administered(&self) -> &BTreeSet<PathBuf> {
        &self.administered
    }

    pub(crate) fn corrections(&self) -> &[NativeCorrection] {
        &self.corrections
    }

    /// The context of a Rust source file, given relative to the repository root.
    pub(crate) fn context(&self, root: &Path, file: &Path) -> RustContext {
        let resolution = RustResolution::new(self.configuration, &self.topology);
        let parent = file.parent().unwrap_or(Path::new(""));
        let directory = resolution.governing(parent);
        let package = self.topology.packages().contains_key(directory);
        let toolchain = resolution
            .property(directory, RustProperties::toolchain)
            .map(|toolchain| toolchain.value().clone());
        // A file outside any package only receives an administered edition:
        // otherwise Rustfmt keeps its own configuration.
        let edition = resolution
            .property(directory, RustProperties::edition)
            .map(|edition| edition.value().clone())
            .or_else(|| {
                package
                    .then(|| resolution.native_edition(directory))
                    .flatten()
                    .map(str::to_owned)
            });

        RustContext::new(root.join(parent), toolchain, edition)
    }
}
