use crate::versioning_system::GitRepository;
use std::{
    error::Error,
    ffi::OsStr,
    fs::{self, OpenOptions},
    io::{ErrorKind, Write},
    path::Path,
};

/// The `.standardizer` directory of a repository. It only shares `team.json`:
/// everything else it holds is local. It also owns the layout of the directory,
/// which the other components refer to rather than repeat.
pub(crate) struct StandardizerDirectory<'a> {
    repository: &'a GitRepository,
}

impl<'a> StandardizerDirectory<'a> {
    const PATH: &str = ".standardizer";
    pub(crate) const TEAM_PATH: &str = ".standardizer/team.json";
    pub(crate) const DEVELOPER_PATH: &str = ".standardizer/dev.json";
    pub(crate) const TRANSACTIONS_PATH: &str = ".standardizer/transactions";
    pub(crate) const PREPARED_PATH: &str = ".standardizer/prepared";
    pub(crate) const PROJECTION_PATH: &str = ".standardizer/rustfmt-projection";

    /// What a running correction creates, and removes once it is over.
    const TRANSIENT_PATHS: [&str; 3] = [
        Self::TRANSACTIONS_PATH,
        Self::PREPARED_PATH,
        Self::PROJECTION_PATH,
    ];

    /// Already written to the local exclusions before the other rules existed.
    const LOCAL_RULES: [&str; 1] = ["/.standardizer/dev.json"];

    /// The first rule cancels a former exclusion of the whole directory, which
    /// would prevent sharing the team configuration.
    const RULES: [&str; 3] = [
        "!/.standardizer/",
        "/.standardizer/*",
        "!/.standardizer/team.json",
    ];

    pub(crate) fn new(repository: &'a GitRepository) -> Self {
        Self { repository }
    }

    /// Whether `path`, relative to the repository root, lies inside the storage
    /// of a running correction, whatever the case of its names.
    pub(crate) fn is_transient(path: &Path) -> bool {
        Self::TRANSIENT_PATHS.iter().any(|transient| {
            let mut components = path.components();

            Path::new(transient).components().all(|expected| {
                components.next().is_some_and(|actual| {
                    actual
                        .as_os_str()
                        .eq_ignore_ascii_case(expected.as_os_str())
                })
            })
        })
    }

    /// Whether the repository has a Standardizer configuration or local file, a
    /// transaction in progress not being one.
    pub(crate) fn in_use(&self) -> Result<bool, Box<dyn Error>> {
        let entries = match fs::read_dir(self.repository.root().join(Self::PATH)) {
            Ok(entries) => entries,
            Err(error) if error.kind() == ErrorKind::NotFound => return Ok(false),
            Err(error) => return Err(error.into()),
        };

        for entry in entries {
            if !Self::is_transaction_storage(&entry?.file_name()) {
                return Ok(true);
            }
        }

        Ok(false)
    }

    fn is_transaction_storage(name: &OsStr) -> bool {
        [Self::TRANSACTIONS_PATH, Self::PREPARED_PATH]
            .iter()
            .any(|path| Path::new(path).file_name() == Some(name))
    }

    /// `content` completed with the rules, or `None` when it already has them.
    /// Existing lines and line endings are kept.
    pub(crate) fn with_rules(content: &[u8]) -> Option<Vec<u8>> {
        Self::with_lines(content, &Self::RULES)
    }

    /// Appends the managed rules unless they already form the final
    /// effective rule block.
    fn with_lines(content: &[u8], lines: &[&str]) -> Option<Vec<u8>> {
        let mut effective = content
            .split(|byte| *byte == b'\n')
            .map(|line| line.strip_suffix(b"\r").unwrap_or(line))
            .filter(|line| !line.is_empty() && !line.starts_with(b"#"))
            .rev();

        if lines
            .iter()
            .rev()
            .all(|rule| effective.next() == Some(rule.as_bytes()))
        {
            return None;
        }

        let ending: &[u8] = if content.windows(2).any(|pair| pair == b"\r\n") {
            b"\r\n"
        } else {
            b"\n"
        };
        let mut completed = content.to_vec();

        if !completed.is_empty() && !completed.ends_with(b"\n") {
            completed.extend_from_slice(ending);
        }

        for rule in lines {
            completed.extend_from_slice(rule.as_bytes());
            completed.extend_from_slice(ending);
        }

        Some(completed)
    }

    /// Removes mistakenly tracked local files without deleting their content.
    pub(crate) fn untrack_local_files(&self) -> Result<(), Box<dyn Error>> {
        for path in self.repository.tracked_paths(Path::new(Self::PATH))? {
            if path == Path::new(Self::TEAM_PATH) {
                continue;
            }

            self.repository.untrack(&path)?;
        }

        Ok(())
    }

    /// Installs local exclusions before creating transaction storage.
    pub(crate) fn ensure_excluded(&self) -> Result<(), Box<dyn Error>> {
        let path = self.repository.exclude_path()?;

        let content = match fs::symlink_metadata(&path) {
            Ok(metadata) if metadata.file_type().is_file() => fs::read(&path)?,
            Ok(_) => {
                return Err(format!("invalid Git exclusions file: {}", path.display()).into());
            }
            Err(error) if error.kind() == ErrorKind::NotFound => Vec::new(),
            Err(error) => return Err(error.into()),
        };

        let mut rules = Self::LOCAL_RULES.to_vec();
        rules.extend(Self::RULES);

        let Some(completed) = Self::with_lines(&content, &rules) else {
            return Ok(());
        };

        if let Some(parent) = path.parent() {
            fs::create_dir_all(parent)?;
        }

        let current = match fs::read(&path) {
            Ok(current) => current,
            Err(error) if error.kind() == ErrorKind::NotFound => Vec::new(),
            Err(error) => return Err(error.into()),
        };

        if current != content {
            return Err("Git exclusions changed during preparation; retry standardizer".into());
        }

        let mut file = OpenOptions::new().create(true).append(true).open(path)?;

        file.write_all(&completed[content.len()..])?;
        file.sync_all()?;

        Ok(())
    }
}
