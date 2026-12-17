use std::{env, error::Error, fs, path::PathBuf, process::Command};

#[test]
fn developer_protects_tracked_personal_configuration() -> Result<(), Box<dyn Error>> {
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

        let tracked_before = command("git")
            .args(["ls-files", "--stage", "--", ".standardizer/dev.json"])
            .output()?;

        assert!(tracked_before.status.success());
        assert!(!tracked_before.stdout.is_empty());

        let exclusions = root.join(".git/info/exclude");
        let exclusions_before = fs::read_to_string(&exclusions)?;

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

        let tracked_after = command("git")
            .args(["ls-files", "--stage", "--", ".standardizer/dev.json"])
            .output()?;

        assert!(tracked_after.status.success());
        assert!(tracked_after.stdout.is_empty());

        let ignored = command("git")
            .args(["check-ignore", "--", ".standardizer/dev.json"])
            .output()?;

        assert!(ignored.status.success());

        let exclusions_after = fs::read_to_string(&exclusions)?;

        for line in exclusions_before.lines() {
            assert!(
                exclusions_after.lines().any(|entry| entry == line),
                "Existing exclusion was removed: {line}"
            );
        }

        assert_eq!(
            exclusions_after
                .lines()
                .filter(|line| *line == "/.standardizer/dev.json")
                .count(),
            1
        );

        // A second execution must not duplicate the exclusion.
        let second = command(env!("CARGO_BIN_EXE_standardizer"))
            .arg("fix")
            .output()?;

        assert!(
            second.status.success(),
            "{}\n{}",
            String::from_utf8_lossy(&second.stdout),
            String::from_utf8_lossy(&second.stderr)
        );

        assert_eq!(fs::read(&path)?, before);
        assert_eq!(fs::read_to_string(&exclusions)?, exclusions_after);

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
