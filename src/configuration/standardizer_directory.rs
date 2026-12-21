use crate::{transactions::TransactionStore, versioning_system::GitRepository};
use std::{
    error::Error,
    ffi::OsStr,
    fs::{self, OpenOptions},
    io::{ErrorKind, Write},
    path::{Path, PathBuf},
};

/// The `.standardizer` directory of a repository. It only shares `team.json`:
/// everything else it holds is local, whatever it is. It also owns the layout
/// of the directory, which the other components refer to rather than repeat.
pub(crate) struct StandardizerDirectory<'a> {
    repository: &'a GitRepository,
}

impl<'a> StandardizerDirectory<'a> {
    const PATH: &str = ".standardizer";
    pub(crate) const TEAM_PATH: &str = ".standardizer/team.json";
    pub(crate) const DEVELOPER_PATH: &str = ".standardizer/dev.json";
    const TRANSACTIONS_PATH: &str = ".standardizer/transactions";
    const PREPARED_PATH: &str = ".standardizer/prepared";

    /// The single definition of the exclusion rules, written both to the local
    /// exclusions and to the root `.gitignore`. The first rule cancels a former
    /// exclusion of the whole directory, which would prevent sharing the team
    /// configuration.
    const RULES: [&str; 3] = [
        "!/.standardizer/",
        "/.standardizer/*",
        "!/.standardizer/team.json",
    ];

    pub(crate) fn new(repository: &'a GitRepository) -> Self {
        Self { repository }
    }

    /// The storage of the transaction of the working tree at `root`.
    pub(crate) fn transaction_store(root: &Path) -> TransactionStore {
        TransactionStore::new(
            root,
            Path::new(Self::TRANSACTIONS_PATH),
            Path::new(Self::PREPARED_PATH),
        )
    }

    pub(crate) fn is_local(path: &Path) -> bool {
        path.starts_with(Self::PATH) && path != Path::new(Self::TEAM_PATH)
    }

    /// Whether the repository has a Standardizer configuration or local file, a
    /// transaction in progress being transient.
    pub(crate) fn in_use(&self) -> Result<bool, Box<dyn Error>> {
        let entries = match fs::read_dir(self.repository.root().join(Self::PATH)) {
            Ok(entries) => entries,
            Err(error) if error.kind() == ErrorKind::NotFound => return Ok(false),
            Err(error) => return Err(error.into()),
        };

        for entry in entries {
            if !Self::is_transient(&entry?.file_name()) {
                return Ok(true);
            }
        }

        Ok(false)
    }

    fn is_transient(name: &OsStr) -> bool {
        [Self::TRANSACTIONS_PATH, Self::PREPARED_PATH]
            .iter()
            .any(|path| Path::new(path).file_name() == Some(name))
    }

    /// `content` completed with the rules, or `None` when it already has them.
    /// Existing lines and line endings are kept.
    pub(crate) fn with_rules(content: &[u8]) -> Option<Vec<u8>> {
        let mut effective = content
            .split(|byte| *byte == b'\n')
            .map(|line| line.strip_suffix(b"\r").unwrap_or(line))
            .filter(|line| !line.is_empty() && !line.starts_with(b"#"))
            .rev();

        if Self::RULES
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

        for rule in Self::RULES {
            completed.extend_from_slice(rule.as_bytes());
            completed.extend_from_slice(ending);
        }

        Some(completed)
    }

    /// Brings the repository in line with the versioning policy of the
    /// directory, before anything else reads it: local exclusions first, then
    /// every tracked local path leaves the index, without its content leaving
    /// the disk. If exclusions cannot be installed, stop before untracking.
    /// The project configuration and transaction contents are not read here.
    pub(crate) fn protect(&self) -> Result<(), Box<dyn Error>> {
        self.ensure_excluded()?;

        let local: Vec<PathBuf> = self
            .repository
            .tracked_below(Path::new(Self::PATH))?
            .into_iter()
            .filter(|path| Self::is_local(path))
            .collect();

        self.repository.untrack(&local)
    }

    pub(crate) fn verify_recovery(&self) -> Result<(), Box<dyn Error>> {
        self.repository
            .require_local(&[Self::TRANSACTIONS_PATH, Self::PREPARED_PATH])
    }

    /// Installs the rules in the local exclusions of the repository.
    fn ensure_excluded(&self) -> Result<(), Box<dyn Error>> {
        let path = self.repository.exclude_path()?;

        let content = match fs::symlink_metadata(&path) {
            Ok(metadata) if metadata.file_type().is_file() => fs::read(&path)?,
            Ok(_) => {
                return Err(format!("invalid Git exclusions file: {}", path.display()).into());
            }
            Err(error) if error.kind() == ErrorKind::NotFound => Vec::new(),
            Err(error) => return Err(error.into()),
        };

        let Some(completed) = Self::with_rules(&content) else {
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

        // Appending keeps every existing rule as it is.
        let mut file = OpenOptions::new().create(true).append(true).open(path)?;

        file.write_all(&completed[content.len()..])?;
        file.sync_all()?;

        Ok(())
    }
}
