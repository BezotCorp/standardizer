use semver::Version;
use std::{cmp::Ordering, fmt};

/// A Rust release number, as Cargo reads `rust-version`. It is not a toolchain
/// name: `stable` or `nightly` are not versions.
#[derive(Clone, Debug)]
pub(crate) struct RustVersion {
    version: Version,
    /// How many components were written, so that it is written back the same.
    components: usize,
}

impl RustVersion {
    /// Accepts `major`, `major.minor` and `major.minor.patch`, without leading
    /// zeros, pre-release or build metadata. Missing components are zero.
    pub(crate) fn parse(value: &str) -> Option<Self> {
        let components = value.matches('.').count() + 1;
        let missing = 3usize.checked_sub(components)?;
        let completed = format!("{value}{}", ".0".repeat(missing));
        let version = Version::parse(&completed).ok()?;

        (version.pre.is_empty() && version.build.is_empty()).then_some(Self {
            version,
            components,
        })
    }

    /// The release a toolchain name designates, when it is a release number
    /// such as `1.85` or `1.85.0` rather than a channel such as `stable`.
    pub(crate) fn of_toolchain(toolchain: &str) -> Option<Self> {
        toolchain
            .contains('.')
            .then(|| Self::parse(toolchain))
            .flatten()
    }

    pub(crate) fn new(major: u64, minor: u64) -> Self {
        Self {
            version: Version::new(major, minor, 0),
            components: 2,
        }
    }

    /// Whether every release matching a numeric `toolchain` is older than this
    /// version. A channel that is not numeric matches releases of any age.
    pub(crate) fn exceeds_toolchain(&self, toolchain: &str) -> bool {
        let Some(release) = Self::of_toolchain(toolchain) else {
            return false;
        };

        // `1.85` stands for every `1.85.x`.
        if release.components == 2 {
            return (release.version.major, release.version.minor)
                < (self.version.major, self.version.minor);
        }

        release.version < self.version
    }
}

impl fmt::Display for RustVersion {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        let Version {
            major,
            minor,
            patch,
            ..
        } = self.version;

        match self.components {
            1 => write!(formatter, "{major}"),
            2 => write!(formatter, "{major}.{minor}"),
            _ => write!(formatter, "{major}.{minor}.{patch}"),
        }
    }
}

/// `1.85` and `1.85.0` are the same release.
impl PartialEq for RustVersion {
    fn eq(&self, other: &Self) -> bool {
        self.version == other.version
    }
}

impl Eq for RustVersion {}

impl PartialOrd for RustVersion {
    fn partial_cmp(&self, other: &Self) -> Option<Ordering> {
        Some(self.cmp(other))
    }
}

impl Ord for RustVersion {
    fn cmp(&self, other: &Self) -> Ordering {
        self.version.cmp(&other.version)
    }
}
