/// A minimum supported Rust version, as Cargo reads `rust-version`. It is not a
/// toolchain name: `stable` or `nightly` are not versions.
#[derive(Clone, Copy, Debug, Eq, Ord, PartialEq, PartialOrd)]
pub(crate) struct RustVersion {
    major: u64,
    minor: u64,
    patch: u64,
}

impl RustVersion {
    /// Accepts `major`, `major.minor` and `major.minor.patch`, without leading
    /// zeros, pre-release or build metadata.
    pub(crate) fn parse(value: &str) -> Option<Self> {
        let mut parts = [0; 3];
        let mut components = value.split('.');

        for (part, component) in parts.iter_mut().zip(components.by_ref()) {
            if component.is_empty()
                || (component.len() > 1 && component.starts_with('0'))
                || !component.bytes().all(|byte| byte.is_ascii_digit())
            {
                return None;
            }

            *part = component.parse().ok()?;
        }

        if components.next().is_some() {
            return None;
        }

        let [major, minor, patch] = parts;

        Some(Self {
            major,
            minor,
            patch,
        })
    }

    /// The first release supporting an edition newer than the implicit one.
    pub(crate) fn supporting_edition(edition: &str) -> Option<Self> {
        let minor = match edition {
            "2018" => 31,
            "2021" => 56,
            "2024" => 85,
            _ => return None,
        };

        Some(Self {
            major: 1,
            minor,
            patch: 0,
        })
    }
}
