use std::{
    env,
    error::Error,
    ffi::{OsStr, OsString},
    fs::{self, OpenOptions, TryLockError},
    io::ErrorKind,
    path::{Path, PathBuf},
    process::Command,
    thread,
    time::{Duration, Instant},
};

use crate::{
    configuration::DeletionPolicy,
    project_files::ProjectFile,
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
        Self::discover_from(&env::current_dir()?)
    }

    /// The repository whose working tree holds `directory`, even when it is
    /// one of its subdirectories.
    pub(crate) fn discover_from(directory: &Path) -> Result<Self, Box<dyn Error>> {
        let output = Command::new("git")
            .current_dir(directory)
            .args(["rev-parse", "--show-toplevel"])
            .output()?;

        if !output.status.success() {
            return Err("cannot find Git repository".into());
        }

        Ok(Self {
            root: PathBuf::from(Self::os_string(Self::without_line_ending(output.stdout))?),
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
        Self::path_output(self.git().args([
            "rev-parse",
            "--path-format=absolute",
            "--git-path",
            "info/exclude",
        ]))
    }

    /// The single Standardizer lock of the working tree, held by every
    /// operation that modifies it. Waits for the operation holding it.
    pub(crate) fn fix_lock(&self) -> Result<fs::File, Box<dyn Error>> {
        let file = self.lock_file()?;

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

    /// The Standardizer lock, `None` while another operation holds it.
    pub(crate) fn try_fix_lock(&self) -> Result<Option<fs::File>, Box<dyn Error>> {
        let file = self.lock_file()?;

        match file.try_lock() {
            Ok(()) => Ok(Some(file)),
            Err(TryLockError::WouldBlock) => Ok(None),
            Err(TryLockError::Error(error)) => Err(error.into()),
        }
    }

    fn lock_file(&self) -> Result<fs::File, Box<dyn Error>> {
        let directory = Self::path_output(self.git().args(["rev-parse", "--absolute-git-dir"]))?;

        Ok(OpenOptions::new()
            .read(true)
            .write(true)
            .create(true)
            .truncate(false)
            .open(directory.join("standardizer-fix.lock"))?)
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

    /// The path a command prints on its single output line.
    fn path_output(command: &mut Command) -> Result<PathBuf, Box<dyn Error>> {
        Ok(PathBuf::from(Self::os_string(Self::without_line_ending(
            Self::output(command)?,
        ))?))
    }

    fn without_line_ending(mut bytes: Vec<u8>) -> Vec<u8> {
        if bytes.last() == Some(&b'\n') {
            bytes.pop();

            #[cfg(windows)]
            if bytes.last() == Some(&b'\r') {
                bytes.pop();
            }
        }

        bytes
    }

    /// The records of an NUL-separated Git listing.
    fn records(listing: &[u8]) -> impl Iterator<Item = &[u8]> {
        listing
            .split(|byte| *byte == 0)
            .filter(|record| !record.is_empty())
    }

    /// The staged entries of `paths`, as listed by `git ls-files --stage -z`.
    fn staged_listing(
        &self,
        paths: impl IntoIterator<Item = impl AsRef<OsStr>>,
    ) -> Result<Vec<u8>, Box<dyn Error>> {
        Self::output(
            self.git()
                .args(["ls-files", "--stage", "-z", "--"])
                .args(paths),
        )
    }

    /// Splits a staged record into its `mode object stage` header and its path.
    fn split_staged_record(record: &[u8]) -> Result<(&str, &[u8]), Box<dyn Error>> {
        let tab = record
            .iter()
            .position(|byte| *byte == b'\t')
            .ok_or("invalid Git index entry")?;

        Ok((std::str::from_utf8(&record[..tab])?, &record[tab + 1..]))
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
        let bytes = Self::output(self.git().arg("hash-object").arg("--").arg(path))?;

        Ok(GitObjectId::new(Self::os_string(
            Self::without_line_ending(bytes),
        )?))
    }

    fn project_file(&self, path: PathBuf, versioning: GitVersioning) -> ProjectFile {
        ProjectFile::new(path, Versioning::Git(versioning))
    }

    fn index_files(&self) -> Result<Vec<ProjectFile>, Box<dyn Error>> {
        self.index_files_of(Path::new("."))
    }

    fn index_files_of(&self, path: &Path) -> Result<Vec<ProjectFile>, Box<dyn Error>> {
        let entries = self.staged_listing([path])?;
        let mut files = Vec::new();

        for record in Self::records(&entries) {
            let (metadata, path) = Self::split_staged_record(record)?;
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
            let path = PathBuf::from(Self::os_string(path.to_vec())?);

            files.push(self.project_file(
                path,
                GitVersioning::tracked(GitIndexEntry::new(object_id, mode)),
            ));
        }

        Ok(files)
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

            let Ok(metadata) = fs::symlink_metadata(self.root.join(file.path())) else {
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

            files.push(self.project_file(path, GitVersioning::untracked(false)));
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
                Err(error) if error.kind() == ErrorKind::NotFound => return Ok(false),
                Err(error) => return Err(error.into()),
            }

            match fs::symlink_metadata(directory.join(".git")) {
                Ok(_) => return Ok(false),
                Err(error) if error.kind() == ErrorKind::NotFound => {}
                Err(error) => return Err(error.into()),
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
            Err(error) if error.kind() == ErrorKind::NotFound => Ok(false),
            Err(error) => Err(error.into()),
        }
    }

    fn index_matches(&self, file: &ProjectFile) -> Result<bool, Box<dyn Error>> {
        if !file.is_tracked() {
            return Ok(false);
        }

        let Some(entry) = file.git_index_entry() else {
            return Ok(false);
        };

        let entries = self.staged_listing([file.path()])?;
        let mut records = Self::records(&entries);

        let Some(record) = records.next() else {
            return Ok(false);
        };

        if records.next().is_some() {
            return Ok(false);
        }

        let (metadata, path) = Self::split_staged_record(record)?;
        let mut fields = metadata.split(' ');

        let mode = fields.next();
        let blob = fields.next();
        let stage = fields.next();

        Ok(mode == Some(entry.mode().as_str())
            && blob.map(OsString::from).map(GitObjectId::new).as_ref() == Some(entry.object_id())
            && stage == Some("0")
            && Self::os_string(path.to_vec())? == file.path())
    }

    fn regular_file_matches(&self, file: &ProjectFile) -> Result<bool, Box<dyn Error>> {
        let Some(entry) = file.git_index_entry() else {
            return Ok(false);
        };

        if !entry.mode().is_regular() {
            return Ok(false);
        }

        if !self.contains_file(file.path())? {
            return Ok(false);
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
        if !policy.stages_deletions() {
            return Ok(Vec::new());
        }

        let isolated = policy.requires_isolation();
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
                if isolated && VersioningStatus::not_tracked(index == b'!').is_untracked() {
                    return Ok(Vec::new());
                }

                continue;
            }

            if matches!((index, worktree), (b'A', b'A') | (b'D', b'D')) {
                return Ok(Vec::new());
            }

            match worktree {
                b' ' => {}
                b'D' if index == b' ' => {
                    deletions.push(PathBuf::from(Self::os_string(record[3..].to_vec())?));
                }
                b'D' if isolated => return Ok(Vec::new()),
                b'D' => {}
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

        let original_entries = self.staged_listing(&deletions)?;

        let staged = Self::update_index(|| {
            if self.pending_deletions(policy)? != deletions {
                return Ok(None);
            }

            let current_entries = self.staged_listing(&deletions)?;

            if current_entries != original_entries {
                return Ok(None);
            }

            for path in &deletions {
                match fs::symlink_metadata(self.root.join(path)) {
                    Err(error) if error.kind() == ErrorKind::NotFound => {}
                    Err(error) => return Err(error.into()),
                    Ok(_) => return Ok(None),
                }
            }

            let mut command = self.git();

            command
                .args(["rm", "--cached", "--quiet", "--"])
                .args(&deletions);

            Ok(Some(command))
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
        let administered = request.is_administered();

        if !self.published(entry)? {
            Self::report_skipped(entry.path());

            return Ok(administered);
        }

        let staged = match request {
            StagingRequest::Formatted(index) => self.stage_unchanged(entry, index)?,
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

    pub(crate) fn require_local(&self, paths: &[&str]) -> Result<(), Box<dyn Error>> {
        let mut present = false;

        for path in paths {
            match self.root.join(path).symlink_metadata() {
                Ok(_) => present = true,
                Err(error) if error.kind() == ErrorKind::NotFound => {}
                Err(error) => return Err(error.into()),
            }
        }

        if !present {
            return Ok(());
        }

        let head = self
            .git()
            .args(["rev-parse", "--verify", "--quiet", "HEAD"])
            .output()?;

        if head.status.code() == Some(1) {
            return Ok(());
        }

        if !head.status.success() {
            return Err("cannot verify HEAD".into());
        }

        let listing = Self::output(
            self.git()
                .args(["ls-tree", "-rz", "--name-only", "HEAD", "--"])
                .args(paths),
        )?;

        for record in Self::records(&listing) {
            let path = PathBuf::from(Self::os_string(record.to_vec())?);

            match self.root.join(&path).symlink_metadata() {
                Err(error) if error.kind() == ErrorKind::NotFound => continue,
                Err(error) => return Err(error.into()),
                Ok(_) => {
                    return Err(format!("local storage overlaps HEAD at {}", path.display()).into());
                }
            }
        }

        Ok(())
    }

    fn remove_from_index(&self, paths: &[PathBuf]) -> Command {
        let mut command = self.git();

        command
            .args(["rm", "--cached", "--force", "--quiet", "--"])
            .args(paths);

        command
    }

    /// The paths the index holds below `path`, whatever their stage, so that
    /// an unresolved conflict does not hide one.
    pub(crate) fn tracked_below(&self, path: &Path) -> Result<Vec<PathBuf>, Box<dyn Error>> {
        let listing = Self::output(self.git().args(["ls-files", "-z", "--"]).arg(path))?;
        let mut paths = Vec::new();

        for record in Self::records(&listing) {
            let path = PathBuf::from(Self::os_string(record.to_vec())?);

            if paths.last() != Some(&path) {
                paths.push(path);
            }
        }

        Ok(paths)
    }

    /// Removes `paths` from the index with Git's own command, leaving their
    /// content on disk. Whatever they hold, each attempt removes those the
    /// index still has, after waiting for a temporary index lock.
    pub(crate) fn untrack(&self, paths: &[PathBuf]) -> Result<(), Box<dyn Error>> {
        /// Keeps each command line short.
        const CHUNK: usize = 128;

        for chunk in paths.chunks(CHUNK) {
            let mut removed = Vec::new();

            Self::update_index(|| {
                let tracked = Self::output(self.git().args(["ls-files", "-z", "--"]).args(chunk))?;
                let tracked: Vec<PathBuf> = Self::records(&tracked)
                    .map(|record| Self::os_string(record.to_vec()).map(PathBuf::from))
                    .collect::<Result<_, _>>()?;

                removed = chunk
                    .iter()
                    .filter(|path| tracked.contains(path))
                    .cloned()
                    .collect();

                Ok((!removed.is_empty()).then(|| self.remove_from_index(&removed)))
            })?;

            for path in removed {
                eprintln!("standardizer: removed {} from Git tracking", path.display());
            }
        }

        Ok(())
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
            .iter()
            .find(|file| file.path() == path)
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
}
