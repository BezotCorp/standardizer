use semver::Version;

/// A minimum supported Rust version, as Cargo reads `rust-version`. It is not a
/// toolchain name: `stable` or `nightly` are not versions.
#[derive(Clone, Debug, Eq, Ord, PartialEq, PartialOrd)]
pub(crate) struct RustVersion(Version);

impl RustVersion {
    /// Accepts `major`, `major.minor` and `major.minor.patch`, without leading
    /// zeros, pre-release or build metadata. Missing components are zero.
    pub(crate) fn parse(value: &str) -> Option<Self> {
        let missing = 2usize.checked_sub(value.matches('.').count())?;
        let completed = format!("{value}{}", ".0".repeat(missing));
        let version = Version::parse(&completed).ok()?;

        (version.pre.is_empty() && version.build.is_empty()).then_some(Self(version))
    }

    /// The first release supporting an edition newer than the implicit one.
    pub(crate) fn supporting_edition(edition: &str) -> Option<Self> {
        let minor = match edition {
            "2018" => 31,
            "2021" => 56,
            "2024" => 85,
            _ => return None,
        };

        Some(Self(Version::new(1, minor, 0)))
    }
}
