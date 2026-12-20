use std::{env, error::Error, fs, path::PathBuf, process::Command};

#[test]
fn project_rust_toolchain() -> Result<(), Box<dyn Error>> {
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
            "2021",
            "--crate",
            "engine",
            "2024",
            "--crate",
            "parser",
            "2021",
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
            (
                "Cargo.toml",
                "[workspace]\nmembers = [\"engine\", \"parser\"]\n",
            ),
            (
                "engine/Cargo.toml",
                "[package]\nname = \"engine\"\nversion = \"0.1.0\"\nedition = \"2024\"\n",
            ),
            (
                "parser/Cargo.toml",
                "[package]\nname = \"parser\"\nversion = \"0.1.0\"\nedition = \"2021\"\n",
            ),
        ] {
            let path = root.join(path);

            fs::write(path, content)?;
        }

        git(&["add", "--all"])?;
        git(&["rm", "--cached", "--", "parser/src/lib.rs"])?;
        git(&["commit", "-m", "Prepare integration scenario"])?;
        assert!(root.join("parser/src/lib.rs").is_file());
        assert!(git(&["ls-files", "--", "parser/src/lib.rs"])?.is_empty());

        fs::create_dir_all(root.join(".standardizer"))?;
        fs::write(
            root.join(".standardizer/team.json"),
            r#"{"rust":{"version":"stable","projects":{"parser":{"version":"1.80.0"}}}}"#,
        )?;

        let output = command(env!("CARGO_BIN_EXE_standardizer"))
            .arg("fix")
            .output()?;

        assert!(
            output.status.success(),
            "{}",
            String::from_utf8_lossy(&output.stderr)
        );

        assert_eq!(
            fs::read_to_string(root.join("rust-toolchain.toml"))?,
            "[toolchain]\nchannel = \"stable\"\n"
        );
        assert_eq!(
            fs::read_to_string(root.join("parser/rust-toolchain.toml"))?,
            "[toolchain]\nchannel = \"1.80.0\"\n"
        );
        assert!(!root.join("engine/rust-toolchain.toml").exists());

        // A release is also the minimum supported release, and the edition
        // follows it; a channel moves, so nothing is deduced from it.
        assert_eq!(
            fs::read_to_string(root.join("parser/Cargo.toml"))?,
            "[package]\nname = \"parser\"\nversion = \"0.1.0\"\nedition = \"2021\"\nrust-version = \"1.80.0\"\n"
        );
        assert_eq!(
            fs::read_to_string(root.join("engine/Cargo.toml"))?,
            "[package]\nname = \"engine\"\nversion = \"0.1.0\"\nedition = \"2024\"\n"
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
