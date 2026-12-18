use std::{env, error::Error, fs, path::PathBuf, process::Command};

#[test]
fn developer_removes_committed_personal_configuration() -> Result<(), Box<dyn Error>> {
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

        let settings: serde_json::Value = serde_json::from_slice(&before)?;

        assert_eq!(settings["versioning"]["automatic_deletions"], "never");

        let commit = command("git")
            .args(["commit", "--quiet", "-m", "chore: commit prepared fixtures"])
            .output()?;

        assert!(
            commit.status.success(),
            "{}",
            String::from_utf8_lossy(&commit.stderr)
        );

        let committed = command("git")
            .args(["show", "HEAD:.standardizer/dev.json"])
            .output()?;

        assert!(committed.status.success());
        assert_eq!(committed.stdout, before);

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

        assert_eq!(fs::read(&path)?, before);

        let index = command("git")
            .args(["ls-files", "--stage", "--", ".standardizer/dev.json"])
            .output()?;

        assert!(index.status.success());
        assert!(index.stdout.is_empty());

        let staged = command("git")
            .args([
                "diff",
                "--cached",
                "--name-status",
                "--no-renames",
                "--",
                ".standardizer/dev.json",
            ])
            .output()?;

        assert!(staged.status.success());
        assert_eq!(
            String::from_utf8(staged.stdout)?.trim_end(),
            "D\t.standardizer/dev.json"
        );

        let ignored = command("git")
            .args(["check-ignore", "--", ".standardizer/dev.json"])
            .output()?;

        assert!(ignored.status.success());

        let head_after = command("git").args(["rev-parse", "HEAD"]).output()?;

        assert!(head_after.status.success());
        assert_eq!(head_after.stdout, head_before.stdout);

        let committed_after = command("git")
            .args(["show", "HEAD:.standardizer/dev.json"])
            .output()?;

        assert!(committed_after.status.success());
        assert_eq!(committed_after.stdout, before);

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
