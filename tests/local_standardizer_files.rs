use std::{env, error::Error, fs, path::PathBuf, process::Command};

#[test]
fn local_standardizer_files() -> Result<(), Box<dyn Error>> {
    let mut preparation = Command::new("standardizer-prepare-test-repository");

    for (key, _) in env::vars_os() {
        if key.to_string_lossy().starts_with("GIT_") {
            preparation.env_remove(key);
        }
    }

    let preparation = preparation.arg("tracked").output()?;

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

        let git = |args: &[&str]| -> Result<Vec<u8>, Box<dyn Error>> {
            let output = command("git").args(args).output()?;

            assert!(
                output.status.success(),
                "{args:?}: {}",
                String::from_utf8_lossy(&output.stderr)
            );

            Ok(output.stdout)
        };

        fs::create_dir_all(root.join(".standardizer/transactions"))?;

        for (path, content) in [
            (".gitignore", "/target\n.standardizer/\n"),
            (".standardizer/team.json", "{}"),
            (".standardizer/dev.json", "{}"),
            (".standardizer/notes.txt", "local\n"),
            (".standardizer/transactions/transaction_persisted", ""),
        ] {
            fs::write(root.join(path), content)?;
        }

        git(&["add", "--all", "--force"])?;
        git(&["commit", "-m", "Prepare integration scenario"])?;

        let output = command(env!("CARGO_BIN_EXE_standardizer"))
            .arg("fix")
            .output()?;
        let stderr = String::from_utf8_lossy(&output.stderr);
        let rules = "!/.standardizer/\n/.standardizer/*\n!/.standardizer/team.json\n";

        assert!(output.status.success(), "{stderr}");
        assert_eq!(
            String::from_utf8(git(&["ls-files", "--", ".standardizer"])?)?,
            ".standardizer/team.json\n"
        );
        assert!(root.join(".standardizer/dev.json").is_file());
        assert!(root.join(".standardizer/notes.txt").is_file());
        assert!(!root.join(".standardizer/transactions").exists());

        let ignore = fs::read_to_string(root.join(".gitignore"))?;

        assert_eq!(ignore, format!("/target\n.standardizer/\n{rules}"));
        assert_eq!(String::from_utf8(git(&["show", ":.gitignore"])?)?, ignore);
        assert!(fs::read_to_string(root.join(".git/info/exclude"))?.ends_with(rules));

        // As in a clone, where only the versioned rules exist.
        fs::write(root.join(".git/info/exclude"), "")?;
        fs::write(root.join(".standardizer/another.json"), "{}")?;

        assert!(
            git(&[
                "status",
                "--porcelain=v1",
                "--untracked-files=all",
                "--",
                ".standardizer/another.json",
                ".standardizer/dev.json"
            ])?
            .split(|byte| *byte == b'\n')
            .all(|line| !line.starts_with(b"??"))
        );

        git(&["rm", "--cached", "--quiet", "--", ".standardizer/team.json"])?;
        git(&["add", ".standardizer/team.json"])?;

        let again = command(env!("CARGO_BIN_EXE_standardizer"))
            .arg("fix")
            .output()?;

        assert!(
            again.status.success(),
            "{}",
            String::from_utf8_lossy(&again.stderr)
        );
        assert_eq!(fs::read_to_string(root.join(".gitignore"))?, ignore);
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
