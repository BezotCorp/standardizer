use std::{
    collections::BTreeSet,
    error::Error,
    fs::{self, File},
    io::{self, BufReader, ErrorKind, Write},
    path::{Component, Path, PathBuf},
};

use crate::{
    durable_filesystem,
    transactions::{
        BinaryPatch, CleanupWorker, ContentDigest, PlannedChange, TransactionEntry,
        TransactionPhase,
    },
};

/// The files of the single transaction a working tree may have. The caller
/// designates its two directories: the store knows nothing of the repository
/// layout, of the versioning system or of the files it corrects.
#[derive(Clone)]
pub(crate) struct TransactionStore {
    root: PathBuf,
    /// The global progress: phase markers, entry count, pending reprojection.
    directory: PathBuf,
    /// The individual corrections.
    prepared: PathBuf,
}

impl TransactionStore {
    /// Where the former layout nested the prepared corrections.
    const LEGACY_PREPARED: &str = "prepared";
    const CONTENT: &str = "content";
    const ENTRY_COUNT: &str = "entry_count";
    const REPROJECTION_REQUIRED: &str = "reprojection_required";
    const DELETIONS_REQUIRED: &str = "deletions_required";
    const FILE_PATH: &str = "path";
    const BEFORE: &str = "before.sha256";
    const AFTER: &str = "after.sha256";
    const PATCH: &str = "patch";
    const VERSIONING: &str = "versioning";

    /// Rejects invalid or duplicate destinations before persistence.
    pub(crate) fn validate_changes(&self, changes: &[PlannedChange]) -> Result<(), Box<dyn Error>> {
        let mut paths = BTreeSet::new();

        for entry in changes {
            self.validate_destination(entry.path())?;

            if !paths.insert(entry.path()) {
                return Err(format!(
                    "multiple transaction entries for {}",
                    entry.path().display()
                )
                .into());
            }
        }

        Ok(())
    }

    pub(crate) fn root(&self) -> &Path {
        &self.root
    }

    /// `transactions` and `prepared` are relative to `root`, the directory
    /// against which every destination is resolved.
    pub(crate) fn new(root: &Path, transactions: &Path, prepared: &Path) -> Self {
        Self {
            root: root.to_path_buf(),
            directory: root.join(transactions),
            prepared: root.join(prepared),
        }
    }

    fn marker_exists(&self, name: &str) -> io::Result<bool> {
        self.validate_storage()?;

        let path = self.directory.join(name);

        match fs::symlink_metadata(&path) {
            Ok(metadata) if metadata.file_type().is_file() && metadata.len() == 0 => Ok(true),
            Ok(_) => Err(io::Error::other(format!(
                "invalid transaction marker: {}",
                path.display()
            ))),
            Err(error) if error.kind() == ErrorKind::NotFound => Ok(false),
            Err(error) => Err(error),
        }
    }

    fn record_marker(&self, name: &str) -> io::Result<()> {
        self.create_directories(&self.directory)?;

        let path = self.directory.join(name);

        match File::create_new(&path) {
            Ok(file) => file.sync_all()?,
            Err(error) if error.kind() == ErrorKind::AlreadyExists => {
                if !self.marker_exists(name)? {
                    return Err(io::Error::other(format!(
                        "transaction marker disappeared: {}",
                        path.display()
                    )));
                }

                File::open(&path)?.sync_all()?;
            }
            Err(error) => return Err(error),
        }

        durable_filesystem::sync_directory(&self.directory)
    }

    pub(crate) fn reprojection_required(&self) -> io::Result<bool> {
        self.marker_exists(Self::REPROJECTION_REQUIRED)
    }

    pub(crate) fn require_reprojection(&self) -> io::Result<()> {
        self.record_marker(Self::REPROJECTION_REQUIRED)
    }

    pub(crate) fn finish_reprojection(&self) -> io::Result<()> {
        if self.phase()?.is_some() {
            return Err(io::Error::other(
                "cannot finish reprojection during an active transaction",
            ));
        }

        if self.reprojection_required()? {
            durable_filesystem::remove_file_if_present(
                &self.directory.join(Self::REPROJECTION_REQUIRED),
            )?;
            durable_filesystem::sync_directory(&self.directory)?;
        }

        self.close()
    }

