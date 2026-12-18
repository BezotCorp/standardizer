use std::{
    error::Error,
    ffi::OsString,
    fs::{self, OpenOptions, TryLockError},
    path::{Path, PathBuf},
    process::Command,
    thread,
    time::{Duration, Instant},
};

use crate::{
    configuration::DeletionPolicy,
    project_file::{FileEntity, FileLocation, ProjectFile},
    transactions::{ContentDigest, TransactionEntry},
    versioning_system::{
        GitFileMode, GitIndexEntry, GitObjectId, GitVersioning, StagingRequest, Versioning,
        VersioningStatus,
    },
};

pub(crate) struct GitRepository {
    root: PathBuf,
}

impl GitRepository {
    pub(crate) fn discover() -> Result<Self, Box<dyn Error>> {
        let output = Command::new("git")
            .args(["rev-parse", "--show-toplevel"])
            .output()?;

        if !output.status.success() {
            return Err("cannot find Git repository".into());
        }

        let mut bytes = output.stdout;

        if bytes.last() == Some(&b'\n') {
            bytes.pop();

            #[cfg(windows)]
            if bytes.last() == Some(&b'\r') {
                bytes.pop();
            }
        }

        Ok(Self {
            root: PathBuf::from(Self::os_string(bytes)?),
        })
    }

    pub(crate) fn root(&self) -> &Path {
        &self.root
    }

    fn git(&self) -> Command {
        let mut command = Command::new("git");
        command.current_dir(&self.root);
        command.env("GIT_LITERAL_PATHSPECS", "1");
        command.env("GIT_OPTIONAL_LOCKS", "0");
        command.env("LC_ALL", "C");
        command
    }

    /// Resolves the local exclusions file, including linked worktrees.
    pub(crate) fn exclude_path(&self) -> Result<PathBuf, Box<dyn Error>> {
        let mut bytes = Self::output(self.git().args([
            "rev-parse",
            "--path-format=absolute",
            "--git-path",
            "info/exclude",
        ]))?;

        if bytes.last() == Some(&b'\n') {
            bytes.pop();

            #[cfg(windows)]
            if bytes.last() == Some(&b'\r') {
                bytes.pop();
            }
        }

        Ok(PathBuf::from(Self::os_string(bytes)?))
    }

    pub(crate) fn fix_lock(&self) -> Result<fs::File, Box<dyn Error>> {
        let mut bytes = Self::output(self.git().args(["rev-parse", "--absolute-git-dir"]))?;

        if bytes.last() == Some(&b'\n') {
            bytes.pop();

            #[cfg(windows)]
            if bytes.last() == Some(&b'\r') {
                bytes.pop();
            }
        }

        let directory = PathBuf::from(Self::os_string(bytes)?);

        let file = OpenOptions::new()
            .read(true)
            .write(true)
            .create(true)
            .truncate(false)
            .open(directory.join("standardizer-fix.lock"))?;

        match file.try_lock() {
            Ok(()) => {}
            Err(TryLockError::WouldBlock) => {
                eprintln!(
                    "standardizer: another correction is running; waiting for its completion"
                );

                file.lock()?;

                eprintln!(
                    "standardizer: correction lock acquired; analyzing current repository state"
                );
            }
            Err(TryLockError::Error(error)) => return Err(error.into()),
        }

        Ok(file)
    }

    fn update_index(
        mut prepare: impl FnMut() -> Result<Option<Command>, Box<dyn Error>>,
    ) -> Result<bool, Box<dyn Error>> {
        let started = Instant::now();
        let mut waiting = false;

        loop {
            let Some(mut command) = prepare()? else {
                return Ok(false);
            };

            let output = command.output()?;

            if output.status.success() {
                if waiting {
                    eprintln!("standardizer: Git index update completed");
                }

                return Ok(true);
            }

            let stderr = String::from_utf8_lossy(&output.stderr);

            let locked = stderr.contains("fatal: Unable to create")
                && stderr.contains(".lock")
                && stderr.contains("File exists");

            if !locked || started.elapsed() >= Duration::from_secs(10) {
                return Err(format!("command failed: {command:?}: {stderr}").into());
            }

            if !waiting {
                eprintln!(
                    "standardizer: Git index is temporarily locked; waiting before revalidation"
                );
                waiting = true;
            }

            thread::sleep(Duration::from_millis(50));
        }
    }

    fn output(command: &mut Command) -> Result<Vec<u8>, Box<dyn Error>> {
        let output = command.output()?;
        if !output.status.success() {
            return Err(format!(
                "command failed: {command:?}: {}",
                String::from_utf8_lossy(&output.stderr)
            )
            .into());
        }
        Ok(output.stdout)
    }

