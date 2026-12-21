use crate::rust_projects::TomlProperty;
use std::error::Error;
use toml_edit::DocumentMut;

/// A `rust-toolchain.toml` or legacy `rust-toolchain` file.
pub(crate) struct ToolchainFile;

impl ToolchainFile {
    pub(crate) const PREFERRED_NAME: &str = "rust-toolchain.toml";
    pub(crate) const LEGACY_NAME: &str = "rust-toolchain";
    pub(crate) const NAMES: [&str; 2] = [Self::LEGACY_NAME, Self::PREFERRED_NAME];

    pub(crate) fn channel(content: &str, legacy: bool) -> Result<Option<String>, Box<dyn Error>> {
        if legacy && Self::is_plain(content) {
            return Ok(Some(content.trim().to_owned()));
        }

        let document: DocumentMut = content.parse()?;

        Ok(TomlProperty::string(&document, &["toolchain", "channel"]).map(str::to_owned))
    }

    /// Changes the toolchain and keeps components, targets and profile.
    pub(crate) fn with_channel(
        content: &str,
        legacy: bool,
        channel: &str,
    ) -> Result<String, Box<dyn Error>> {
        if legacy && Self::is_plain(content) {
            return Ok(content.replacen(content.trim(), channel, 1));
        }

        let mut document: DocumentMut = content.parse()?;

        TomlProperty::set_string(&mut document, &["toolchain"], "channel", channel)?;

        // A custom toolchain path excludes a channel.
        TomlProperty::table(&mut document, &["toolchain"])?.remove("path");

        Ok(document.to_string())
    }

    pub(crate) fn create(channel: &str) -> Result<String, Box<dyn Error>> {
        Self::with_channel("", false, channel)
    }

    fn is_plain(content: &str) -> bool {
        let content = content.trim();

        !content.is_empty() && !content.contains(['[', '=', '\n'])
    }
}
