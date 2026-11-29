#![cfg(unix)]

use std::{env, error::Error, fs, path::PathBuf, process::Command};

#[test]
fn missing_formatter() -> Result<(), Box<dyn Error>> {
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

        git(&["commit", "-m", "Prepare integration scenario"])?;

        let head = git(&["rev-parse", "HEAD"])?;

        use std::os::unix::fs::symlink;

        let path = env::var_os("PATH").ok_or("Missing PATH")?;

        let git_binary = env::split_paths(&path)
            .map(|directory| directory.join("git"))
            .find(|candidate| candidate.is_file())
            .ok_or("Git executable not found")?
            .canonicalize()?;

        let isolated_path = root.join(".git/isolated-path");

        fs::create_dir(&isolated_path)?;

        symlink(git_binary, isolated_path.join("git"))?;

        let original = fs::read(root.join("example.rs"))?;
        let indexed_rust_before = git(&["show", ":example.rs"])?;

        assert_eq!(indexed_rust_before, original);

        let output = command(env!("CARGO_BIN_EXE_standardizer"))
            .env("PATH", &isolated_path)
            .arg("fix")
            .output()?;

        println!("{}", String::from_utf8_lossy(&output.stdout));
        println!("{}", String::from_utf8_lossy(&output.stderr));

        assert!(
            output.status.success(),
            "{}",
            String::from_utf8_lossy(&output.stderr)
        );

        assert_eq!(
            fs::read(root.join("example.rs"))?,
            original,
            "Rust source file was modified despite rustfmt being unavailable"
        );

        assert_eq!(
            git(&["show", ":example.rs"])?,
            indexed_rust_before,
            "Rust index entry was modified despite rustfmt being unavailable"
        );

        assert_eq!(git(&["rev-parse", "HEAD"])?, head);

        git(&["fsck", "--full"])?;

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
