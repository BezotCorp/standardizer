use std::{env, error::Error, fs, path::PathBuf, process::Command};

#[test]
fn developer_tracks_remaining_file_before_automatic_deletion() -> Result<(), Box<dyn Error>> {
    let mut preparation = Command::new("standardizer-prepare-test-repository");

    for (key, _) in env::vars_os() {
        if key.to_string_lossy().starts_with("GIT_") {
            preparation.env_remove(key);
        }
    }

    let preparation = preparation.arg("deletion-with-untracked").output()?;

    assert!(
        preparation.status.success(),
        "{}",
        String::from_utf8_lossy(&preparation.stderr)
    );

    let root = PathBuf::from(String::from_utf8(preparation.stdout)?.trim());

    assert_eq!(
        root.canonicalize()?.parent(),
        Some(env::temp_dir().canonicalize()?.as_path())
    );

    assert!(
        root.file_name()
            .and_then(|name| name.to_str())
            .is_some_and(|name| name.starts_with("standardizer-test-"))
    );

    assert!(root.join(".git").is_dir());

    let result = std::panic::catch_unwind(|| -> Result<(), Box<dyn Error>> {
        let command = |executable: &str| {
            let mut command = Command::new(executable);
            command.current_dir(&root);

            for (key, _) in env::vars_os() {
                if key.to_string_lossy().starts_with("GIT_") {
                    command.env_remove(key);
                }
            }

            command.env("GIT_CONFIG_NOSYSTEM", "1");
            command.env("GIT_CONFIG_GLOBAL", root.join(".git/test-global-config"));
            command.env("LC_ALL", "C");

            command
        };

        let deleted = root.join("example.rs");
        let remaining = root.join("untracked.rs");

        assert!(!deleted.exists());

        let remaining_before = fs::read(&remaining)?;

        let status_before = command("git")
            .args(["status", "--porcelain=v1", "--untracked-files=all"])
            .output()?;

        assert!(status_before.status.success());

        let status = String::from_utf8(status_before.stdout.clone())?;

        assert!(status.lines().any(|line| line == " D example.rs"));
        assert!(status.lines().any(|line| line == "?? untracked.rs"));

        let index_before = command("git").args(["ls-files", "--stage"]).output()?;

        assert!(index_before.status.success());

        let first = command(env!("CARGO_BIN_EXE_standardizer"))
            .arg("fix")
            .output()?;

        assert!(
            first.status.success(),
            "{}\n{}",
            String::from_utf8_lossy(&first.stdout),
            String::from_utf8_lossy(&first.stderr)
        );

        assert!(!deleted.exists());
        assert_eq!(fs::read(&remaining)?, remaining_before);

        let index_after = command("git").args(["ls-files", "--stage"]).output()?;

        assert!(index_after.status.success());
        assert_eq!(index_after.stdout, index_before.stdout);

        let status_after = command("git")
            .args(["status", "--porcelain=v1", "--untracked-files=all"])
            .output()?;

        assert!(status_after.status.success());
        assert_eq!(status_after.stdout, status_before.stdout);

        // The developer completes the file selection.
        let add = command("git")
            .args(["add", "--", "untracked.rs"])
            .output()?;

        assert!(
            add.status.success(),
            "{}",
            String::from_utf8_lossy(&add.stderr)
        );

        let unstaged_before = command("git")
            .args(["diff", "--name-status", "--no-renames"])
            .output()?;

        assert!(unstaged_before.status.success());
        assert_eq!(
            String::from_utf8(unstaged_before.stdout)?.trim_end(),
            "D\texample.rs"
        );

        let second = command(env!("CARGO_BIN_EXE_standardizer"))
            .arg("fix")
            .output()?;

        assert!(
            second.status.success(),
            "{}\n{}",
            String::from_utf8_lossy(&second.stdout),
            String::from_utf8_lossy(&second.stderr)
        );

        assert!(!deleted.exists());

        let deleted_index = command("git")
            .args(["ls-files", "--stage", "--", "example.rs"])
            .output()?;

        assert!(deleted_index.status.success());
        assert!(deleted_index.stdout.is_empty());

        let staged = command("git")
            .args(["diff", "--cached", "--name-status", "--no-renames"])
            .output()?;

        assert!(staged.status.success());

        let staged = String::from_utf8(staged.stdout)?;

        assert!(staged.lines().any(|line| line == "D\texample.rs"));
        assert!(staged.lines().any(|line| line == "A\tuntracked.rs"));

        let unstaged_after = command("git")
            .args(["diff", "--name-status", "--no-renames"])
            .output()?;

        assert!(unstaged_after.status.success());
        assert!(unstaged_after.stdout.is_empty());

        let remaining_index = command("git").args(["show", ":untracked.rs"]).output()?;

        assert!(remaining_index.status.success());
        assert_eq!(remaining_index.stdout, fs::read(&remaining)?);

        Ok(())
    });

    let cleanup = fs::remove_dir_all(&root);

    match result {
        Ok(result) => {
            cleanup?;
            result
        }
        Err(payload) => {
            if let Err(error) = cleanup {
                eprintln!("Repository cleanup failed: {error}");
            }

            std::panic::resume_unwind(payload)
        }
    }
}
