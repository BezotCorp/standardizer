use crate::rust_projects::{RustContext, RustVersion};
use std::path::Path;

/// The Rust release behind a toolchain name.
pub(crate) struct ToolchainVersion;

impl ToolchainVersion {
    /// Uses the installed compiler, falling back only to an explicitly
    /// specified release. Nothing is ever downloaded.
    pub(crate) fn of(context: &RustContext) -> Option<RustVersion> {
        let installed = context
            .command(Path::new("rustc"))
            .arg("--version")
            .output()
            .ok()
            .filter(|output| output.status.success())
            .and_then(|output| String::from_utf8(output.stdout).ok())
            .and_then(|text| {
                let version = text.split_whitespace().nth(1)?;
                RustVersion::parse(version.split('-').next()?)
            });

        installed.or_else(|| {
            let toolchain = context.toolchain()?;

            // A fully specified release has an unambiguous version even
            // when it is not installed. A partial channel does not.
            if toolchain.split('.').count() == 3 {
                RustVersion::parse(toolchain)
            } else {
                None
            }
        })
    }
}