    pub(crate) fn deletions_required(&self) -> io::Result<bool> {
        self.marker_exists(Self::DELETIONS_REQUIRED)
    }

    pub(crate) fn require_deletions(&self) -> io::Result<()> {
        self.record_marker(Self::DELETIONS_REQUIRED)
    }

    pub(crate) fn finish_deletions(&self) -> io::Result<()> {
        if self.phase()?.is_some() {
            return Err(io::Error::other(
                "cannot finish deletions during an active transaction",
            ));
        }

        if self.deletions_required()? {
            durable_filesystem::remove_file_if_present(
                &self.directory.join(Self::DELETIONS_REQUIRED),
            )?;
            durable_filesystem::sync_directory(&self.directory)?;
        }

        self.close()
    }

    fn prepared(&self) -> &Path {
        &self.prepared
    }

    /// The prepared content belongs to the persisted entry and remains
    /// recoverable until the transaction authorizes its removal.
    pub(crate) fn prepared_content(&self, number: usize) -> io::Result<PathBuf> {
        Ok(self.existing_entry_directory(number)?.join(Self::CONTENT))
    }

    /// The directory of the persisted entry `number`, once it is checked.
    fn existing_entry_directory(&self, number: usize) -> io::Result<PathBuf> {
        self.validate_storage()?;

        let prepared = self.prepared();
        Self::validate_directory(prepared)?;

        let directory = self.entry_directory(number);
        Self::validate_directory(&directory)?;

        Ok(directory)
    }

    fn entry_directory(&self, number: usize) -> PathBuf {
        self.prepared().join(format!("{number:06}"))
    }

    /// The most advanced recorded phase, several markers possibly remaining
    /// after an interruption.
    pub(crate) fn phase(&self) -> io::Result<Option<TransactionPhase>> {
        self.validate_storage()?;

        match fs::symlink_metadata(self.directory.join(Self::LEGACY_PREPARED)) {
            Ok(_) => {
                return Err(io::Error::other(
                    "previous transaction storage layout detected; complete recovery with the Standardizer version that created it",
                ));
            }
            Err(error) if error.kind() == ErrorKind::NotFound => {}
            Err(error) => return Err(error),
        }

        self.inspect_global_data()?;

        let mut latest = None;

        for phase in TransactionPhase::ALL.into_iter().rev() {
            if self.marker_exists(phase.marker())? && latest.is_none() {
                latest = Some(phase);
            }
        }

        Ok(latest)
    }

    /// Rejects foreign data in the global transaction directory before replay.
    fn inspect_global_data(&self) -> io::Result<()> {
        let entries = match fs::read_dir(&self.directory) {
            Ok(entries) => entries,
            Err(error) if error.kind() == ErrorKind::NotFound => return Ok(()),
            Err(error) => return Err(error),
        };

        for entry in entries {
            let entry = entry?;
            let name = entry.file_name();
            let allowed = name.to_str().is_some_and(|name| {
                matches!(name, Self::ENTRY_COUNT | Self::REPROJECTION_REQUIRED | Self::DELETIONS_REQUIRED)
                    || TransactionPhase::ALL.iter().any(|phase| phase.marker() == name)
            });

            if !allowed || !entry.file_type()?.is_file() {
                return Err(io::Error::other(format!(
                    "unexpected transaction data: {}",
                    entry.path().display()
                )));
            }
        }

        Ok(())
    }

    /// Records `phase` durably before removing the markers of earlier phases.
    pub(crate) fn advance(&self, phase: TransactionPhase) -> io::Result<()> {
        self.record_marker(phase.marker())?;

        let mut obsolete = phase.earlier().peekable();

        if obsolete.peek().is_some() {
            let worker = CleanupWorker::start();

            for earlier in obsolete {
                worker.remove(self.directory.join(earlier.marker()));
            }

            worker.finish()?;
        }

        durable_filesystem::sync_directory(&self.directory)
    }

