use std::{error::Error, fs, io, path::Path};

use crate::{
    configuration::StandardizerDirectory,
    goals::conformance_goal::ConformancePipeline,
    tools::Biome,
    transactions::{Transaction, TransactionStore},
    versioning_system::{GitRepository, GitTransactionHost},
};

/// Recovery as run by `resume`, and by `fix` before it starts.
pub(crate) struct Recovery;

impl Recovery {
    pub(crate) fn run() -> Result<(), Box<dyn Error>> {
        let repository = GitRepository::discover()?;
        repository.fix_lock()?;

        eprintln!("standardizer: do not modify the repository while `resume` is running");

        if !Self::recover(&repository)? {
            eprintln!("standardizer: evaluating recovered files again");

            if !ConformancePipeline::correct(&repository)? {
                return Err("conformance failed after recovery".into());
            }
        }

        Ok(())
    }

    /// The caller holds the correction lock.
    pub(crate) fn recover(repository: &GitRepository) -> Result<bool, Box<dyn Error>> {
        let storage = [
            Path::new(TransactionStore::PATH),
            Path::new(TransactionStore::PREPARED_PATH),
        ];

        // Neither the transaction markers nor the prepared entries
        // may originate from another working copy.
        let mut tracked_storage = false;

        for directory in storage {
            tracked_storage |= repository.tracks(directory)?;
        }

        if tracked_storage {
            StandardizerDirectory::ensure_excluded(repository)?;

            // Validate both locations before removing either one.
            for directory in storage {
                let path = repository.root().join(directory);

                match fs::symlink_metadata(&path) {
                    Ok(metadata) => {
                        if !metadata.file_type().is_dir()
                            || !repository.contains_directory(directory)?
                        {
                            return Err(
                                format!("invalid transaction storage: {}", path.display()).into()
                            );
                        }
                    }
                    Err(error) if error.kind() == io::ErrorKind::NotFound => {}
                    Err(error) => return Err(error.into()),
                }
            }

            for directory in storage {
                let path = repository.root().join(directory);

                match fs::remove_dir_all(&path) {
                    Ok(()) => {
                        if let Some(parent) = path.parent() {
                            TransactionStore::sync_directory(parent)?;
                        }
                    }
                    Err(error) if error.kind() == io::ErrorKind::NotFound => {}
                    Err(error) => return Err(error.into()),
                }
            }

            let store = TransactionStore::new(repository.root());
            store.require_reprojection()?;

            for directory in storage {
                if repository.tracks(directory)? {
                    repository.untrack(directory)?;
                }
            }

            eprintln!("standardizer: discarded transaction storage originating from Git");

            return Ok(false);
        }

        let host = GitTransactionHost::new(repository, Biome::validate);
        let corrected = Transaction::recover(repository.root(), &host)?;

        Ok(corrected && !host.rejected() && !host.diverged())
    }
}
