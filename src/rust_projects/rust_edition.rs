use std::fmt;

/// A Rust edition, as Cargo and Rustfmt name it.
#[derive(Clone, Copy, Debug, Eq, Ord, PartialEq, PartialOrd)]
pub(crate) enum RustEdition {
    Edition2015,
    Edition2018,
    Edition2021,
    Edition2024,
}

impl RustEdition {
    /// Every edition, from the oldest.
    pub(crate) const ALL: [Self; 4] = [
        Self::Edition2015,
        Self::Edition2018,
        Self::Edition2021,
        Self::Edition2024,
    ];

    /// The accepted values, as described in an invalid configuration error.
    pub(crate) const EXPECTED: &str = "\"2015\", \"2018\", \"2021\" or \"2024\"";

    pub(crate) fn parse(value: &str) -> Option<Self> {
        Self::ALL
            .into_iter()
            .find(|edition| edition.as_str() == value)
    }

    pub(crate) fn as_str(self) -> &'static str {
        match self {
            Self::Edition2015 => "2015",
            Self::Edition2018 => "2018",
            Self::Edition2021 => "2021",
            Self::Edition2024 => "2024",
        }
    }
}

impl fmt::Display for RustEdition {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        formatter.write_str(self.as_str())
    }
}