    pub(crate) fn persist(&self, changes: Vec<PlannedChange>) -> Result<(), Box<dyn Error>> {
        let prepared = self.prepared();

        self.create_directories(prepared)?;

        let count = changes.len();

        for (number, change) in changes.into_iter().enumerate() {
            let entry = TransactionEntry::from_change(&change);
            let patch = BinaryPatch::between(
                change.before().unwrap_or_default(),
                change.after().unwrap_or_default(),
            );

            drop(change);

            let directory = self.entry_directory(number);

            fs::create_dir(&directory)?;

            for (name, content) in [
                (Self::FILE_PATH, Self::path_bytes(entry.path())?),
                (
                    Self::BEFORE,
                    ContentDigest::encode(entry.before()).into_bytes(),
                ),
                (
                    Self::AFTER,
                    ContentDigest::encode(entry.after()).into_bytes(),
                ),
                (Self::VERSIONING, entry.versioning().to_vec()),
            ] {
                let mut file = File::create_new(directory.join(name))?;

                file.write_all(&content)?;
                file.sync_all()?;
            }

            let mut file = File::create_new(directory.join(Self::PATCH))?;

            patch.write_to(&mut file)?;
            file.sync_all()?;

            durable_filesystem::sync_directory(&directory)?;
        }

        durable_filesystem::sync_directory(prepared)?;

        let mut count_file = File::create_new(self.directory.join(Self::ENTRY_COUNT))?;

        write!(count_file, "{count}")?;
        count_file.sync_all()?;
        durable_filesystem::sync_directory(&self.directory)?;

        Ok(())
    }

    /// Fails on incomplete or unreadable data rather than applying part of it.
    pub(crate) fn load(&self) -> Result<Vec<TransactionEntry>, Box<dyn Error>> {
        let mut directories = self.entry_directories()?;
        directories.sort();
        Self::inspect_entries(directories.clone())?;

        let count_path = self.directory.join(Self::ENTRY_COUNT);

        if !fs::symlink_metadata(&count_path)
            .map_err(|error| format!("incomplete or corrupted transaction data: {error}"))?
            .file_type()
            .is_file()
        {
            return Err("incomplete or corrupted transaction data: invalid entry count".into());
        }

        let expected = fs::read_to_string(&count_path)?
            .parse::<usize>()
            .map_err(|error| format!("incomplete or corrupted transaction data: {error}"))?;

        if expected == 0 || directories.len() != expected {
            return Err(format!(
                "incomplete or corrupted transaction data: expected {} entries, found {}",
                expected,
                directories.len()
            )
            .into());
        }

        for (number, directory) in directories.iter().enumerate() {
            if directory != &self.entry_directory(number) {
                return Err(format!(
                    "incomplete or corrupted transaction data: invalid entry {}",
                    directory.display()
                )
                .into());
            }
        }

        let entries = directories
            .iter()
            .map(|directory| {
                self.load_entry(directory).map_err(|error| {
                    format!(
                        "incomplete or corrupted transaction data in {}: {error}",
                        directory.display()
                    )
                    .into()
                })
            })
            .collect::<Result<Vec<_>, Box<dyn Error>>>()?;

        let mut paths = BTreeSet::new();

        for entry in &entries {
            if !paths.insert(entry.path()) {
                return Err(format!(
                    "incomplete or corrupted transaction data: duplicate path {}",
                    entry.path().display()
                )
                .into());
            }
        }

        Ok(entries)
    }

    /// Completes the durable transaction lifecycle.
    pub(crate) fn finalize(&self) -> io::Result<()> {
        self.advance(TransactionPhase::VersioningUpdated)?;
        self.complete_cleanup()
    }

    /// Completes cleanup after versioning has succeeded.
    pub(crate) fn complete_cleanup(&self) -> io::Result<()> {
        self.advance(TransactionPhase::TransactionCompleted)?;
        self.clean()
    }

