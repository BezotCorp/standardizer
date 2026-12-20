use std::{env, error::Error, fs, path::PathBuf, process::Command};

#[test]
fn valid_rust_versions() -> Result<(), Box<dyn Error>> {
    let mut preparation = Command::new("standardizer-prepare-test-repository");

    for (key, _) in env::vars_os() {
        if key.to_string_lossy().starts_with("GIT_") {
            preparation.env_remove(key);
        }
    }

    let preparation = preparation
        .args(["untracked", "--crate", ".", "2021"])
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

        git(&["add", "--all"])?;
        git(&["commit", "-m", "Prepare integration scenario"])?;

        fs::create_dir_all(root.join(".standardizer"))?;

        for version in ["1.75", "1.75.0", "1.75.1"] {
            fs::write(
                root.join("Cargo.toml"),
                "[package]\nname = \"engine\"\nversion = \"0.1.0\"\nedition = \"2021\"\n\n[workspace]\n",
            )?;

            git(&["add", "--", "Cargo.toml"])?;

            fs::write(
                root.join(".standardizer/team.json"),
                format!(r#"{{"rust":{{"min_version":"{version}"}}}}"#),
            )?;

            let output = command(env!("CARGO_BIN_EXE_standardizer"))
                .arg("fix")
                .output()?;

            assert!(
                output.status.success(),
                "{version}: {}",
                String::from_utf8_lossy(&output.stderr)
            );

            let manifest = fs::read_to_string(root.join("Cargo.toml"))?;

            assert!(
                manifest.contains(&format!("rust-version = \"{version}\"")),
                "{manifest}"
            );

            assert_eq!(git(&["show", ":Cargo.toml"])?, manifest.as_bytes());
        }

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