    #[cfg(unix)]
    fn os_string(bytes: Vec<u8>) -> Result<OsString, Box<dyn Error>> {
        use std::os::unix::ffi::OsStringExt;
        Ok(OsString::from_vec(bytes))
    }

    #[cfg(not(unix))]
    fn os_string(bytes: Vec<u8>) -> Result<OsString, Box<dyn Error>> {
        Ok(OsString::from(String::from_utf8(bytes)?))
    }

    fn hash(&self, path: &Path) -> Result<GitObjectId, Box<dyn Error>> {
        let mut bytes = Self::output(self.git().arg("hash-object").arg("--").arg(path))?;

        if bytes.last() == Some(&b'\n') {
            bytes.pop();
        }

        Ok(GitObjectId::new(Self::os_string(bytes)?))
    }

    fn project_file(&self, path: PathBuf, versioning: GitVersioning) -> ProjectFile {
        ProjectFile::new(
            self.root.clone(),
            FileEntity::new(FileLocation::Local(path), Some(Versioning::Git(versioning))),
        )
    }

    fn index_files(&self) -> Result<Vec<ProjectFile>, Box<dyn Error>> {
        self.index_files_of(Path::new("."))
    }

    fn index_files_of(&self, path: &Path) -> Result<Vec<ProjectFile>, Box<dyn Error>> {
        let entries = Self::output(
            self.git()
                .args(["ls-files", "--stage", "-z", "--"])
                .arg(path),
        )?;
        let mut files = Vec::new();

        for record in entries
            .split(|byte| *byte == 0)
            .filter(|record| !record.is_empty())
        {
            let tab = record
                .iter()
                .position(|byte| *byte == b'\t')
                .ok_or("invalid Git index entry")?;

            let metadata = std::str::from_utf8(&record[..tab])?;
            let mut fields = metadata.split(' ');

            let mode = fields.next().ok_or("missing Git mode")?;
            let object_id = GitObjectId::new(OsString::from(
                fields.next().ok_or("missing Git object ID")?,
            ));
            let stage = fields.next().ok_or("missing Git stage")?;

            if stage != "0" {
                return Err("unresolved Git conflicts".into());
            }

            let mode = GitFileMode::parse(mode).ok_or("unsupported Git file mode")?;
            let path = PathBuf::from(Self::os_string(record[tab + 1..].to_vec())?);

            files.push(self.project_file(
                path,
                GitVersioning::tracked(GitIndexEntry::new(object_id, mode)),
            ));
        }

        Ok(files)
    }

    fn untracked_file(&self, path: PathBuf, ignored: bool) -> ProjectFile {
        self.project_file(path, GitVersioning::untracked(ignored))
    }

    pub(crate) fn candidates(&self) -> Result<Vec<ProjectFile>, Box<dyn Error>> {
        let mut files = Vec::new();

        for file in self.index_files()? {
            if !file.is_tracked() {
                continue;
            }

            let Some(entry) = file.git_index_entry() else {
                continue;
            };

            if !entry.mode().is_regular() {
                continue;
            }

            let Ok(metadata) = fs::symlink_metadata(file.absolute_path()) else {
                continue;
            };

            if !metadata.is_file() {
                continue;
            }

            if self.matches(&file, entry.object_id())? {
                files.push(file);
            }
        }

        Ok(files)
    }

    /// Tracked files and untracked files that are not ignored. Nested
    /// repositories and build or dependency directories are not traversed.
    pub(crate) fn inventory(&self) -> Result<Vec<ProjectFile>, Box<dyn Error>> {
        let mut files = self.index_files()?;

        files.retain(|file| {
            file.git_index_entry()
                .is_some_and(|entry| entry.mode().is_regular())
        });

        let untracked = Self::output(self.git().args([
            "ls-files",
            "--others",
            "--exclude-standard",
            "--exclude=target/",
            "--exclude=node_modules/",
            "-z",
        ]))?;

        for record in untracked.split(|byte| *byte == 0) {
            if record.is_empty() || record.ends_with(b"/") {
                continue;
            }

            let path = PathBuf::from(Self::os_string(record.to_vec())?);

            files.push(self.untracked_file(path, false));
        }

        Ok(files)
    }

    /// Whether every directory leading to `path` is a plain directory of this
    /// repository: no symbolic link, submodule or nested repository.
    pub(crate) fn contains_parents(&self, path: &Path) -> Result<bool, Box<dyn Error>> {
        match path.parent() {
            Some(parent) => self.contains_directory(parent),
            None => Ok(true),
        }
    }