    /// Removes transaction data before removing its final marker.
    pub(crate) fn clean(&self) -> io::Result<()> {
        self.clean_entries()?;
        self.close()
    }

    /// Removes entry data only when the recorded phase permits it. All entry
    /// data is inspected before the bounded cleanup queue is fed.
    fn clean_entries(&self) -> io::Result<()> {
        if let Some(phase) = self.phase()?
            && !phase.modified_nothing()
            && !phase.is_completed()
        {
            return Err(io::Error::other(
                "cannot clean entries during an incomplete transaction",
            ));
        }

        let directories = self.entry_directories()?;
        if self.phase()?.is_none()
            && (!directories.is_empty() || self.directory.join(Self::ENTRY_COUNT).try_exists()?)
        {
            return Err(io::Error::other("transaction data without a phase"));
        }

        if directories.is_empty() {
            return Ok(());
        }

        let entries = Self::inspect_entries(directories)?;

        let worker = CleanupWorker::start();

        for (directory, files) in entries {
            for file in files {
                worker.remove(file);
            }

            worker.remove(directory);
        }

        worker.finish()
    }

    /// Inspects all entry names and types before publication or cleanup.
    fn inspect_entries(directories: Vec<PathBuf>) -> io::Result<Vec<(PathBuf, Vec<PathBuf>)>> {
        let allowed = [
            Self::CONTENT,
            Self::FILE_PATH,
            Self::BEFORE,
            Self::AFTER,
            Self::PATCH,
            Self::VERSIONING,
        ];

        // Complete the inspection before authorizing any removal.
        let mut entries = Vec::with_capacity(directories.len());

        for directory in directories {
            Self::validate_directory(&directory)?;

            let mut files = Vec::new();

            for file in fs::read_dir(&directory)? {
                let file = file?;
                let name = file.file_name();

                if !file.file_type()?.is_file()
                    || !name.to_str().is_some_and(|name| allowed.contains(&name))
                {
                    return Err(io::Error::other(format!(
                        "unexpected transaction data: {}",
                        file.path().display()
                    )));
                }

                files.push(file.path());
            }

            entries.push((directory, files));
        }

        Ok(entries)
    }

    /// Ends the transaction: its data is gone, the last marker is removed last,
    /// then the directories left empty.
    fn close(&self) -> io::Result<()> {
        self.validate_storage()?;

        let prepared = self.prepared();

        if prepared.try_exists()? {
            durable_filesystem::sync_directory(prepared)?;
            fs::remove_dir(prepared)?;

            if let Some(parent) = prepared.parent() {
                durable_filesystem::sync_directory(parent)?;
            }
        }

        if !self.directory.try_exists()? {
            return Ok(());
        }

        durable_filesystem::sync_directory(&self.directory)?;

        let last = self.phase()?;
        let pending = self.reprojection_required()? | self.deletions_required()?;

        durable_filesystem::remove_file_if_present(&self.directory.join(Self::ENTRY_COUNT))?;

        for phase in TransactionPhase::ALL {
            if Some(phase) != last {
                durable_filesystem::remove_file_if_present(&self.directory.join(phase.marker()))?;
            }
        }

        durable_filesystem::sync_directory(&self.directory)?;

        if let Some(phase) = last {
            durable_filesystem::remove_file_if_present(&self.directory.join(phase.marker()))?;
            durable_filesystem::sync_directory(&self.directory)?;
        }

        if pending {
            return Ok(());
        }

        // Data the store does not own is left where it is: the directory then
        // stays, and so does its parent.
        if Self::remove_empty_directory(&self.directory)?
            && let Some(parent) = self.directory.parent()
            && parent != self.root
        {
            Self::remove_empty_directory(parent)?;
        }

        Ok(())
    }

    /// Removes `directory` if it is empty. Returns whether it is gone.
    fn remove_empty_directory(directory: &Path) -> io::Result<bool> {
        match fs::remove_dir(directory) {
            Ok(()) => {}
            Err(error) if error.kind() == ErrorKind::NotFound => return Ok(true),
            Err(error) if error.kind() == ErrorKind::DirectoryNotEmpty => return Ok(false),
            Err(error) => return Err(error),
        }

        if let Some(parent) = directory.parent() {
            durable_filesystem::sync_directory(parent)?;
        }

        Ok(true)
    }

