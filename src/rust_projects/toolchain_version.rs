use crate::rust_projects::{RustContext, RustVersion};
use std::path::Path;

/// The Rust release behind a toolchain name.
pub(crate) struct ToolchainVersion;

impl ToolchainVersion {
    /// A version number is read as such; a channel is asked to its compiler,
    /// `None` when it is not installed. Nothing is ever downloaded.
    pub(crate) fn of(context: &RustContext) -> Option<RustVersion> {
        if let Some(version) = context.toolchain().and_then(RustVersion::parse) {
            return Some(version);
        }

        let output = context
            .command(Path::new("rustc"))
            .arg("--version")
            .output()
            .ok()?;

        if !output.status.success() {
            return None;
        }

        let text = String::from_utf8(output.stdout).ok()?;
        let version = text.split_whitespace().nth(1)?;

        RustVersion::parse(version.split('-').next()?)
    }
}
