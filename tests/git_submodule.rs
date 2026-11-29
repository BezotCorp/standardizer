use std::{env, error::Error, fs, path::PathBuf, process::Command};

#[test]
fn git_submodule() -> Result<(), Box<dyn Error>> {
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

        let child = root.join(".git/submodule-source");

        let child_path = child.to_str().ok_or("Invalid submodule source path")?;

        git(&["clone", "--local", ".", child_path])?;

        git(&[
            "-c",
            "protocol.file.allow=always",
            "submodule",
            "add",
            child_path,
            "dependency",
        ])?;

        git(&["commit", "-m", "Add dependency"])?;

        let head = git(&["rev-parse", "HEAD"])?;

        let dependency = root.join("dependency");

        let original = fs::read(dependency.join("example.rs"))?;

        let entry = git(&["ls-files", "--stage", "--", "dependency"])?;

        let output = command(env!("CARGO_BIN_EXE_standardizer"))
            .arg("fix")
            .output()?;

        assert!(
            output.status.success(),
            "{}",
            String::from_utf8_lossy(&output.stderr)
        );

        assert_eq!(fs::read(dependency.join("example.rs"))?, original);

        assert_eq!(git(&["ls-files", "--stage", "--", "dependency"])?, entry);

        let status = command("git")
            .current_dir(&dependency)
            .args(["status", "--porcelain=v1"])
            .output()?;

        assert!(status.status.success());
        assert!(status.stdout.is_empty());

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