    pub(crate) fn contains_directory(&self, path: &Path) -> Result<bool, Box<dyn Error>> {
        let mut directory = self.root.clone();

        for component in path.components() {
            directory.push(component);

            match fs::symlink_metadata(&directory) {
                Ok(metadata) if metadata.is_dir() => {}
                Ok(_) => return Ok(false),
                Err(error) if error.kind() == std::io::ErrorKind::NotFound => return Ok(false),
                Err(error) => return Err(error.into()),
            }

            if fs::symlink_metadata(directory.join(".git")).is_ok() {
                return Ok(false);
            }
        }

        Ok(true)
    }

    pub(crate) fn contains_file(&self, path: &Path) -> Result<bool, Box<dyn Error>> {
        if !self.contains_parents(path)? {
            return Ok(false);
        }

        match fs::symlink_metadata(self.root.join(path)) {
            Ok(metadata) => Ok(metadata.is_file()),
            Err(error) if error.kind() == std::io::ErrorKind::NotFound => Ok(false),
            Err(error) => Err(error.into()),
        }
    }

    fn index_matches(&self, file: &ProjectFile) -> Result<bool, Box<dyn Error>> {
        if file.project_path() != self.root() || !file.is_tracked() {
            return Ok(false);
        }

        let Some(entry) = file.git_index_entry() else {
            return Ok(false);
        };

        let entries = Self::output(
            self.git()
                .args(["ls-files", "--stage", "-z", "--"])
                .arg(file.path()),
        )?;

        let mut records = entries
            .split(|byte| *byte == 0)
            .filter(|record| !record.is_empty());

        let Some(record) = records.next() else {
            return Ok(false);
        };

        if records.next().is_some() {
            return Ok(false);
        }

        let Some(tab) = record.iter().position(|byte| *byte == b'\t') else {
            return Err("invalid Git index entry".into());
        };

        let metadata = std::str::from_utf8(&record[..tab])?;
        let mut fields = metadata.split(' ');

        let mode = fields.next();
        let blob = fields.next();
        let stage = fields.next();

        Ok(mode == Some(entry.mode().as_str())
            && blob.map(OsString::from).map(GitObjectId::new).as_ref() == Some(entry.object_id())
            && stage == Some("0")
            && Self::os_string(record[tab + 1..].to_vec())? == file.path())
    }

    fn regular_file_matches(&self, file: &ProjectFile) -> Result<bool, Box<dyn Error>> {
        let Some(entry) = file.git_index_entry() else {
            return Ok(false);
        };

        if !entry.mode().is_regular() {
            return Ok(false);
        }

        let absolute = file.absolute_path();

        let metadata = match fs::symlink_metadata(&absolute) {
            Ok(metadata) => metadata,
            Err(error) if error.kind() == std::io::ErrorKind::NotFound => {
                return Ok(false);
            }
            Err(error) => return Err(error.into()),
        };

        if !metadata.is_file() {
            return Ok(false);
        }

        let mut parent = file.path().parent();

        while let Some(path) = parent {
            if path.as_os_str().is_empty() {
                break;
            }

            let metadata = match fs::symlink_metadata(self.root.join(path)) {
                Ok(metadata) => metadata,
                Err(error) if error.kind() == std::io::ErrorKind::NotFound => {
                    return Ok(false);
                }
                Err(error) => return Err(error.into()),
            };

            if !metadata.is_dir() {
                return Ok(false);
            }

            parent = path.parent();
        }

        let changes = Self::output(
            self.git()
                .args(["diff", "--raw", "--no-renames", "--no-ext-diff", "-z", "--"])
                .arg(file.path()),
        )?;

        if changes.is_empty() {
            return Ok(true);
        }

        let header = changes
            .split(|byte| *byte == 0)
            .next()
            .ok_or("invalid Git diff entry")?;

        let header = std::str::from_utf8(header)?;
        let mut fields = header
            .strip_prefix(':')
            .ok_or("invalid Git diff header")?
            .split_whitespace();

        let mode = entry.mode().as_str();

        Ok(fields.next() == Some(mode) && fields.next() == Some(mode))
    }

    pub(crate) fn matches(
        &self,
        file: &ProjectFile,
        expected: &GitObjectId,
    ) -> Result<bool, Box<dyn Error>> {
        if !self.index_matches(file)? || !self.regular_file_matches(file)? {
            return Ok(false);
        }

        Ok(self.hash(file.path())? == *expected)
    }