    fn entry_directories(&self) -> io::Result<Vec<PathBuf>> {
        self.validate_storage()?;

        let prepared = self.prepared();

        match fs::symlink_metadata(prepared) {
            Ok(metadata) if metadata.file_type().is_dir() => {}
            Ok(_) => {
                return Err(io::Error::other("invalid prepared transaction directory"));
            }
            Err(error) if error.kind() == ErrorKind::NotFound => {
                return Ok(Vec::new());
            }
            Err(error) => return Err(error),
        }

        fs::read_dir(prepared)?
            .map(|entry| {
                let entry = entry?;

                if !entry.file_type()?.is_dir() {
                    return Err(io::Error::other(format!(
                        "invalid transaction entry: {}",
                        entry.path().display()
                    )));
                }

                let name = entry.file_name();

                let number = name
                    .to_str()
                    .and_then(|name| name.parse::<usize>().ok())
                    .ok_or_else(|| {
                        io::Error::other(format!(
                            "invalid transaction entry number: {}",
                            entry.path().display()
                        ))
                    })?;

                if name != format!("{number:06}").as_str() {
                    return Err(io::Error::other(format!(
                        "non-canonical transaction entry: {}",
                        entry.path().display()
                    )));
                }

                Ok(entry.path())
            })
            .collect()
    }

    /// A destination is a relative path that stays below the root and outside
    /// the storage of the transaction, whatever the case of its names. What
    /// else it may not target is for the host to decide.
    fn validate_destination(&self, path: &Path) -> Result<(), Box<dyn Error>> {
        if path.as_os_str().is_empty()
            || !path
                .components()
                .all(|component| matches!(component, Component::Normal(_)))
        {
            return Err("invalid transaction destination".into());
        }

        let inside = |storage: &Path| {
            let Ok(storage) = storage.strip_prefix(&self.root) else {
                return false;
            };
            let mut components = path.components();

            storage.components().all(|expected| {
                components.next().is_some_and(|actual| {
                    actual
                        .as_os_str()
                        .eq_ignore_ascii_case(expected.as_os_str())
                })
            })
        };

        if inside(&self.directory) || inside(&self.prepared) {
            return Err(format!(
                "transaction destination targets transaction storage: {}",
                path.display()
            )
            .into());
        }

        Ok(())
    }

    fn read_data(directory: &Path, name: &str) -> io::Result<Vec<u8>> {
        let path = directory.join(name);

        if !fs::symlink_metadata(&path)?.file_type().is_file() {
            return Err(io::Error::other(format!(
                "invalid transaction data: {}",
                path.display()
            )));
        }

        fs::read(path)
    }

    fn open_patch(directory: &Path) -> io::Result<(BufReader<File>, u64)> {
        let path = directory.join(Self::PATCH);

        if !fs::symlink_metadata(&path)?.file_type().is_file() {
            return Err(io::Error::other(format!(
                "invalid transaction patch: {}",
                path.display()
            )));
        }

        let file = File::open(path)?;
        let metadata = file.metadata()?;

        if !metadata.is_file() {
            return Err(io::Error::other("invalid transaction patch"));
        }

        Ok((BufReader::new(file), metadata.len()))
    }

    fn read_patch(directory: &Path) -> Result<BinaryPatch, Box<dyn Error>> {
        let (mut reader, length) = Self::open_patch(directory)?;

        Ok(BinaryPatch::read_from(&mut reader, length)?)
    }

    fn validate_patch(directory: &Path) -> io::Result<()> {
        let (mut reader, length) = Self::open_patch(directory)?;

        BinaryPatch::validate_from(&mut reader, length)
    }

    pub(crate) fn load_patch(&self, number: usize) -> Result<BinaryPatch, Box<dyn Error>> {
        Self::read_patch(&self.existing_entry_directory(number)?)
    }

