use std::{env, error::Error, fs, path::PathBuf, process::Command};

#[test]
fn incompatible_rust_conventions() -> Result<(), Box<dyn Error>> {
    let mut preparation = Command::new("standardizer-prepare-test-repository");

    for (key, _) in env::vars_os() {
        if key.to_string_lossy().starts_with("GIT_") {
            preparation.env_remove(key);
        }
    }

    let preparation = preparation
        .args([
            "untracked",
            "--workspace",
            "2015",
            "--crate",
            "crates/engine",
            "2015",
        ])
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

        for (path, content) in [
            ("Cargo.toml", "[workspace]\nmembers = [\"crates/*\"]\n"),
            (
                "crates/engine/Cargo.toml",
                "[package]\nname = \"engine\"\nversion = \"0.1.0\"\n",
            ),
            ("crates/engine/src/lib.rs", ""),
        ] {
            let path = root.join(path);

            fs::write(path, content)?;
        }

        git(&["add", "--all"])?;
        git(&["commit", "-m", "Prepare integration scenario"])?;

        fs::create_dir_all(root.join(".standardizer"))?;

        for (configuration, workspace, member, message) in [
            (
                r#"{"rust":{"edition":"2024"}}"#,
                "[workspace]\nmembers = [\"crates/*\"]\n\n[workspace.package]\nrust-version = \"1.70\"\n",
                "[package]\nname = \"engine\"\nversion = \"0.1.0\"\nrust-version.workspace = true\n",
                "edition 2024 (team configuration, language) requires Rust 1.85, but rust-version is 1.70 (native Cargo manifest)",
            ),
            (
                r#"{"rust":{"min_version":"1.50","edition":"2021"}}"#,
                "[workspace]\nmembers = [\"crates/*\"]\n",
                "[package]\nname = \"engine\"\nversion = \"0.1.0\"\nedition = \"2021\"\n",
                "edition 2021 (team configuration, language) requires Rust 1.56, but min_version is 1.50 (team configuration, language)",
            ),
            (
                r#"{"rust":{"min_version":"1.60"}}"#,
                "[workspace]\nmembers = [\"crates/*\"]\n\n[workspace.package]\nversion = \"0.1.0\"\n",
                "[package]\nname = \"engine\"\nversion.workspace = true\nedition = \"2021\"\n",
                "inherits package.version from its workspace, which Rust 1.60 cannot read; workspace inheritance requires Rust 1.64",
            ),
            (
                r#"{"rust":{"edition":"2024"}}"#,
                "[workspace]\nmembers = [\"crates/*\"]\n",
                "[package]\nname = \"engine\"\nversion = \"0.1.0\"\nrust-version = \"1\"\n",
                "requires Rust 1.85, but rust-version is 1 (native Cargo manifest)",
            ),
        ] {
            fs::write(root.join(".standardizer/team.json"), configuration)?;
            fs::write(root.join("Cargo.toml"), workspace)?;
            fs::write(root.join("crates/engine/Cargo.toml"), member)?;

            let output = command(env!("CARGO_BIN_EXE_standardizer"))
                .arg("fix")
                .output()?;
            let stderr = String::from_utf8_lossy(&output.stderr);

            assert!(!output.status.success(), "{configuration}: {stderr}");
            assert!(stderr.contains(message), "{configuration}: {stderr}");
            assert_eq!(fs::read_to_string(root.join("Cargo.toml"))?, workspace);
            assert_eq!(
                fs::read_to_string(root.join("crates/engine/Cargo.toml"))?,
                member
            );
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
