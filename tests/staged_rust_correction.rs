use std::{env, error::Error, fs, path::PathBuf, process::Command};

#[test]
fn staged_rust_correction() -> Result<(), Box<dyn Error>> {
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

        let head = git(&["rev-parse", "HEAD"])?;

        let output = command(env!("CARGO_BIN_EXE_standardizer"))
            .arg("fix")
            .output()?;

        assert!(
            output.status.success(),
            "{}",
            String::from_utf8_lossy(&output.stderr)
        );

        assert_eq!(
            fs::read_to_string(root.join("Cargo.toml"))?,
            "[package]\nname = \"engine\"\nversion = \"0.1.0\"\nedition = \"2024\"\n\n[workspace]\n"
        );
        assert_eq!(
            git(&["show", ":Cargo.toml"])?,
            fs::read(root.join("Cargo.toml"))?
        );
        assert_eq!(git(&["rev-parse", "HEAD"])?, head);

        let index = git(&["ls-files", "--stage"])?;

        let again = command(env!("CARGO_BIN_EXE_standardizer"))
            .arg("fix")
            .output()?;

        assert!(
            again.status.success(),
            "{}",
            String::from_utf8_lossy(&again.stderr)
        );

        let check = command(env!("CARGO_BIN_EXE_standardizer"))
            .arg("check")
            .output()?;

        assert!(
            check.status.success(),
            "{}",
            String::from_utf8_lossy(&check.stderr)
        );

        assert_eq!(git(&["ls-files", "--stage"])?, index);
        assert_eq!(
            fs::read_to_string(root.join("Cargo.toml"))?,
            "[package]\nname = \"engine\"\nversion = \"0.1.0\"\nedition = \"2024\"\n\n[workspace]\n"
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