    /// Whether the file at `path` still matches its discovered index entry.
    pub(crate) fn matches_entry(
        &self,
        path: &Path,
        entry: &GitIndexEntry,
    ) -> Result<bool, Box<dyn Error>> {
        let file = self.project_file(path.to_path_buf(), GitVersioning::tracked(entry.clone()));

        self.matches(&file, entry.object_id())
    }

    fn pending_deletions(&self, policy: DeletionPolicy) -> Result<Vec<PathBuf>, Box<dyn Error>> {
        if policy.is_never() {
            return Ok(Vec::new());
        }

        let isolated = policy.is_only_deletions_remaining();
        let output = Self::output(self.git().args([
            "status",
            "--porcelain=v1",
            "-z",
            "--untracked-files=all",
            "--no-renames",
            "--ignore-submodules=none",
        ]))?;

        let mut deletions = Vec::new();

        for record in output.split(|byte| *byte == 0) {
            if record.is_empty() {
                continue;
            }

            if record.len() < 4 || record[2] != b' ' {
                return Err("invalid Git status entry".into());
            }

            let index = record[0];
            let worktree = record[1];

            if index == b'U' || worktree == b'U' {
                return Ok(Vec::new());
            }

            if matches!((index, worktree), (b'?', b'?') | (b'!', b'!')) {
                let path = PathBuf::from(Self::os_string(record[3..].to_vec())?);
                let file = self.untracked_file(path, index == b'!');

                if isolated
                    && file
                        .versioning_status()
                        .is_some_and(VersioningStatus::is_untracked)
                {
                    return Ok(Vec::new());
                }

                continue;
            }

            if matches!((index, worktree), (b'A', b'A') | (b'D', b'D')) {
                return Ok(Vec::new());
            }

            match worktree {
                b' ' => {}
                b'D' => {
                    deletions.push(PathBuf::from(Self::os_string(record[3..].to_vec())?));
                }
                _ if isolated => return Ok(Vec::new()),
                _ => {}
            }
        }

        Ok(deletions)
    }

    pub(crate) fn stage_deletions(&self, policy: DeletionPolicy) -> Result<(), Box<dyn Error>> {
        let deletions = self.pending_deletions(policy)?;

        if deletions.is_empty() {
            return Ok(());
        }

        let original_entries = Self::output(
            self.git()
                .args(["ls-files", "--stage", "-z", "--"])
                .args(&deletions),
        )?;

        let staged = Self::update_index(|| {
            if self.pending_deletions(policy)? != deletions {
                return Ok(None);
            }

            let current_entries = Self::output(
                self.git()
                    .args(["ls-files", "--stage", "-z", "--"])
                    .args(&deletions),
            )?;

            if current_entries != original_entries {
                return Ok(None);
            }

            for path in &deletions {
                match fs::symlink_metadata(self.root.join(path)) {
                    Err(error) if error.kind() == std::io::ErrorKind::NotFound => {}
                    Err(error) => return Err(error.into()),
                    Ok(_) => return Ok(None),
                }
            }

            Ok(Some(self.remove_from_index(&deletions)))
        })?;

        if !staged {
            return Ok(());
        }

        for path in deletions {
            eprintln!(
                "standardizer: automatically staged deletion {}",
                path.display(),
            );
        }

        Ok(())
    }

    /// The only staging path of a correction. Every file is checked again
    /// against what was published, and staging it twice is harmless, so that a
    /// recovery can repeat it.
    pub(crate) fn stage(
        &self,
        entry: &TransactionEntry,
        request: StagingRequest,
    ) -> Result<bool, Box<dyn Error>> {
        if request.is_never() {
            return Ok(false);
        }

        let administered = request.is_administered();

        if !self.published(entry)? {
            Self::report_skipped(entry.path());

            return Ok(administered);
        }

        let staged = match request {
            StagingRequest::Never => true,
            StagingRequest::Native(index) | StagingRequest::Formatted(index) => {
                self.stage_unchanged(entry, index)?
            }
            StagingRequest::Administered(observed) => self.stage_administered(entry, observed)?,
        };

        if !staged {
            Self::report_skipped(entry.path());
        }

        // Recheck the published content even when Git reported success.
        // An index-only divergence retains the historical protection.
        Ok(administered && !self.published(entry)?)
    }

    /// Stages a file that matched `index` before its correction. Returns
    /// `false` when it changed meanwhile.
    fn stage_unchanged(
        &self,
        entry: &TransactionEntry,
        index: GitIndexEntry,
    ) -> Result<bool, Box<dyn Error>> {
        let blob = self.hash(entry.path())?;

        if self.published(entry)? && self.index_holds(entry.path(), &blob)? {
            return Ok(true);
        }

        let file = self.project_file(entry.path().to_path_buf(), GitVersioning::tracked(index));

        Self::update_index(|| {
            if !self.published(entry)? || !self.matches(&file, &blob)? {
                return Ok(None);
            }

            Ok(Some(self.add(entry.path())))
        })
    }

