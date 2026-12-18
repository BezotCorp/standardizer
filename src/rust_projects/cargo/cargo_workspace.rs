use crate::{configuration::Resolved, rust_projects::MemberPatterns};
use std::path::{Path, PathBuf};

pub(crate) struct CargoWorkspace {
    patterns: MemberPatterns,
    excluded: Vec<PathBuf>,
    declared_members: Option<Resolved<Vec<String>>>,
}

impl CargoWorkspace {
    pub(crate) fn new(
        patterns: MemberPatterns,
        excluded: Vec<PathBuf>,
        declared_members: Option<Resolved<Vec<String>>>,
    ) -> Self {
        Self {
            patterns,
            excluded,
            declared_members,
        }
    }

    pub(crate) fn declared_members(&self) -> Option<&Resolved<Vec<String>>> {
        self.declared_members.as_ref()
    }

    /// Cargo exclusions are literal path prefixes and do not override literal members.
    pub(crate) fn excludes(&self, package: &Path) -> bool {
        self.excluded
            .iter()
            .any(|excluded| package.starts_with(excluded))
            && !self
                .patterns
                .literals()
                .iter()
                .any(|literal| package.starts_with(literal))
    }

    pub(crate) fn contains(&self, package: &Path) -> bool {
        self.patterns.matches(package) && !self.excludes(package)
    }

    pub(crate) fn patterns(&self) -> &MemberPatterns {
        &self.patterns
    }

    pub(crate) fn remove_literal(&mut self, package: &Path) {
        self.patterns.remove_literal(package);
    }

    pub(crate) fn declare_members(&mut self, members: Resolved<Vec<String>>) {
        self.declared_members = Some(members);
    }

    pub(crate) fn exclude(&mut self, package: PathBuf) {
        self.excluded.push(package);
    }
}
