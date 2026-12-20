#![cfg(unix)]

use std::{env, error::Error, fs, os::unix::fs::PermissionsExt, path::PathBuf, process::Command};

#[test]
fn interrupted_versioning() -> Result<(), Box<dyn Error>> {
    let mut preparation = Command::new("standardizer-prepare-test-repository");

    for (key, _) in env::vars_os() {
        if key.to_string_lossy().starts_with("GIT_") {
            preparation.env_remove(key);
        }
    }

    let preparation = preparation
        .args(["untracked", "--crate", ".", "2018"])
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

        let git = |args: &[&str]| -> Result<Vec<u8>, Box<dyn Error>> {
            let output = command("git").args(args).output()?;

            assert!(
                output.status.success(),
                "{args:?}: {}",
                String::from_utf8_lossy(&output.stderr)
            );

            Ok(output.stdout)
        };

        fs::write(
            root.join("Cargo.toml"),
            "[package]\nname = \"engine\"\nversion = \"0.1.0\"\nedition = \"2018\"\n\n[workspace]\n",
        )?;

        git(&["add", "--all"])?;
        git(&["commit", "-m", "Prepare integration scenario"])?;

        fs::create_dir_all(root.join(".standardizer"))?;
        fs::write(
            root.join(".standardizer/team.json"),
            r#"{"rust":{"edition":"2024"}}"#,
        )?;

        let path = env::var_os("PATH").ok_or("Missing PATH")?;
        let git_binary = env::split_paths(&path)
            .map(|directory| directory.join("git"))
            .find(|candidate| candidate.is_file())
            .ok_or("Git executable not found")?;
        let wrappers = root.join(".git/wrappers");
        let wrapper = wrappers.join("git");

        fs::create_dir(&wrappers)?;
        // Kills Standardizer as it starts staging, once.
        fs::write(
            &wrapper,
            format!(
                "#!/bin/sh\nif [ \"$1\" = add ] && mkdir .git/intervened 2>/dev/null; then\n\
                 kill -9 $PPID\nexit 1\nfi\nexec '{}' \"$@\"\n",
                git_binary.display()
            ),
        )?;
        fs::set_permissions(&wrapper, fs::Permissions::from_mode(0o755))?;

        let mut directories = vec![wrappers];
        directories.extend(env::split_paths(&path));

        let index = git(&["ls-files", "--stage"])?;
        let interrupted = command(env!("CARGO_BIN_EXE_standardizer"))
            .env("PATH", env::join_paths(directories)?)
            .arg("fix")
            .output()?;
        let transactions = root.join(".standardizer/transactions");

        assert!(!interrupted.status.success());
        assert!(transactions.join("updating_versioning").is_file());
        assert_eq!(git(&["ls-files", "--stage"])?, index);

        let check = command(env!("CARGO_BIN_EXE_standardizer"))
            .arg("check")
            .output()?;
        let stderr = String::from_utf8_lossy(&check.stderr);

        assert!(check.status.success(), "{stderr}");
        assert!(
            transactions.join("updating_versioning").is_file(),
            "check must not recover"
        );

        let output = command(env!("CARGO_BIN_EXE_standardizer"))
            .arg("fix")
            .output()?;
        let stderr = String::from_utf8_lossy(&output.stderr);

        assert!(output.status.success(), "{stderr}");
        assert!(
            stderr.contains("recovering the interrupted transaction"),
            "{stderr}"
        );
        assert_eq!(
            fs::read_to_string(root.join("Cargo.toml"))?,
            "[package]\nname = \"engine\"\nversion = \"0.1.0\"\nedition = \"2024\"\n\n[workspace]\n"
        );
        assert_eq!(
            String::from_utf8(git(&["show", ":Cargo.toml"])?)?,
            fs::read_to_string(root.join("Cargo.toml"))?
        );
        assert!(!root.join(".standardizer/transactions").exists());
        assert!(
            git(&[
                "status",
                "--porcelain=v1",
                "--untracked-files=all",
                "--",
                ".standardizer/transactions"
            ])?
            .is_empty()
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
