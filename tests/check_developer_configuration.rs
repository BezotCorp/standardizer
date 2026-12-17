use std::{env, error::Error, fs, path::PathBuf, process::Command};

#[test]
fn developer_checks_without_untracking_personal_configuration() -> Result<(), Box<dyn Error>> {
    let mut preparation = Command::new("standardizer-prepare-test-repository");

    for (key, _) in env::vars_os() {
        if key.to_string_lossy().starts_with("GIT_") {
            preparation.env_remove(key);
        }
    }

    let preparation = preparation
        .arg("configuration-tracked-developer")
        .output()?;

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

        let path = root.join(".standardizer/dev.json");
        fs::write(&path, r#"{"versioning":{"automatic_deletions":"never"}}"#)?;
        let staged = command("git")
            .args(["add", "--force", "--", ".standardizer/dev.json"])
            .output()?;
        assert!(
            staged.status.success(),
            "{}",
            String::from_utf8_lossy(&staged.stderr)
        );
        let before = fs::read(&path)?;

        let index_before = command("git")
            .args(["ls-files", "--stage", "-z"])
            .output()?;

        assert!(index_before.status.success());

        let tracked = command("git")
            .args(["show", ":.standardizer/dev.json"])
            .output()?;

        assert!(tracked.status.success());
        assert_eq!(tracked.stdout, before);

        let exclusions = root.join(".git/info/exclude");
        let exclusions_before = fs::read(&exclusions)?;

        let status_before = command("git")
            .args(["status", "--porcelain=v1", "--untracked-files=all"])
            .output()?;

        assert!(status_before.status.success());

        let output = command(env!("CARGO_BIN_EXE_standardizer"))
            .arg("check")
            .output()?;

        assert!(!output.status.success());

        assert!(
            String::from_utf8_lossy(&output.stderr).contains("conformance failed"),
            "{}\n{}",
            String::from_utf8_lossy(&output.stdout),
            String::from_utf8_lossy(&output.stderr)
        );

        assert_eq!(fs::read(&path)?, before);
        assert_eq!(fs::read(&exclusions)?, exclusions_before);

        let index_after = command("git")
            .args(["ls-files", "--stage", "-z"])
            .output()?;

        assert!(index_after.status.success());
        assert_eq!(index_after.stdout, index_before.stdout);

        let status_after = command("git")
            .args(["status", "--porcelain=v1", "--untracked-files=all"])
            .output()?;

        assert!(status_after.status.success());
        assert_eq!(status_after.stdout, status_before.stdout);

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
