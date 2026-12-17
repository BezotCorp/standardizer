use std::{env, error::Error, fs, path::PathBuf, process::Command};

#[test]
fn developer_respects_personal_deletion_policy() -> Result<(), Box<dyn Error>> {
    let mut preparation = Command::new("standardizer-prepare-test-repository");

    for (key, _) in env::vars_os() {
        if key.to_string_lossy().starts_with("GIT_") {
            preparation.env_remove(key);
        }
    }

    let preparation = preparation.arg("configuration-developer").output()?;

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

        let configuration = root.join(".standardizer/dev.json");
        fs::write(
            &configuration,
            r#"{"versioning":{"automatic_deletions":"never"}}"#,
        )?;
        let staged = command("git")
            .args(["add", "--force", "--", ".standardizer/dev.json"])
            .output()?;
        assert!(
            staged.status.success(),
            "{}",
            String::from_utf8_lossy(&staged.stderr)
        );
        let configuration_before = fs::read(&configuration)?;

        let commit = command("git")
            .args(["commit", "--quiet", "-m", "chore: commit prepared fixtures"])
            .output()?;

        assert!(
            commit.status.success(),
            "{}",
            String::from_utf8_lossy(&commit.stderr)
        );

        let deleted = root.join("example.txt");

        assert!(deleted.is_file());
        fs::remove_file(&deleted)?;

        let unstaged_before = command("git")
            .args(["diff", "--name-status", "--no-renames"])
            .output()?;

        assert!(unstaged_before.status.success());
        assert_eq!(
            String::from_utf8(unstaged_before.stdout)?.trim_end(),
            "D\texample.txt"
        );

        let deleted_index_before = command("git")
            .args(["ls-files", "--stage", "--", "example.txt"])
            .output()?;

        assert!(deleted_index_before.status.success());
        assert!(!deleted_index_before.stdout.is_empty());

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

        assert!(!deleted.exists());

        let deleted_index_after = command("git")
            .args(["ls-files", "--stage", "--", "example.txt"])
            .output()?;

        assert!(deleted_index_after.status.success());
        assert_eq!(deleted_index_after.stdout, deleted_index_before.stdout);

        let deletion_status = command("git")
            .args(["status", "--porcelain=v1", "--", "example.txt"])
            .output()?;

        assert!(deletion_status.status.success());
        assert_eq!(
            String::from_utf8(deletion_status.stdout)?.trim_end(),
            " D example.txt"
        );

        let configuration_after = fs::read(&configuration)?;

        let before: serde_json::Value = serde_json::from_slice(&configuration_before)?;

        let after: serde_json::Value = serde_json::from_slice(&configuration_after)?;

        assert_eq!(after, before);
        assert_eq!(after["versioning"]["automatic_deletions"], "never");

        let head_after = command("git").args(["rev-parse", "HEAD"]).output()?;

        assert!(head_after.status.success());
        assert_eq!(head_after.stdout, head_before.stdout);

        assert_eq!(configuration_after, configuration_before);

        let configuration_index = command("git")
            .args(["ls-files", "--stage", "--", ".standardizer/dev.json"])
            .output()?;

        assert!(configuration_index.status.success());
        assert!(configuration_index.stdout.is_empty());

        let ignored = command("git")
            .args(["check-ignore", "--", ".standardizer/dev.json"])
            .output()?;

        assert!(
            ignored.status.success(),
            "Developer configuration is not excluded from Git"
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
