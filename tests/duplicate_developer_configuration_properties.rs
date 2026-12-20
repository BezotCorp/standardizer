use std::{env, error::Error, fs, path::PathBuf, process::Command};

#[test]
fn duplicate_developer_configuration_properties() -> Result<(), Box<dyn Error>> {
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

        fs::write(
            root.join(".standardizer/dev.json"),
            r#"{"versioning":{"automatic_deletions":"never","automatic_deletions":"always"}}"#,
        )?;

        let index_before = command("git")
            .args(["ls-files", "--stage", "-z"])
            .output()?;

        assert!(index_before.status.success());

        let tracked = command("git").args(["ls-files", "-z"]).output()?;

        assert!(tracked.status.success());

        let mut files = Vec::new();

        for path in String::from_utf8(tracked.stdout)?
            .split('\0')
            .filter(|path| !path.is_empty())
        {
            files.push((path.to_owned(), fs::read(root.join(path))?));
        }

        assert!(files.iter().any(|(path, _)| path == "example.rs"));

        let status_before = command("git")
            .args(["status", "--porcelain=v1", "--untracked-files=all"])
            .output()?;

        assert!(status_before.status.success());

        let exclusions = root.join(".git/info/exclude");
        let exclusions_before = fs::read(&exclusions)?;

        let head_before = command("git").args(["rev-parse", "HEAD"]).output()?;

        assert!(head_before.status.success());

        let output = command(env!("CARGO_BIN_EXE_standardizer"))
            .arg("fix")
            .output()?;

        assert!(
            !output.status.success(),
            "Standardizer unexpectedly accepted the prepared scenario"
        );

        assert!(
            String::from_utf8_lossy(&output.stderr).contains("dev.json")
                && String::from_utf8_lossy(&output.stderr).contains("duplicate JSON property"),
            "{}\n{}",
            String::from_utf8_lossy(&output.stdout),
            String::from_utf8_lossy(&output.stderr)
        );

        assert_eq!(
            fs::read_to_string(root.join(".standardizer/dev.json"))?,
            r#"{"versioning":{"automatic_deletions":"never","automatic_deletions":"always"}}"#
        );

        for (path, content) in files {
            assert_eq!(
                fs::read(root.join(&path))?,
                content,
                "Unexpected file modification: {path}"
            );
        }

        let index_after = command("git")
            .args(["ls-files", "--stage", "-z"])
            .output()?;

        assert!(index_after.status.success());
        assert_eq!(index_after.stdout, index_before.stdout);

        let status_after = command("git")
            .args(["status", "--porcelain=v1", "--untracked-files=all"])
            .output()?;

        assert!(status_after.status.success());
        let expected_status = status_before
            .stdout
            .split_inclusive(|byte| *byte == b'\n')
            .filter(|line| *line != b"?? .standardizer/dev.json\n")
            .flatten()
            .copied()
            .collect::<Vec<_>>();

        assert_eq!(status_after.stdout, expected_status);

        let head_after = command("git").args(["rev-parse", "HEAD"]).output()?;

        assert!(head_after.status.success());
        assert_eq!(head_after.stdout, head_before.stdout);

        let exclusions_after = fs::read(&exclusions)?;
        assert!(exclusions_after.starts_with(&exclusions_before));
        assert!(
            exclusions_after
                .ends_with(b"!/.standardizer/\n/.standardizer/*\n!/.standardizer/team.json\n")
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