    /// Stages a whole administered file, unless its index entry is no longer the
    /// `observed` one.
    fn stage_administered(
        &self,
        entry: &TransactionEntry,
        observed: Option<GitIndexEntry>,
    ) -> Result<bool, Box<dyn Error>> {
        if self.ignored(entry.path())? {
            eprintln!(
                "standardizer: {} is ignored by Git and was not staged",
                entry.path().display(),
            );

            return Ok(true);
        }

        if self.published(entry)? && self.index_holds(entry.path(), &self.hash(entry.path())?)? {
            return Ok(true);
        }

        Self::update_index(|| {
            let unchanged = self.published(entry)?
                && self.index_entry(entry.path())? == observed
                && !self.ignored(entry.path())?;

            Ok(unchanged.then(|| self.add(entry.path())))
        })
    }

    fn report_skipped(path: &Path) {
        eprintln!("standardizer: skipping changed file {}", path.display());
    }

    fn remove_from_index(&self, paths: &[PathBuf]) -> Command {
        let mut command = self.git();

        command
            .args(["rm", "--cached", "--force", "--"])
            .args(paths);

        command
    }

    /// Removes tracked local files without deleting their working-tree content.
    /// Every retry revalidates the exact index entries initially selected.
    pub(crate) fn untrack(&self, path: &Path) -> Result<(), Box<dyn Error>> {
        let original = self.index_files_of(path)?;

        for file in original {
            let path = file.path().to_path_buf();
            let observed = file.git_index_entry().cloned();

            let removed = Self::update_index(|| {
                let current = self.index_entry(&path)?;

                if current.is_none() {
                    return Ok(None);
                }

                if current != observed {
                    return Err(format!(
                        "index entry changed before untracking {}",
                        path.display()
                    )
                    .into());
                }

                Ok(Some(self.remove_from_index(std::slice::from_ref(&path))))
            })?;

            if removed {
                eprintln!("standardizer: removed {} from Git tracking", path.display());
            }
        }

        Ok(())
    }

    /// Returns tracked paths below the requested repository-relative path.
    pub(crate) fn tracked_paths(&self, path: &Path) -> Result<Vec<PathBuf>, Box<dyn Error>> {
        Ok(self
            .index_files_of(path)?
            .into_iter()
            .map(|file| file.path().to_path_buf())
            .collect())
    }

    fn add(&self, path: &Path) -> Command {
        let mut command = self.git();

        command.arg("add").arg("--").arg(path);
        command
    }

    /// Whether the working tree still holds the content the transaction expected.
    fn published(&self, entry: &TransactionEntry) -> Result<bool, Box<dyn Error>> {
        if !self.contains_file(entry.path())? {
            return Ok(false);
        }

        let content = fs::read(self.root.join(entry.path()))?;

        Ok(Some(ContentDigest::of(&content)) == entry.after())
    }

    fn index_holds(&self, path: &Path, blob: &GitObjectId) -> Result<bool, Box<dyn Error>> {
        let Some(entry) = self.index_entry(path)? else {
            return Ok(false);
        };

        if entry.object_id() != blob {
            return Ok(false);
        }

        let file = self.project_file(path.to_path_buf(), GitVersioning::tracked(entry));

        self.regular_file_matches(&file)
    }

    /// The index entry of one file, `None` when it is not tracked.
    pub(crate) fn index_entry(&self, path: &Path) -> Result<Option<GitIndexEntry>, Box<dyn Error>> {
        Ok(self
            .index_files_of(path)?
            .first()
            .and_then(ProjectFile::git_index_entry)
            .cloned())
    }

    /// Whether an untracked file is excluded from Git, which is never forced.
    fn ignored(&self, path: &Path) -> Result<bool, Box<dyn Error>> {
        let listed = Self::output(
            self.git()
                .args([
                    "ls-files",
                    "--cached",
                    "--others",
                    "--exclude-standard",
                    "-z",
                    "--",
                ])
                .arg(path),
        )?;

        Ok(listed.is_empty())
    }

    /// Whether Git tracks anything below `path`.
    pub(crate) fn tracks(&self, path: &Path) -> Result<bool, Box<dyn Error>> {
        Ok(!self.index_files_of(path)?.is_empty())
    }
}
