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

    /// Whether every release matching a numeric `channel` is older than this
    /// version. A channel that is not numeric matches releases of any age.
    pub(crate) fn exceeds_channel(&self, channel: &str) -> bool {
        if Self::parse(channel).is_none() {
            return false;
        }

        let components = channel.split('.').collect::<Vec<_>>();

        let upper_bound = match components.as_slice() {
            [major] => format!("{major}.{}.{}", u64::MAX, u64::MAX),
            [major, minor] => format!("{major}.{minor}.{}", u64::MAX),
            [_, _, _] => channel.to_owned(),
            _ => return false,
        };

        Self::parse(&upper_bound).is_some_and(|version| &version < self)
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
