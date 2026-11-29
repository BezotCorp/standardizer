use std::{env, error::Error, fs, path::PathBuf, process::Command};

#[test]
fn developer_preserves_untracked_files() -> Result<(), Box<dyn Error>> {
    let mut preparation = Command::new("standardizer-prepare-test-repository");

    for (key, _) in env::vars_os() {
        if key.to_string_lossy().starts_with("GIT_") {
            preparation.env_remove(key);
        }
    }

    let preparation = preparation.arg("untracked").output()?;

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

        let before = command("git")
            .args(["status", "--porcelain=v1", "--untracked-files=all"])
            .output()?;

        assert!(
            before.status.success(),
            "{}",
            String::from_utf8_lossy(&before.stderr)
        );

        let status = String::from_utf8(before.stdout)?;
        let mut files = Vec::new();

        for line in status.lines() {
            if let Some(path) = line.strip_prefix("?? ") {
                files.push((path.to_owned(), fs::read(root.join(path))?));
            }
        }

        assert!(!files.is_empty());

        let index_before = command("git").args(["ls-files", "--stage"]).output()?;

        assert!(
            index_before.status.success(),
            "{}",
            String::from_utf8_lossy(&index_before.stderr)
        );

        let output = command(env!("CARGO_BIN_EXE_standardizer"))
            .arg("fix")
            .output()?;

        assert!(
            output.status.success(),
            "{}\n{}",
            String::from_utf8_lossy(&output.stdout),
            String::from_utf8_lossy(&output.stderr)
        );

        for (path, content) in files {
            assert_eq!(
                fs::read(root.join(&path))?,
                content,
                "Untracked file modified: {path}"
            );
        }

        let index_after = command("git").args(["ls-files", "--stage"]).output()?;

        assert!(
            index_after.status.success(),
            "{}",
            String::from_utf8_lossy(&index_after.stderr)
        );

        assert_eq!(index_after.stdout, index_before.stdout);

        let after = command("git")
            .args(["status", "--porcelain=v1", "--untracked-files=all"])
            .output()?;

        assert!(
            after.status.success(),
            "{}",
            String::from_utf8_lossy(&after.stderr)
        );

        assert_eq!(String::from_utf8(after.stdout)?, status);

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