    fn load_entry(&self, directory: &Path) -> Result<TransactionEntry, Box<dyn Error>> {
        let read = |name: &str| Self::read_data(directory, name);
        let digest = |name: &str| -> Result<Option<ContentDigest>, Box<dyn Error>> {
            Ok(ContentDigest::decode(std::str::from_utf8(&read(name)?)?)
                .ok_or_else(|| format!("invalid {name}"))?)
        };

        let path = Self::path_from(read(Self::FILE_PATH)?)?;

        self.validate_destination(&path)?;

        // Validate every persisted patch before any publication,
        // without allocating its inserted content.
        Self::validate_patch(directory)?;

        Ok(TransactionEntry::new(
            path,
            digest(Self::BEFORE)?,
            digest(Self::AFTER)?,
            read(Self::VERSIONING)?,
        ))
    }

    /// Creates the missing directories below the root and records them durably.
    fn create_directories(&self, directory: &Path) -> io::Result<()> {
        if directory == self.root {
            return Self::validate_directory(directory);
        }

        let parent = directory
            .parent()
            .ok_or_else(|| io::Error::other("invalid transaction directory"))?;

        self.create_directories(parent)?;

        match fs::symlink_metadata(directory) {
            Ok(metadata) => {
                if !metadata.file_type().is_dir() {
                    return Err(io::Error::other(format!(
                        "invalid transaction directory: {}",
                        directory.display()
                    )));
                }

                return Ok(());
            }
            Err(error) if error.kind() == ErrorKind::NotFound => {}
            Err(error) => return Err(error),
        }

        match fs::create_dir(directory) {
            Ok(()) => {}
            Err(error) if error.kind() == ErrorKind::AlreadyExists => {}
            Err(error) => return Err(error),
        }

        Self::validate_directory(directory)?;
        durable_filesystem::sync_directory(parent)
    }

    fn validate_directory(directory: &Path) -> io::Result<()> {
        if !fs::symlink_metadata(directory)?.file_type().is_dir() {
            return Err(io::Error::other(format!(
                "invalid transaction directory: {}",
                directory.display()
            )));
        }

        Ok(())
    }

    fn validate_storage(&self) -> io::Result<()> {
        Self::validate_directory(&self.root)?;

        for directory in [self.directory.as_path(), self.prepared()] {
            let relative = directory
                .strip_prefix(&self.root)
                .map_err(io::Error::other)?;

            let mut current = self.root.clone();

            for component in relative.components() {
                current.push(component);

                match fs::symlink_metadata(&current) {
                    Ok(metadata) if metadata.file_type().is_dir() => {}
                    Ok(_) => {
                        return Err(io::Error::other(format!(
                            "invalid transaction directory: {}",
                            current.display()
                        )));
                    }
                    Err(error) if error.kind() == ErrorKind::NotFound => {
                        break;
                    }
                    Err(error) => return Err(error),
                }
            }
        }

        Ok(())
    }

    #[cfg(unix)]
    fn path_bytes(path: &Path) -> Result<Vec<u8>, Box<dyn Error>> {
        use std::os::unix::ffi::OsStrExt;

        Ok(path.as_os_str().as_bytes().to_vec())
    }

    #[cfg(not(unix))]
    fn path_bytes(path: &Path) -> Result<Vec<u8>, Box<dyn Error>> {
        Ok(path
            .to_str()
            .ok_or("a path is not valid Unicode")?
            .as_bytes()
            .to_vec())
    }

    #[cfg(unix)]
    fn path_from(bytes: Vec<u8>) -> Result<PathBuf, Box<dyn Error>> {
        use std::{ffi::OsString, os::unix::ffi::OsStringExt};

        Ok(PathBuf::from(OsString::from_vec(bytes)))
    }

    #[cfg(not(unix))]
    fn path_from(bytes: Vec<u8>) -> Result<PathBuf, Box<dyn Error>> {
        Ok(PathBuf::from(String::from_utf8(bytes)?))
    }
}
