use std::{env, error::Error, fs, path::PathBuf, process::Command};

#[test]
fn declared_workspace_members() -> Result<(), Box<dyn Error>> {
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
            "2024",
            "--crate",
            "products/engine",
            "2024",
            "--crate",
            "libraries/parser",
            "2024",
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
                "# Workspace\n[workspace]\nmembers = [\n    \"products/engine\",\n]\n\n[profile.release]\nlto = true # keep\n",
            ),
            (
                "products/engine/Cargo.toml",
                "[package]\nname = \"engine\"\nversion = \"0.1.0\"\nedition = \"2024\"\n",
            ),
            (
                "libraries/parser/Cargo.toml",
                "[package]\nname = \"parser\"\nversion = \"0.1.0\"\nedition = \"2024\"\n",
            ),
        ] {
            let path = root.join(path);

            fs::write(path, content)?;
        }

        git(&["add", "--all"])?;
        git(&["commit", "-m", "Prepare integration scenario"])?;

        fs::create_dir_all(root.join(".standardizer"))?;
        fs::write(
            root.join(".standardizer/team.json"),
            r#"{"rust":{"workspaces":{".":{"edition":"2024","members":["products/*","libraries/*"]}}}}"#,
        )?;

        let output = command(env!("CARGO_BIN_EXE_standardizer"))
            .arg("fix")
            .output()?;

        assert!(
            output.status.success(),
            "{}",
            String::from_utf8_lossy(&output.stderr)
        );

        assert!(
            fs::read_to_string(root.join("Cargo.toml"))?.contains("# Workspace\n[workspace]\n")
        );
        assert!(
            fs::read_to_string(root.join("Cargo.toml"))?
                .contains("    \"products/*\",\n    \"libraries/*\"")
        );
        assert!(!fs::read_to_string(root.join("Cargo.toml"))?.contains("products/engine"));
        assert!(fs::read_to_string(root.join("Cargo.toml"))?.contains(r#"resolver = "3""#));
        assert!(fs::read_to_string(root.join("Cargo.toml"))?.contains("lto = true # keep"));
        assert_eq!(
            fs::read_to_string(root.join("products/engine/Cargo.toml"))?,
            "[package]\nname = \"engine\"\nversion = \"0.1.0\"\nedition.workspace = true\n"
        );

        let metadata = command("cargo")
            .env("RUSTUP_TOOLCHAIN", "stable")
            .env("RUSTUP_AUTO_INSTALL", "0")
            .args(["metadata", "--no-deps", "--offline", "--format-version=1"])
            .args(["--manifest-path", "Cargo.toml"])
            .output()?;

        assert!(
            metadata.status.success(),
            "{}",
            String::from_utf8_lossy(&metadata.stderr)
        );

        let check = command(env!("CARGO_BIN_EXE_standardizer"))
            .arg("check")
            .output()?;

        assert!(
            check.status.success(),
            "{}",
            String::from_utf8_lossy(&check.stderr)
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
