use crate::{
    configuration::{Authority, RustProperties},
    native_correction::NativeCorrection,
    project_file::RepositoryPath,
    rust_projects::{RustResolution, TomlProperty},
};
use std::{
    collections::{BTreeMap, BTreeSet},
    error::Error,
    path::{Path, PathBuf},
};
use toml_edit::DocumentMut;

/// Aligns the `edition` that Rustfmt configuration files already declare.
pub(crate) struct RustfmtPlanner;

impl RustfmtPlanner {
    pub(crate) fn plan(
        resolution: &RustResolution<'_>,
        files: &BTreeMap<PathBuf, String>,
        administered: &mut BTreeSet<PathBuf>,
    ) -> Result<Vec<NativeCorrection>, Box<dyn Error>> {
        let mut corrections = Vec::new();

        for (path, content) in files {
            let directory = path.parent().unwrap_or(Path::new(""));

            let Some(desired) = resolution.directory_property(directory, RustProperties::edition)
            else {
                continue;
            };

            let mut document: DocumentMut = content.parse().map_err(|error| {
                format!("cannot parse {}: {error}", RepositoryPath::display(path))
            })?;

            if TomlProperty::item(&document, &["edition"]).is_none() {
                continue;
            }

            if desired.authority() == Authority::Team {
                administered.insert(path.clone());
            }

            if TomlProperty::string(&document, &["edition"]) == Some(desired.value().as_str()) {
                continue;
            }

            TomlProperty::set_string(&mut document, &[], "edition", desired.value())?;

            corrections.push(NativeCorrection::new(
                path.clone(),
                Some(content.clone()),
                document.to_string(),
                vec![format!(
                    "edition must be \"{}\" ({desired})",
                    desired.value()
                )],
            ));
        }

        Ok(corrections)
    }
}
