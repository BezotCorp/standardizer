use std::{env, error::Error, fs, path::PathBuf, process::Command};

#[test]
fn developer_automatically_stages_isolated_deletion() -> Result<(), Box<dyn Error>> {
    let mut preparation = Command::new("standardizer-prepare-test-repository");

    for (key, _) in env::vars_os() {
        if key.to_string_lossy().starts_with("GIT_") {
            preparation.env_remove(key);
        }
    }

    let preparation = preparation.arg("deletion-unstaged").output()?;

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
        let preserved = root.join("other.rs");
        let preserved_before = fs::read(&preserved)?;

        assert!(!deleted.exists());

        let status_before = command("git")
            .args(["status", "--porcelain=v1", "--untracked-files=all"])
            .output()?;

        assert!(status_before.status.success());
        assert_eq!(
            String::from_utf8(status_before.stdout.clone())?.trim_end(),
            " D example.rs"
        );

        let deleted_index_before = command("git")
            .args(["ls-files", "--stage", "--", "example.rs"])
            .output()?;

        assert!(deleted_index_before.status.success());
        assert!(!deleted_index_before.stdout.is_empty());

        let preserved_index_before = command("git")
            .args(["ls-files", "--stage", "--", "other.rs"])
            .output()?;

        assert!(preserved_index_before.status.success());
        assert!(!preserved_index_before.stdout.is_empty());

        let head_before = command("git").args(["rev-parse", "HEAD"]).output()?;

        assert!(head_before.status.success());

        let output = command(env!("CARGO_BIN_EXE_standardizer"))
            .arg("fix")
            .output()?;

        assert!(
            output.status.success(),
            "{}\n{}",
            String::from_utf8_lossy(&output.stdout),
            String::from_utf8_lossy(&output.stderr)
        );

        assert!(!deleted.exists(), "Deleted file was unexpectedly restored");

        assert_eq!(
            fs::read(&preserved)?,
            preserved_before,
            "Unrelated file was modified"
        );

        let deleted_index_after = command("git")
            .args(["ls-files", "--stage", "--", "example.rs"])
            .output()?;

        assert!(deleted_index_after.status.success());
        assert!(deleted_index_after.stdout.is_empty());

        let preserved_index_after = command("git")
            .args(["ls-files", "--stage", "--", "other.rs"])
            .output()?;

        assert!(preserved_index_after.status.success());
        assert_eq!(preserved_index_after.stdout, preserved_index_before.stdout);

        let head_after = command("git").args(["rev-parse", "HEAD"]).output()?;

        assert!(head_after.status.success());
        assert_eq!(head_after.stdout, head_before.stdout);

        let status_after = command("git")
            .args(["status", "--porcelain=v1", "--untracked-files=all"])
            .output()?;

        assert!(status_after.status.success());
        assert_eq!(
            String::from_utf8(status_after.stdout)?.trim_end(),
            "D  example.rs"
        );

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
