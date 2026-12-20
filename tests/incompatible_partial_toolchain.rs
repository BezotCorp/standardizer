use std::{env, error::Error, fs, path::PathBuf, process::Command};

#[test]
fn incompatible_partial_toolchain() -> Result<(), Box<dyn Error>> {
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

        let manifest = root.join("Cargo.toml");

        let original = "[package]\nname = \"engine\"\nversion = \"0.1.0\"\nedition = \"2021\"\n\n[workspace]\n";

        fs::write(&manifest, original)?;

        git(&["add", "--all"])?;
        git(&["commit", "-m", "Prepare integration scenario"])?;

        fs::create_dir_all(root.join(".standardizer"))?;

        fs::write(
            root.join(".standardizer/team.json"),
            r#"{"rust":{"edition":"2024","version":"1.80"}}"#,
        )?;

        let output = command(env!("CARGO_BIN_EXE_standardizer"))
            .env("RUSTUP_HOME", root.join(".git/isolated-rustup"))
            .arg("fix")
            .output()?;

        let stderr = String::from_utf8_lossy(&output.stderr);

        assert!(!output.status.success(), "{stderr}");

        assert!(
            stderr.contains("edition 2024 (team configuration, language) requires Rust 1.85"),
            "{stderr}"
        );

        assert_eq!(fs::read_to_string(&manifest)?, original);

        assert_eq!(git(&["show", ":Cargo.toml"])?, original.as_bytes());

        assert!(!root.join("rust-toolchain.toml").exists());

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
