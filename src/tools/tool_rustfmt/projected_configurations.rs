use std::{
    collections::BTreeMap,
    error::Error,
    fs,
    path::{Path, PathBuf},
};

use crate::configuration::StandardizerDirectory;

/// Owns the temporary configurations used during a formatting projection.
pub(crate) struct ProjectedConfigurations {
    directory: Option<PathBuf>,
    files: BTreeMap<PathBuf, PathBuf>,
}

impl ProjectedConfigurations {
    /// No configuration is projected: every path resolves to itself.
    pub(crate) fn none() -> Self {
        Self {
            directory: None,
            files: BTreeMap::new(),
        }
    }

    pub(crate) fn prepare(
        root: &Path,
        configurations: &BTreeMap<PathBuf, Option<Vec<u8>>>,
    ) -> Result<Self, Box<dyn Error>> {
        let directory = root.join(StandardizerDirectory::PROJECTION_PATH);

        let mut projection = Self::none();

        match fs::symlink_metadata(&directory) {
            Ok(metadata) if metadata.file_type().is_dir() => {
                Self::clean(&directory)?;
            }
            Ok(_) => return Err("invalid Rustfmt projection directory".into()),
            Err(error) if error.kind() == std::io::ErrorKind::NotFound => {}
            Err(error) => return Err(error.into()),
        }

        if configurations.values().all(Option::is_none) {
            return Ok(projection);
        }

        fs::create_dir(&directory)?;
        projection.directory = Some(directory.clone());

        for (number, (path, content)) in configurations.iter().enumerate() {
            let Some(content) = content else {
                continue;
            };

            let directory = directory.join(number.to_string());
            fs::create_dir(&directory)?;

            let destination = directory.join("rustfmt.toml");

            let mut document = std::str::from_utf8(content)?.parse::<toml_edit::DocumentMut>()?;

            // Preserve the original base directory of relative exclusions.
            if let Some(ignore) = document.get_mut("ignore") {
                let ignore = ignore
                    .as_array_mut()
                    .ok_or("Rustfmt ignore must be an array")?;

                let origin = root.join(path.parent().unwrap_or(Path::new("")));

                for index in 0..ignore.len() {
                    let pattern = ignore
                        .get(index)
                        .and_then(toml_edit::Value::as_str)
                        .ok_or("Rustfmt ignore entries must be strings")?;

                    let absolute = origin.join(pattern);

                    let absolute = absolute
                        .to_str()
                        .ok_or("non-Unicode Rustfmt exclusion path")?;

                    ignore.replace(index, absolute);
                }
            }

            fs::write(&destination, document.to_string())?;

            projection.files.insert(root.join(path), destination);
        }

        Ok(projection)
    }

    /// Removes only the files owned by a Rustfmt projection.
    fn clean(directory: &Path) -> Result<(), Box<dyn Error>> {
        let mut entries = Vec::new();

        for entry in fs::read_dir(directory)? {
            let entry = entry?;

            if !entry.file_type()?.is_dir()
                || !entry.file_name().to_str().is_some_and(|name| {
                    !name.is_empty() && name.bytes().all(|byte| byte.is_ascii_digit())
                })
            {
                return Err("unexpected Rustfmt projection entry".into());
            }

            let mut configuration = None;

            for file in fs::read_dir(entry.path())? {
                let file = file?;

                if file.file_name() != "rustfmt.toml" || !file.file_type()?.is_file() {
                    return Err("unexpected Rustfmt projection file".into());
                }

                configuration = Some(file.path());
            }

            entries.push((entry.path(), configuration));
        }

        for (entry, configuration) in entries {
            if let Some(configuration) = configuration {
                fs::remove_file(configuration)?;
            }

            fs::remove_dir(entry)?;
        }

        fs::remove_dir(directory)?;

        Ok(())
    }

    pub(crate) fn resolve<'a>(&'a self, path: &'a Path) -> &'a Path {
        self.files.get(path).map_or(path, PathBuf::as_path)
    }
}

impl Drop for ProjectedConfigurations {
    fn drop(&mut self) {
        if let Some(directory) = &self.directory
            && let Err(error) = Self::clean(directory)
        {
            eprintln!("standardizer: cannot remove Rustfmt projection: {error}");
        }
    }
}
