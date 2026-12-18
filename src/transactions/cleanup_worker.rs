use std::{
    fs,
    io::{self, ErrorKind},
    path::PathBuf,
    sync::mpsc::{self, SyncSender},
    thread::{self, JoinHandle},
};

/// A secondary thread removing exactly the files and directories the engine
/// designates, in order. It decides nothing about the transaction.
pub(crate) struct CleanupWorker {
    sender: SyncSender<PathBuf>,
    thread: JoinHandle<io::Result<()>>,
}

impl CleanupWorker {
    const PENDING: usize = 64;

    pub(crate) fn start() -> Self {
        let (sender, receiver) = mpsc::sync_channel::<PathBuf>(Self::PENDING);
        let thread = thread::spawn(move || {
            for path in receiver {
                let metadata = match fs::symlink_metadata(&path) {
                    Ok(metadata) => metadata,
                    Err(error) if error.kind() == ErrorKind::NotFound => {
                        continue;
                    }
                    Err(error) => return Err(error),
                };

                let removal = if metadata.file_type().is_dir() {
                    crate::transactions::TransactionStore::sync_directory(&path)?;
                    fs::remove_dir(&path)
                } else {
                    fs::remove_file(&path)
                };

                match removal {
                    Ok(()) => {
                        if metadata.file_type().is_dir()
                            && let Some(parent) = path.parent()
                        {
                            crate::transactions::TransactionStore::sync_directory(parent)?;
                        }
                    }
                    Err(error) if error.kind() == ErrorKind::NotFound => {}
                    Err(error) => return Err(error),
                }
            }

            Ok(())
        });

        Self { sender, thread }
    }

    pub(crate) fn remove(&self, path: PathBuf) {
        // The worker only stops early on an error, reported by `finish`.
        let _ = self.sender.send(path);
    }

    /// Waits until every designated element is removed.
    pub(crate) fn finish(self) -> io::Result<()> {
        drop(self.sender);

        self.thread
            .join()
            .map_err(|_| io::Error::other("the cleanup thread panicked"))?
    }
}
